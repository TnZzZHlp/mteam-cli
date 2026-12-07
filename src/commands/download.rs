use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

use anyhow::{Context, Result, bail, ensure};
use reqwest::{
    Url,
    blocking::{Client, Response},
    header::CONTENT_DISPOSITION,
};

use crate::{
    api::{ApiClient, http_client},
    cli::DownloadArgs,
};

enum Destination {
    File(PathBuf),
    Directory(PathBuf),
}

struct Downloader {
    client: Client,
    destination: Destination,
}

pub fn run(api: &ApiClient, args: DownloadArgs, default_dir: PathBuf) -> Result<()> {
    let mut out = io::stdout().lock();
    let downloader = if args.url_only {
        None
    } else {
        let destination = match args.output {
            Some(path)
                if args.ids.len() == 1
                    && !path.is_dir()
                    && path.as_os_str().as_encoded_bytes().ends_with(b".torrent") =>
            {
                Destination::File(path)
            }
            Some(path) => Destination::Directory(path),
            None => Destination::Directory(default_dir),
        };
        Some(Downloader {
            client: http_client().referer(false).build()?,
            destination,
        })
    };

    let mut failures = 0;
    for &id in &args.ids {
        let result = api.download_url(id).and_then(|url| match &downloader {
            Some(downloader) => downloader
                .save(id, url)
                .map(|path| path.display().to_string()),
            None => Ok(url.into()),
        });
        match result {
            Ok(value) => writeln!(out, "{value}")?,
            Err(error) if args.ids.len() == 1 => return Err(error).context(format!("种子 {id}")),
            Err(error) => {
                failures += 1;
                eprintln!("种子 {id}: {error:#}");
            }
        }
    }

    ensure!(
        failures == 0,
        "{failures}/{} 个种子处理失败",
        args.ids.len()
    );
    Ok(())
}

impl Downloader {
    fn save(&self, id: u64, url: Url) -> Result<PathBuf> {
        let response = self
            .client
            .get(url)
            .send()
            .map_err(reqwest::Error::without_url)
            .context("下载请求失败")?;
        if !response.status().is_success() {
            bail!("下载返回 HTTP {}", response.status());
        }

        let path = match &self.destination {
            Destination::File(path) => path.clone(),
            Destination::Directory(directory) => {
                let name = response
                    .headers()
                    .get(CONTENT_DISPOSITION)
                    .and_then(|header| std::str::from_utf8(header.as_bytes()).ok())
                    .and_then(disposition_filename)
                    .unwrap_or_else(|| format!("{id}.torrent"));
                directory.join(name)
            }
        };

        save_response(response, &path)?;
        Ok(path)
    }
}

fn save_response(mut response: Response, path: &Path) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).with_context(|| format!("无法创建目录 {}", parent.display()))?;
    }

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options
        .open(path)
        .with_context(|| format!("无法创建文件 {}", path.display()))?;
    let result = response.copy_to(&mut file);
    drop(file);
    if let Err(error) = result {
        let _ = fs::remove_file(path);
        return Err(error.without_url()).with_context(|| format!("无法写入 {}", path.display()));
    }
    Ok(())
}

fn disposition_filename(header: &str) -> Option<String> {
    let mut quoted = false;
    let mut escaped = false;
    let params = header.split(|c| {
        if escaped {
            escaped = false;
        } else if c == '\\' && quoted {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if c == ';' && !quoted {
            return true;
        }
        false
    });

    let mut fallback = None;
    for (name, value) in params.skip(1).filter_map(|param| param.split_once('=')) {
        let name = name.trim();
        let value = value.trim();
        if name.eq_ignore_ascii_case("filename*") {
            if let Some(filename) = decode_extended(value).filter(|value| safe_filename(value)) {
                return Some(filename);
            }
        } else if name.eq_ignore_ascii_case("filename") && fallback.is_none() {
            fallback = unquote(value).filter(|value| safe_filename(value));
        }
    }
    fallback
}

fn unquote(value: &str) -> Option<String> {
    let Some(inner) = value.strip_prefix('"') else {
        return (!value.contains('"')).then(|| value.to_owned());
    };
    let mut chars = inner.strip_suffix('"')?.chars();
    let mut decoded = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let next = chars.next()?;
                if !matches!(next, '"' | '\\') {
                    decoded.push('\\');
                }
                decoded.push(next);
            }
            '"' => return None,
            _ => decoded.push(c),
        }
    }
    Some(decoded)
}

fn decode_extended(value: &str) -> Option<String> {
    let (charset, value) = value.split_once('\'')?;
    let (_, encoded) = value.split_once('\'')?;
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut remaining = encoded.as_bytes();
    while let Some((&byte, rest)) = remaining.split_first() {
        if byte == b'%' {
            let [high, low, rest @ ..] = rest else {
                return None;
            };
            let high = char::from(*high).to_digit(16)? as u8;
            let low = char::from(*low).to_digit(16)? as u8;
            bytes.push(high * 16 + low);
            remaining = rest;
        } else {
            bytes.push(byte);
            remaining = rest;
        }
    }
    if charset.eq_ignore_ascii_case("UTF-8") {
        String::from_utf8(bytes).ok()
    } else if charset.eq_ignore_ascii_case("ISO-8859-1") {
        Some(bytes.into_iter().map(char::from).collect())
    } else {
        None
    }
}

fn safe_filename(name: &str) -> bool {
    !matches!(name.trim(), "" | "." | "..")
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_file_names_with_semicolons_and_escaped_quotes() {
        assert_eq!(
            disposition_filename(r#"attachment; FILENAME="Director's cut; \"final\".torrent""#)
                .as_deref(),
            Some("Director's cut; \"final\".torrent"),
        );
    }

    #[test]
    fn prefers_extended_file_names_in_either_parameter_order() {
        for header in [
            "attachment; filename=test.torrent; filename*=UTF-8''%E7%A7%8D%E5%AD%90%20test.torrent",
            "attachment; filename*=utf-8'zh'%E7%A7%8D%E5%AD%90%20test.torrent; filename=test.torrent",
        ] {
            assert_eq!(
                disposition_filename(header).as_deref(),
                Some("种子 test.torrent")
            );
        }
    }

    #[test]
    fn uses_regular_name_when_extended_name_is_invalid() {
        let header = "attachment; filename*=UTF-8''%GG; filename=test.torrent";
        assert_eq!(
            disposition_filename(header).as_deref(),
            Some("test.torrent")
        );
    }

    #[test]
    fn rejects_file_names_that_could_escape_the_download_directory() {
        for header in [
            "attachment",
            "attachment; filename=..",
            "attachment; filename=/tmp/test.torrent",
            r#"attachment; filename="..\test.torrent""#,
            "attachment; filename*=UTF-8''..%2Ftest.torrent",
        ] {
            assert!(disposition_filename(header).is_none());
        }
    }
}

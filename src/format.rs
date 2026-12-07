use std::io::{self, Write};

use anyhow::Result;
use serde::Serialize;

pub fn write_json(value: &impl Serialize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, value)?;
    writeln!(out)?;
    Ok(())
}

pub fn display_text(value: Option<&str>) -> &str {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("-")
}

pub fn display_count(value: Option<u64>) -> String {
    value.map_or_else(|| "-".into(), |value| value.to_string())
}

pub fn display_size(size: Option<u64>) -> String {
    let Some(bytes) = size else {
        return "-".into();
    };
    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut value = bytes as f64;
    for unit in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        value /= 1024.0;
        if value < 1024.0 || unit == "EiB" {
            return format!("{value:.2} {unit}");
        }
    }
    unreachable!()
}

pub fn strip_bbcode(mut text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    while let Some(open) = text.find('[') {
        result.push_str(&text[..open]);
        text = &text[open + 1..];
        let close = text
            .find(['[', ']'])
            .filter(|&i| text.as_bytes()[i] == b']');
        let Some(close) = close else {
            result.push('[');
            continue;
        };

        let bracketed = &text[..close];
        let tag = bracketed
            .trim()
            .trim_start_matches('/')
            .trim_end_matches('/');
        let name = tag
            .split(|c: char| c == '=' || c.is_ascii_whitespace())
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();

        match name.as_str() {
            "br" => result.push('\n'),
            "b" | "i" | "u" | "s" | "strike" | "del" | "color" | "size" | "font" | "align"
            | "center" | "left" | "right" | "justify" | "url" | "link" | "email" | "img"
            | "image" | "quote" | "code" | "pre" | "spoiler" | "hide" | "list" | "ol" | "ul"
            | "li" | "*" | "table" | "tr" | "td" | "th" | "hr" | "sub" | "sup" | "video"
            | "youtube" => {}
            _ => {
                result.push('[');
                result.push_str(bracketed);
                result.push(']');
            }
        }
        text = &text[close + 1..];
    }
    result.push_str(text);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_sizes_in_binary_units() {
        for (size, expected) in [
            (None, "-"),
            (Some(0), "0 B"),
            (Some(1023), "1023 B"),
            (Some(1024), "1.00 KiB"),
            (Some(1536), "1.50 KiB"),
            (Some(1024_u64.pow(2)), "1.00 MiB"),
            (Some(1024_u64.pow(3)), "1.00 GiB"),
            (Some(u64::MAX), "16.00 EiB"),
        ] {
            assert_eq!(display_size(size), expected);
        }
    }

    #[test]
    fn removes_nested_bbcode_and_keeps_its_content() {
        assert_eq!(
            strip_bbcode(
                "[QUOTE=Bob][b]标题[/B] [url=https://example.com]链接[/url][/quote][br/]正文"
            ),
            "标题 链接\n正文",
        );
    }

    #[test]
    fn preserves_unknown_tags_and_unmatched_brackets() {
        assert_eq!(
            strip_bbcode("[1080p] [电影] [ [i]文字[/i] ["),
            "[1080p] [电影] [ 文字 ["
        );
    }
}

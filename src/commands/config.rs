use std::{
    io::{self, Write},
    path::Path,
};

use anyhow::{Result, ensure};

use crate::{
    api::parse_base_url,
    cli::ConfigCommand,
    config::{Config, Overrides},
};

pub fn run(command: ConfigCommand, path: &Path, mut config: Config, cli: Overrides) -> Result<()> {
    match command {
        ConfigCommand::SetKey { key } => {
            let key = match key {
                Some(key) => key,
                None => rpassword::prompt_password("API Key: ")?,
            };
            let key = key.trim();
            ensure!(!key.is_empty(), "API Key 不能为空");
            config.api_key = Some(key.to_owned());
        }
        ConfigCommand::SetUrl { url } => {
            parse_base_url(&url)?;
            config.base_url = Some(url);
        }
        ConfigCommand::SetDownloadDir { directory } => {
            ensure!(!directory.is_empty(), "下载目录不能为空");
            config.download_dir = Some(directory);
        }
        ConfigCommand::Show => {
            let effective = config.resolve(cli, Overrides::from_env());
            let mut out = io::stdout().lock();
            writeln!(out, "配置文件: {}", path.display())?;
            writeln!(out, "api_key: {}", mask_key(effective.api_key.as_deref()))?;
            writeln!(out, "base_url: {}", effective.base_url)?;
            writeln!(out, "download_dir: {}", effective.download_dir.display())?;
            return Ok(());
        }
    }

    config.save(path)?;
    writeln!(io::stdout().lock(), "已保存到 {}", path.display())?;
    Ok(())
}

fn mask_key(key: Option<&str>) -> String {
    let Some(key) = key.filter(|key| !key.trim().is_empty()) else {
        return "未设置".into();
    };

    if key.chars().count() <= 8 {
        return "********".into();
    }

    let first: String = key.chars().take(4).collect();
    let last: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{first}****{last}")
}

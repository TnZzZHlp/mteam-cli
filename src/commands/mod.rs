mod config;
mod detail;
mod download;
mod search;

use anyhow::{Context, Result};

use crate::{
    api::ApiClient,
    cli::{Cli, Command},
    config::{Config, Overrides, config_path},
};

pub fn run(cli: Cli) -> Result<()> {
    let path = config_path()?;
    let stored = Config::load(&path)?;
    let overrides = Overrides {
        api_key: cli.api_key,
        base_url: cli.base_url,
    };
    if let Command::Config { command } = cli.command {
        return config::run(command, &path, stored, overrides);
    }

    let effective = stored.resolve(overrides, Overrides::from_env());
    let key = effective
        .api_key
        .as_deref()
        .filter(|key| !key.trim().is_empty())
        .context("未设置 API Key；请使用 mteam config set-key、MTEAM_API_KEY 或 --api-key")?;
    let api = ApiClient::new(&effective.base_url, key)?;
    match cli.command {
        Command::Search(args) => search::run(&api, args),
        Command::Detail(args) => detail::run(&api, args),
        Command::Download(args) => download::run(&api, args, effective.download_dir),
        Command::Config { .. } => unreachable!(),
    }
}

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::api::models::{Discount, Mode, SortDirection, SortField, TorrentSearch};

#[derive(Parser)]
#[command(name = "mteam", version, about = "M-Team PT 命令行工具")]
pub struct Cli {
    #[arg(long, global = true, value_name = "API_KEY")]
    pub api_key: Option<String>,

    #[arg(long, global = true, value_name = "BASE_URL")]
    pub base_url: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "管理配置")]
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    #[command(about = "搜索种子")]
    Search(SearchArgs),
    #[command(about = "查看种子详情")]
    Detail(DetailArgs),
    #[command(about = "下载种子文件")]
    Download(DownloadArgs),
}

#[derive(Subcommand)]
pub enum ConfigCommand {
    SetKey {
        #[arg(value_name = "API_KEY")]
        key: Option<String>,
    },
    SetUrl {
        #[arg(value_name = "BASE_URL")]
        url: String,
    },
    SetDownloadDir {
        #[arg(value_name = "DIR")]
        directory: String,
    },
    Show,
}

#[derive(Args)]
pub struct SearchArgs {
    keyword: Option<String>,

    #[arg(short, long, value_enum, default_value = "normal")]
    mode: Mode,

    #[arg(short = 'c', long = "category", value_name = "ID")]
    categories: Vec<u64>,

    #[arg(short, long, value_enum)]
    discount: Option<Discount>,

    #[arg(long, value_enum)]
    sort: Option<SortField>,

    #[arg(long)]
    asc: bool,

    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    page: u32,

    #[arg(short = 'n', long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=200))]
    page_size: u32,

    #[arg(long)]
    pub json: bool,
}

impl SearchArgs {
    pub fn into_query(self) -> TorrentSearch {
        TorrentSearch {
            page_number: self.page,
            page_size: self.page_size,
            keyword: self.keyword,
            mode: self.mode,
            categories: (!self.categories.is_empty()).then_some(self.categories),
            discount: self.discount,
            sort_field: self.sort,
            sort_direction: if self.asc {
                SortDirection::Asc
            } else {
                SortDirection::Desc
            },
        }
    }
}

#[derive(Args)]
pub struct DetailArgs {
    #[arg(value_parser = clap::value_parser!(u64).range(1..))]
    pub id: u64,

    #[arg(long)]
    pub files: bool,

    #[arg(long)]
    pub raw: bool,

    #[arg(long)]
    pub json: bool,
}

#[derive(Args)]
pub struct DownloadArgs {
    #[arg(value_name = "ID", required = true, num_args = 1.., value_parser = clap::value_parser!(u64).range(1..))]
    pub ids: Vec<u64>,

    #[arg(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,

    #[arg(long)]
    pub url_only: bool,
}

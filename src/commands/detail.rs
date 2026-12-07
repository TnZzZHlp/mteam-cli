use std::io::{self, Write};

use anyhow::Result;
use comfy_table::{ContentArrangement, Table, presets::UTF8_BORDERS_ONLY};
use serde::Serialize;

use crate::{
    api::{
        ApiClient,
        models::{Torrent, TorrentFile},
    },
    cli::DetailArgs,
    format::{display_count, display_size, display_text, strip_bbcode, write_json},
};

#[derive(Serialize)]
struct Detail {
    #[serde(flatten)]
    torrent: Torrent,
    #[serde(skip_serializing_if = "Option::is_none")]
    files: Option<Vec<TorrentFile>>,
}

pub fn run(api: &ApiClient, args: DetailArgs) -> Result<()> {
    let mut torrent = api.detail(args.id)?;
    if !args.raw {
        torrent.descr = torrent.descr.as_deref().map(strip_bbcode);
    }
    let files = args.files.then(|| api.files(args.id)).transpose()?;

    let detail = Detail { torrent, files };
    if args.json {
        return write_json(&detail);
    }
    print_detail(detail)
}

fn print_detail(Detail { torrent, files }: Detail) -> Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{}", torrent.name)?;
    if let Some(subtitle) = torrent
        .small_descr
        .filter(|subtitle| !subtitle.trim().is_empty())
    {
        writeln!(out, "{subtitle}")?;
    }

    let status = torrent.status.as_ref();
    writeln!(out, "ID: {}", torrent.id)?;
    writeln!(out, "分类: {}", display_text(torrent.category.as_deref()))?;
    writeln!(out, "大小: {}", display_size(torrent.size))?;
    writeln!(
        out,
        "做种/下载/完成: {}/{}/{}",
        display_count(status.and_then(|status| status.seeders)),
        display_count(status.and_then(|status| status.leechers)),
        display_count(status.and_then(|status| status.times_completed))
    )?;
    writeln!(
        out,
        "促销: {}",
        display_text(status.and_then(|status| status.discount.as_deref()))
    )?;
    writeln!(
        out,
        "发布时间: {}",
        display_text(torrent.created_date.as_deref())
    )?;
    writeln!(out, "IMDb: {}", display_text(torrent.imdb.as_deref()))?;
    writeln!(out, "豆瓣: {}", display_text(torrent.douban.as_deref()))?;
    writeln!(out, "\n简介:\n{}", torrent.descr.as_deref().unwrap_or("-"))?;

    if let Some(files) = files {
        let mut table = Table::new();
        table
            .load_preset(UTF8_BORDERS_ONLY)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(["文件", "大小"]);
        for file in files {
            let (name, size) = file.name_and_size();
            table.add_row([display_text(name).to_owned(), display_size(size)]);
        }
        writeln!(out, "\n{table}")?;
    }

    Ok(())
}

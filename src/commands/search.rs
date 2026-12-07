use std::io::{self, Write};

use anyhow::Result;
use comfy_table::{ContentArrangement, Table, presets::UTF8_BORDERS_ONLY};

use crate::{
    api::ApiClient,
    cli::SearchArgs,
    format::{display_count, display_size, display_text, write_json},
};

pub fn run(api: &ApiClient, args: SearchArgs) -> Result<()> {
    let json = args.json;
    let page = api.search(&args.into_query())?;

    if json {
        return write_json(&page);
    }

    let mut table = Table::new();
    table
        .load_preset(UTF8_BORDERS_ONLY)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(["ID", "促销", "大小", "做种/下载", "标题", "发布时间"]);

    for torrent in page.data {
        let title = match torrent
            .small_descr
            .filter(|subtitle| !subtitle.trim().is_empty())
        {
            Some(subtitle) => format!("{}\n{subtitle}", torrent.name),
            None => torrent.name,
        };
        let status = torrent.status.as_ref();
        table.add_row([
            torrent.id.to_string(),
            display_text(status.and_then(|status| status.discount.as_deref())).to_owned(),
            display_size(torrent.size),
            format!(
                "{}/{}",
                display_count(status.and_then(|status| status.seeders)),
                display_count(status.and_then(|status| status.leechers))
            ),
            title,
            display_text(torrent.created_date.as_deref()).to_owned(),
        ]);
    }

    writeln!(io::stdout().lock(), "{table}")?;
    Ok(())
}

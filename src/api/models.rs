use anyhow::{Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Number, Value};

#[derive(Deserialize)]
#[serde(untagged)]
enum NumberOrText {
    Number(Number),
    Text(String),
}

impl NumberOrText {
    fn as_u64<E: de::Error>(&self) -> Result<u64, E> {
        match self {
            Self::Number(number) => number
                .as_u64()
                .ok_or_else(|| E::custom("expected an unsigned integer")),
            Self::Text(text) => text.parse().map_err(E::custom),
        }
    }

    fn into_text(self) -> String {
        match self {
            Self::Number(number) => number.to_string(),
            Self::Text(text) => text,
        }
    }
}

fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    NumberOrText::deserialize(deserializer)?.as_u64()
}

fn optional_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u64>, D::Error> {
    Option::<NumberOrText>::deserialize(deserializer)?
        .map(|value| value.as_u64())
        .transpose()
}

fn optional_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<NumberOrText>::deserialize(deserializer)?.map(NumberOrText::into_text))
}

#[derive(Deserialize)]
pub(super) struct ApiResponse {
    code: NumberOrText,
    message: Option<String>,
    #[serde(default)]
    pub data: Value,
}

impl ApiResponse {
    pub fn check_code(&self) -> Result<()> {
        let success = match &self.code {
            NumberOrText::Number(code) => code.as_f64() == Some(0.0),
            NumberOrText::Text(code) => code == "0",
        };

        if !success {
            let code = match &self.code {
                NumberOrText::Number(code) => code.to_string(),
                NumberOrText::Text(code) => code.clone(),
            };
            let message = self.message.as_deref().unwrap_or("未提供错误消息");
            bail!("M-Team API 错误（code {code}）：{message}");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Normal,
    Adult,
    Movie,
    Tvshow,
    Music,
    Anime,
    Waterfall,
    Rss,
    Rankings,
    All,
}

#[derive(Clone, Copy, ValueEnum, Serialize)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Discount {
    Normal,
    #[value(name = "PERCENT_70")]
    #[serde(rename = "PERCENT_70")]
    Percent70,
    #[value(name = "PERCENT_50")]
    #[serde(rename = "PERCENT_50")]
    Percent50,
    Free,
    #[value(name = "_2X_FREE")]
    #[serde(rename = "_2X_FREE")]
    DoubleFree,
    #[value(name = "_2X")]
    #[serde(rename = "_2X")]
    Double,
    #[value(name = "_2X_PERCENT_50")]
    #[serde(rename = "_2X_PERCENT_50")]
    DoublePercent50,
}

#[derive(Clone, Copy, ValueEnum, Serialize)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SortField {
    CreatedDate,
    Size,
    Seeders,
    Leechers,
    TimesCompleted,
    Name,
}

#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentSearch {
    pub page_number: u32,
    pub page_size: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    pub mode: Mode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<Discount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_field: Option<SortField>,
    pub sort_direction: SortDirection,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPage {
    #[serde(default, deserialize_with = "optional_number")]
    pub page_number: Option<u64>,
    #[serde(default, deserialize_with = "optional_number")]
    pub page_size: Option<u64>,
    #[serde(default, deserialize_with = "optional_number")]
    pub total: Option<u64>,
    #[serde(default, deserialize_with = "optional_number")]
    pub total_pages: Option<u64>,
    pub data: Vec<Torrent>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Torrent {
    #[serde(deserialize_with = "number")]
    pub id: u64,
    pub name: String,
    pub small_descr: Option<String>,
    #[serde(default, deserialize_with = "optional_text")]
    pub category: Option<String>,
    #[serde(default, deserialize_with = "optional_number")]
    pub size: Option<u64>,
    pub status: Option<TorrentStatus>,
    pub created_date: Option<String>,
    #[serde(default, deserialize_with = "optional_text")]
    pub imdb: Option<String>,
    #[serde(default, deserialize_with = "optional_text")]
    pub douban: Option<String>,
    #[serde(alias = "description", skip_serializing_if = "Option::is_none")]
    pub descr: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentStatus {
    pub discount: Option<String>,
    #[serde(default, deserialize_with = "optional_number")]
    pub seeders: Option<u64>,
    #[serde(default, deserialize_with = "optional_number")]
    pub leechers: Option<u64>,
    #[serde(default, deserialize_with = "optional_number")]
    pub times_completed: Option<u64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum TorrentFiles {
    List(Vec<TorrentFile>),
    Wrapped {
        #[serde(alias = "data")]
        files: Vec<TorrentFile>,
    },
}

impl TorrentFiles {
    pub fn into_list(self) -> Vec<TorrentFile> {
        match self {
            Self::List(files) | Self::Wrapped { files } => files,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum TorrentFile {
    Path(String),
    Entry {
        #[serde(alias = "filePath")]
        path: Option<String>,
        #[serde(alias = "fileName", alias = "filename")]
        name: Option<String>,
        #[serde(
            default,
            deserialize_with = "optional_number",
            alias = "length",
            alias = "fileSize"
        )]
        size: Option<u64>,
    },
}

impl TorrentFile {
    pub fn name_and_size(&self) -> (Option<&str>, Option<u64>) {
        match self {
            Self::Path(path) => (Some(path), None),
            Self::Entry { path, name, size } => (path.as_deref().or(name.as_deref()), *size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_numeric_and_string_success_codes() {
        for code in [serde_json::json!(0), serde_json::json!("0")] {
            let response: ApiResponse =
                serde_json::from_value(serde_json::json!({ "code": code, "data": [] })).unwrap();
            assert!(response.check_code().is_ok());
        }
    }

    #[test]
    fn reports_error_code_and_message_regardless_of_data_shape() {
        for code in [serde_json::json!(123), serde_json::json!("123")] {
            let response: ApiResponse = serde_json::from_value(serde_json::json!({
                "code": code, "message": "invalid key", "data": "unexpected"
            }))
            .unwrap();
            let error = response.check_code().unwrap_err().to_string();
            assert!(error.contains("123"));
            assert!(error.contains("invalid key"));
        }
    }

    #[test]
    fn decodes_mixed_numeric_types_in_search_results() {
        let page: SearchPage = serde_json::from_str(
            r#"{"pageNumber":"2","pageSize":20,"total":"21","totalPages":2,"data":[
                {"id":"9007199254740993","name":"Example","size":1024,"status":{
                    "seeders":"7","leechers":1,"timesCompleted":"200"
                }},
                {"id":8,"name":"Another","size":"2048","status":{
                    "seeders":8,"leechers":"2","timesCompleted":201
                }}
            ]}"#,
        )
        .unwrap();
        assert_eq!(page.page_number, Some(2));
        assert_eq!(page.page_size, Some(20));
        assert_eq!(page.total, Some(21));
        assert_eq!(page.total_pages, Some(2));
        let values: Vec<_> = page
            .data
            .iter()
            .map(|torrent| {
                let status = torrent.status.as_ref().unwrap();
                (
                    torrent.id,
                    torrent.size,
                    status.seeders,
                    status.leechers,
                    status.times_completed,
                )
            })
            .collect();
        assert_eq!(
            values,
            [
                (9007199254740993, Some(1024), Some(7), Some(1), Some(200)),
                (8, Some(2048), Some(8), Some(2), Some(201)),
            ],
        );
    }

    #[test]
    fn accepts_string_file_sizes() {
        let files: TorrentFiles =
            serde_json::from_str(r#"{"files":[{"fileName":"movie.mkv","size":"123"}]}"#).unwrap();
        assert_eq!(
            files.into_list()[0].name_and_size(),
            (Some("movie.mkv"), Some(123))
        );
    }
}

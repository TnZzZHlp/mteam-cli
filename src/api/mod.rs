pub mod models;

use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::{
    Url,
    blocking::{Client, ClientBuilder, RequestBuilder},
    header::{HeaderValue, ORIGIN},
    redirect::Policy,
};
use serde::de::DeserializeOwned;

use self::models::{ApiResponse, SearchPage, Torrent, TorrentFile, TorrentFiles, TorrentSearch};

const DETAIL_ORIGIN: &str = "https://kp.m-team.cc";
const API_KEY_HEADER: &str = "x-api-key";

pub struct ApiClient {
    client: Client,
    base_url: Url,
    api_key: HeaderValue,
}

pub fn parse_base_url(value: &str) -> Result<Url> {
    let url = parse_http_url(value).context("无效的 API 基础 URL")?;
    ensure!(
        url.query().is_none() && url.fragment().is_none(),
        "API 基础 URL 不能包含查询参数或片段"
    );
    Ok(url)
}

fn parse_http_url(value: &str) -> Result<Url> {
    let url = Url::parse(value)?;
    ensure!(
        matches!(url.scheme(), "http" | "https") && url.has_host(),
        "URL 必须是绝对 HTTP 或 HTTPS 地址"
    );
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "URL 不能包含用户名或密码"
    );
    Ok(url)
}

pub fn http_client() -> ClientBuilder {
    Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("mteam-cli/", env!("CARGO_PKG_VERSION")))
}

impl ApiClient {
    pub fn new(base_url: &str, api_key: &str) -> Result<Self> {
        let base_url = parse_base_url(base_url)?;
        let mut api_key = HeaderValue::from_str(api_key).context("API Key 含有非法的请求头字符")?;
        api_key.set_sensitive(true);

        Ok(Self {
            client: http_client().redirect(Policy::none()).build()?,
            base_url,
            api_key,
        })
    }

    pub fn search(&self, query: &TorrentSearch) -> Result<SearchPage> {
        self.call("search", self.post("search").json(query))
    }

    pub fn detail(&self, id: u64) -> Result<Torrent> {
        self.call(
            "detail",
            self.post("detail")
                .query(&[("id", id.to_string()), ("origin", DETAIL_ORIGIN.to_owned())])
                .header(ORIGIN, DETAIL_ORIGIN),
        )
    }

    pub fn files(&self, id: u64) -> Result<Vec<TorrentFile>> {
        let files: TorrentFiles = self.call("files", self.post("files").query(&[("id", id)]))?;
        Ok(files.into_list())
    }

    pub fn download_url(&self, id: u64) -> Result<Url> {
        let url: String = self.call("genDlToken", self.post("genDlToken").query(&[("id", id)]))?;
        parse_http_url(&url).context("API 返回了无效的下载链接")
    }

    fn post(&self, endpoint: &str) -> RequestBuilder {
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .expect("HTTP URLs support path segments")
            .pop_if_empty()
            .extend(["torrent", endpoint]);

        self.client
            .post(url)
            .header(API_KEY_HEADER, self.api_key.clone())
    }

    fn call<T: DeserializeOwned>(&self, endpoint: &str, request: RequestBuilder) -> Result<T> {
        let response = request
            .send()
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("请求 /torrent/{endpoint} 失败"))?;
        let status = response.status();
        let envelope: ApiResponse = response
            .json()
            .map_err(reqwest::Error::without_url)
            .with_context(|| {
                format!("/torrent/{endpoint} 未返回有效的 API 响应（HTTP {status}）")
            })?;

        envelope.check_code()?;
        ensure!(
            status.is_success(),
            "/torrent/{endpoint} 返回 HTTP {status}"
        );
        serde_json::from_value(envelope.data)
            .with_context(|| format!("/torrent/{endpoint} 返回的数据格式无效"))
    }
}

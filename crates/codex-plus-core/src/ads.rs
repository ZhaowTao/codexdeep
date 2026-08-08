//! 推荐内容（广告）已从 Codexdeep 移除。
//!
//! 保留接口签名以便调用方（manager 命令、launcher、bridge /ads 路由）无需改动，
//! 所有入口统一返回空列表。
use serde_json::{Value, json};

pub fn cache_busted_ad_url(url: &str, version: u128) -> String {
    let separator = if url.contains('?') { '&' } else { '?' };
    format!("{url}{separator}v={version}")
}

pub fn normalize_ad_payload(_payload: Value) -> Value {
    json!({ "version": 1, "ads": [] })
}

pub async fn fetch_ad_list() -> anyhow::Result<Value> {
    Ok(json!({ "version": 1, "ads": [] }))
}

pub async fn fetch_ad_list_from_urls<S>(_urls: &[S]) -> anyhow::Result<Value>
where
    S: AsRef<str>,
{
    fetch_ad_list().await
}

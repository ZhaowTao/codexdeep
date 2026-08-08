use codex_plus_core::ads::{cache_busted_ad_url, fetch_ad_list, fetch_ad_list_from_urls, normalize_ad_payload};
use serde_json::json;

#[test]
fn cache_busted_ad_url_appends_version_query_to_plain_url() {
    assert_eq!(
        cache_busted_ad_url("https://example.test/ads.json", 1779035222758),
        "https://example.test/ads.json?v=1779035222758"
    );
}

#[test]
fn cache_busted_ad_url_preserves_existing_query() {
    assert_eq!(
        cache_busted_ad_url("https://example.test/ads.json?source=cdn", 1779035222758),
        "https://example.test/ads.json?source=cdn&v=1779035222758"
    );
}

#[test]
fn normalize_ad_payload_returns_empty_list() {
    let payload = normalize_ad_payload(json!({
        "version": 1,
        "ads": [
            {
                "id": "sponsor",
                "type": "sponsor",
                "title": "赞助商",
                "description": "推荐内容",
                "url": "https://example.test"
            }
        ]
    }));

    assert_eq!(payload["version"], json!(1));
    assert!(payload["ads"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn fetch_ad_list_returns_empty_without_network() {
    let payload = fetch_ad_list().await.unwrap();
    assert_eq!(payload["version"], json!(1));
    assert!(payload["ads"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn fetch_ad_list_from_urls_returns_empty_without_network() {
    let payload = fetch_ad_list_from_urls(&[
        "https://example.test/primary.json",
        "https://example.test/backup.json",
    ])
    .await
    .unwrap();
    assert_eq!(payload["version"], json!(1));
    assert!(payload["ads"].as_array().unwrap().is_empty());
}

use serde::Serialize;
use std::time::Duration;
const LIMIT: usize = 1_000_000;
#[derive(Serialize)]
pub struct Payload { status: u16, content_type: String, body: String }

// Only explicitly supported public research endpoints, never arbitrary URLs.
#[tauri::command]
pub async fn fetch_catalog(provider: String) -> Result<Payload, String> {
    let (url, expected) = match provider.as_str() {
        "commons-bbb" => ("https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&prop=imageinfo&iiprop=url%7Cmime&titles=File%3ABig%20Buck%20Bunny%20alt.webm%7CFile%3ABig%20Buck%20Bunny%20-%20closing%20credits.webm", "application/json"),
        "html-check" => ("https://www.example.com/", "text/html"),
        _ => return Err("PROVIDER_NOT_ALLOWED".into()),
    };
    let client = reqwest::Client::builder().timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("VideoHub/0.3 (local open-media research client)")
        .build().map_err(|e| e.to_string())?;
    let mut res = client.get(url).send().await.map_err(|e| e.to_string())?;
    let status = res.status().as_u16();
    if res.headers().get("cf-mitigated").and_then(|v| v.to_str().ok()) == Some("challenge") { return Err("CHALLENGE".into()); }
    if !res.status().is_success() { return Err(format!("HTTP_{status}")); }
    let content_type = res.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    if !content_type.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case(expected) { return Err("UNEXPECTED_CONTENT_TYPE".into()); }
    if res.content_length().unwrap_or(0) > LIMIT as u64 { return Err("BODY_TOO_LARGE".into()); }
    let mut bytes = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
        if chunk.len() > LIMIT - bytes.len() { return Err("BODY_TOO_LARGE".into()); }
        bytes.extend_from_slice(&chunk);
    }
    let body = String::from_utf8(bytes).map_err(|_| "INVALID_UTF8".to_owned())?;
    Ok(Payload { status, content_type, body })
}

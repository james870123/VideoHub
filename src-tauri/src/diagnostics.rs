use serde::Serialize;
use std::time::Duration;

#[derive(Serialize)]
pub struct Probe { status: u16, outcome: &'static str, headers: Vec<(String,String)> }

// Fixed, public test endpoint; no cookies, redirects, credentials or response body.
#[tauri::command]
pub async fn probe() -> Result<Probe, String> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())?;
    let response = client.head("https://www.example.com/").send().await.map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    let challenge = response.headers().get("cf-mitigated").and_then(|v| v.to_str().ok()) == Some("challenge");
    let outcome = classify(status, challenge);
    let headers = ["server", "content-type", "cf-mitigated", "cf-ray", "cache-control", "alt-svc"]
        .iter().filter_map(|&name| response.headers().get(name).and_then(|v| v.to_str().ok()).map(|v| (name.to_owned(), v.to_owned()))).collect();
    Ok(Probe { status, outcome, headers })
}
fn classify(status: u16, challenge: bool) -> &'static str {
    if challenge { return "CHALLENGE"; }
    match status { 200..=299 => "OK", 300..=399 => "REDIRECT", 403 => "ACCESS_DENIED", 429 => "RATE_LIMITED", _ => "HTTP_ERROR" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn classification() {
        assert_eq!(classify(403,true),"CHALLENGE");
        assert_eq!(classify(403,false),"ACCESS_DENIED");
        assert_eq!(classify(429,false),"RATE_LIMITED");
        assert_eq!(classify(200,false),"OK");
        assert_eq!(classify(302,false),"REDIRECT");
    }
}

use std::time::Duration;

use reqwest::Client;

use crate::ScrapeError;

const DEFAULT_USER_AGENT: &str =
    "rabbitScraper/0.1 (+https://example.local/rabbitScraper; research/education)";

fn client() -> Result<Client, ScrapeError> {
    Ok(Client::builder()
        .user_agent(DEFAULT_USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?)
}

pub async fn fetch_html(url: &str) -> Result<String, ScrapeError> {
    let client = client()?;
    let response = client.get(url).send().await?;
    if !response.status().is_success() {
        return Err(ScrapeError::HttpStatus {
            status: response.status().as_u16(),
            url: url.to_string(),
        });
    }
    Ok(response.text().await?)
}

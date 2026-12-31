use std::time::Duration;

use anyhow::{Result, bail};
use reqwest::{Client, StatusCode};
use thiserror::Error;

const API_URL: &str = "https://api.steampowered.com/IDOTA2Match_570";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Error)]
#[error("Steam rate limit reached")]
pub struct RateLimited;

pub struct SteamClient {
    client: Client,
    api_key: String,
}

impl SteamClient {
    pub fn new(api_key: String) -> Result<Self> {
        let client = Client::builder().timeout(TIMEOUT).build()?;

        Ok(Self { client, api_key })
    }

    pub async fn get(&self, method: &str, query: &[(&str, u64)]) -> Result<Vec<u8>> {
        let response = self
            .client
            .get(format!("{API_URL}/{method}/v1/"))
            .query(&[("key", &self.api_key)])
            .query(query)
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;

        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            return Err(RateLimited.into());
        }
        if !status.is_success() {
            bail!("Steam responded with {status}");
        }

        let body = response
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)?;

        Ok(body.to_vec())
    }
}

mod client;

use std::time::Duration;

use anyhow::Result;
use parser::Batch;
use tokio::time::{Instant, sleep, sleep_until};
use tracing::{debug, warn};

use crate::client::{RateLimited, SteamClient};

const PAGE_SIZE: u64 = 100;
const FULL_PAGE: usize = 90;
const START_INTERVAL: Duration = Duration::from_secs(4);
const MIN_INTERVAL: Duration = Duration::from_secs(3);
const MAX_INTERVAL: Duration = Duration::from_secs(6);
const IDLE_DELAY: Duration = Duration::from_secs(4);
const FIRST_RETRY: Duration = Duration::from_secs(2);
const MAX_RETRY: Duration = Duration::from_secs(60);

pub struct Collector {
    client: SteamClient,
    interval: Duration,
    next_request: Instant,
}

impl Collector {
    pub fn new(api_key: String) -> Result<Self> {
        Ok(Self {
            client: SteamClient::new(api_key)?,
            interval: START_INTERVAL,
            next_request: Instant::now(),
        })
    }

    pub async fn latest_seq_num(&self) -> Result<u64> {
        let query = [("matches_requested", 1)];
        let body = self.client.get("GetMatchHistory", &query).await?;

        parser::parse_latest_seq_num(&body)
    }

    pub async fn next_batch(&mut self, seq_num: u64) -> Batch {
        let mut delay = FIRST_RETRY;

        loop {
            sleep_until(self.next_request).await;
            self.next_request = Instant::now() + self.interval;

            match self.fetch_batch(seq_num).await {
                Ok(batch) => {
                    self.speed_up();
                    return batch;
                }
                Err(error) => {
                    let is_rate_limited = error.is::<RateLimited>();
                    let is_first_failure = delay == FIRST_RETRY;

                    if is_rate_limited {
                        self.slow_down();
                    }

                    if is_rate_limited && is_first_failure {
                        debug!("Steam request failed: {error:#}");
                    } else {
                        warn!("Steam request failed: {error:#}");
                    }
                }
            }

            sleep(delay).await;
            delay = MAX_RETRY.min(delay * 2);
        }
    }

    fn speed_up(&mut self) {
        self.interval = MIN_INTERVAL.max(self.interval.mul_f64(0.99));
    }

    fn slow_down(&mut self) {
        self.interval = MAX_INTERVAL.min(self.interval.mul_f64(1.1));
    }

    pub async fn wait_for_matches(&self, batch: &Batch) {
        let reached_latest = batch.received < FULL_PAGE;

        if reached_latest {
            sleep(IDLE_DELAY).await;
        }
    }

    async fn fetch_batch(&self, seq_num: u64) -> Result<Batch> {
        let query = [
            ("start_at_match_seq_num", seq_num),
            ("matches_requested", PAGE_SIZE),
        ];
        let body = self
            .client
            .get("GetMatchHistoryBySequenceNum", &query)
            .await?;

        parser::parse_batch(&body)
    }
}

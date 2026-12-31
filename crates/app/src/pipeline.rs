use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::Result;
use collector::Collector;
use domain::Alert;
use notify::{Console, Messages, Session};
use parser::Batch;
use rules::RuleSet;
use storage::Storage;
use tracing::{info, warn};

use crate::stats::Stats;

const REPORT_INTERVAL: Duration = Duration::from_secs(60);
const MAX_LAG_SECS: u64 = 12 * 60 * 60;

pub struct Pipeline {
    pub collector: Collector,
    pub rules: RuleSet,
    pub messages: Arc<Messages>,
    pub channels: Vec<&'static str>,
    pub storage: Arc<Storage>,
}

impl Pipeline {
    pub async fn run(mut self) -> Result<()> {
        let mut stats = Stats::new();
        let mut cooldown = self.messages.cooldown();
        let mut last_report = Instant::now();
        let mut seq_num = self.start_seq_num().await?;

        info!("starting from match_seq_num {seq_num}");

        loop {
            let batch = self.collector.next_batch(seq_num).await;
            if batch.skipped > 0 {
                warn!("{} matches could not be parsed", batch.skipped);
            }

            let alerts = self.find_alerts(&batch, &mut stats);
            let alerts = cooldown.filter(&alerts);

            if let Some(last) = batch.last_seq_num {
                seq_num = last + 1;
                self.storage
                    .save_progress(seq_num, &self.channels, &alerts)?;
            }

            for alert in &alerts {
                Console.send(&self.messages.for_alert(alert)).await?;
            }

            if last_report.elapsed() >= REPORT_INTERVAL {
                stats.log();
                self.storage.delete_old_alerts()?;
                last_report = Instant::now();
            }

            if stats.lag_secs() > MAX_LAG_SECS {
                seq_num = self.skip_to_latest(seq_num).await;
            }

            self.collector.wait_for_matches(&batch).await;
        }
    }

    async fn start_seq_num(&self) -> Result<u64> {
        match self.storage.cursor()? {
            Some(seq_num) => Ok(seq_num),
            None => self.collector.latest_seq_num().await,
        }
    }

    async fn skip_to_latest(&self, seq_num: u64) -> u64 {
        match self.collector.latest_seq_num().await {
            Ok(latest) => {
                warn!("lag is over 12 hours, skipping from {seq_num} to {latest}");
                latest
            }
            Err(error) => {
                warn!("cannot skip to the latest match: {error:#}");
                seq_num
            }
        }
    }

    fn find_alerts(&self, batch: &Batch, stats: &mut Stats) -> Vec<Alert> {
        let mut alerts = Vec::new();
        stats.add_batch(batch);

        for game in &batch.matches {
            if !rules::is_supported(&game.info) {
                continue;
            }
            stats.add_accepted();

            if let Some(alert) = self.rules.check(game) {
                stats.add_alert(&alert);
                alerts.push(alert);
            }
        }

        alerts
    }
}

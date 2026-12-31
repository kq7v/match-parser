use std::{
    collections::BTreeMap,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use domain::Alert;
use parser::Batch;
use tracing::info;

pub struct Stats {
    started: Instant,
    received: usize,
    skipped: usize,
    accepted: usize,
    rule_hits: BTreeMap<String, usize>,
    last_match_end: Option<u64>,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            received: 0,
            skipped: 0,
            accepted: 0,
            rule_hits: BTreeMap::new(),
            last_match_end: None,
        }
    }

    pub fn add_batch(&mut self, batch: &Batch) {
        self.received += batch.received;
        self.skipped += batch.skipped;

        if let Some(game) = batch.matches.last() {
            let match_end = game.info.start_time + u64::from(game.info.duration);
            self.last_match_end = Some(match_end);
        }
    }

    pub fn add_accepted(&mut self) {
        self.accepted += 1;
    }

    pub fn add_alert(&mut self, alert: &Alert) {
        for hit in &alert.hits {
            *self.rule_hits.entry(hit.rule.clone()).or_default() += 1;
        }
    }

    pub fn lag_secs(&self) -> u64 {
        self.last_match_end
            .map(|match_end| unix_now().saturating_sub(match_end))
            .unwrap_or(0)
    }

    pub fn log(&self) {
        let per_second = self.received as u64 / self.started.elapsed().as_secs().max(1);

        info!(
            received = self.received,
            per_second,
            skipped = self.skipped,
            checked = self.accepted,
            lag_minutes = self.lag_secs() / 60,
            rule_hits = ?self.rule_hits,
            "stats"
        );
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use domain::Alert;

pub struct Cooldown {
    duration: Duration,
    reported: HashMap<String, Instant>,
}

impl Cooldown {
    pub fn new(minutes: u64) -> Self {
        Self {
            duration: Duration::from_secs(minutes * 60),
            reported: HashMap::new(),
        }
    }

    pub fn filter(&mut self, alerts: &[Alert]) -> Vec<Alert> {
        let mut fresh_alerts = Vec::new();

        for alert in alerts {
            let mut alert = alert.clone();
            alert.hits.retain(|hit| !self.is_active(&hit.title));

            for hit in &alert.hits {
                self.reported.insert(hit.title.clone(), Instant::now());
            }

            if !alert.hits.is_empty() {
                fresh_alerts.push(alert);
            }
        }

        fresh_alerts
    }

    fn is_active(&self, problem: &str) -> bool {
        self.reported
            .get(problem)
            .is_some_and(|reported| reported.elapsed() < self.duration)
    }
}

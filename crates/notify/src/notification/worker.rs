use std::{sync::Arc, time::Duration};

use anyhow::Result;
use domain::Alert;
use storage::{QueuedAlert, Storage};
use tokio::time::{MissedTickBehavior, interval, sleep};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

use super::{Integration, Messages, Notification, NotifyError, Session};

const SEND_INTERVAL: Duration = Duration::from_secs(30);
const RETRY_DELAY: Duration = Duration::from_secs(30);
const MAX_SINGLE_ALERTS: usize = 20;
const MAX_DIGEST_ALERTS: u32 = 1000;

pub struct Worker {
    integration: Box<dyn Integration>,
    messages: Arc<Messages>,
    storage: Arc<Storage>,
}

impl Worker {
    pub fn new(
        integration: Box<dyn Integration>,
        messages: Arc<Messages>,
        storage: Arc<Storage>,
    ) -> Self {
        Self {
            integration,
            messages,
            storage,
        }
    }

    pub async fn run(self, stop: CancellationToken) {
        let session = tokio::select! {
            _ = stop.cancelled() => return,
            session = self.start() => session,
        };

        let mut timer = interval(SEND_INTERVAL);
        timer.set_missed_tick_behavior(MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                _ = stop.cancelled() => return,
                _ = timer.tick() => {}
            }

            if let Err(error) = self.send_next(session.as_ref()).await {
                warn!(
                    "{}: not sent, will retry: {error:#}",
                    self.integration.name()
                );
                timer.reset_after(RETRY_DELAY);
            }
        }
    }

    async fn start(&self) -> Box<dyn Session> {
        let name = self.integration.name();

        loop {
            match self.integration.start().await {
                Ok(session) => {
                    info!("{name}: connected");
                    return session;
                }
                Err(error) => warn!("{name}: not connected, will retry: {error}"),
            }

            sleep(RETRY_DELAY).await;
        }
    }

    async fn send_next(&self, session: &dyn Session) -> Result<()> {
        let queue = self.next_alerts()?;
        if queue.is_empty() {
            return Ok(());
        }

        let name = self.integration.name();
        let ids: Vec<i64> = queue.iter().map(|queued| queued.id).collect();
        let notification = self.build_notification(&queue);

        match session.send(&notification).await {
            Ok(()) => {
                info!("{name}: sent `{}`", notification.title);
                self.storage.mark_sent(&ids)
            }
            Err(NotifyError::Rejected(reason)) => {
                error!("{name}: rejected `{}`: {reason}", notification.title);
                self.storage.mark_failed(&ids)
            }
            Err(error) => Err(error.into()),
        }
    }

    fn next_alerts(&self) -> Result<Vec<QueuedAlert>> {
        let mut queue = self
            .storage
            .pending(self.integration.name(), MAX_DIGEST_ALERTS)?;

        let needs_digest = queue.len() > MAX_SINGLE_ALERTS;
        if !needs_digest {
            queue.truncate(1);
        }

        Ok(queue)
    }

    fn build_notification(&self, queue: &[QueuedAlert]) -> Notification {
        if let [queued] = queue {
            return self.messages.for_alert(&queued.alert);
        }

        let alerts: Vec<&Alert> = queue.iter().map(|queued| &queued.alert).collect();
        self.messages.for_digest(&alerts)
    }
}

use async_trait::async_trait;
use tracing::warn;

use crate::notification::{Notification, NotifyError, Session};

pub struct Console;

#[async_trait]
impl Session for Console {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        warn!("\n{}\n", notification.text());

        Ok(())
    }
}

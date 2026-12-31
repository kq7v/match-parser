use async_trait::async_trait;
use thiserror::Error;

use super::Notification;

#[async_trait]
pub trait Integration: Send + Sync {
    fn name(&self) -> &'static str;

    async fn start(&self) -> Result<Box<dyn Session>, NotifyError>;
}

#[async_trait]
pub trait Session: Send + Sync {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError>;
}

#[derive(Debug, Error)]
pub enum NotifyError {
    #[error("{0}")]
    Temporary(String),
    #[error("{0}")]
    Rejected(String),
}

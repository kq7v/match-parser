use async_trait::async_trait;
use discord_user::{DiscordError, client::DiscordHttpClient, route::Route};
use serde_json::{Value, json};

use crate::notification::{Notification, NotifyError, Session};

const MAX_LENGTH: usize = 2000;
const NO_PREVIEW: u32 = 4;

pub struct DiscordSession {
    pub client: DiscordHttpClient,
    pub channel_id: u64,
}

#[async_trait]
impl Session for DiscordSession {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        let route = Route::CreateMessage {
            channel_id: self.channel_id,
        };
        let text: String = notification.text().chars().take(MAX_LENGTH).collect();
        let body = json!({ "content": text, "flags": NO_PREVIEW });

        self.client.post::<Value, _>(route, body).await?;

        Ok(())
    }
}

impl From<DiscordError> for NotifyError {
    fn from(error: DiscordError) -> Self {
        match error {
            DiscordError::InvalidRequest(reason) => Self::Rejected(reason),
            error => Self::Temporary(error.to_string()),
        }
    }
}

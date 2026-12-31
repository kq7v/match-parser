mod config;
mod session;

use async_trait::async_trait;
use discord_user::{
    client::{DiscordHttpClient, ResendPolicy},
    route::Route,
};
use serde_json::Value;

use crate::notification::{Integration, NotifyError, Session};

pub use config::DiscordConfig;
use session::DiscordSession;

#[async_trait]
impl Integration for DiscordConfig {
    fn name(&self) -> &'static str {
        "discord"
    }

    async fn start(&self) -> Result<Box<dyn Session>, NotifyError> {
        let client = DiscordHttpClient::new(self.token.clone(), None, false)
            .with_resend_policy(ResendPolicy::Never);

        client.get::<Value>(Route::GetMe).await?;

        Ok(Box::new(DiscordSession {
            client,
            channel_id: self.channel.id(),
        }))
    }
}

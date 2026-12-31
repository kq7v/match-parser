mod config;
mod session;

use async_trait::async_trait;
use teloxide_core::{Bot, prelude::Requester};

use crate::notification::{Integration, NotifyError, Session};

pub use config::TelegramConfig;
use session::TelegramSession;

#[async_trait]
impl Integration for TelegramConfig {
    fn name(&self) -> &'static str {
        "telegram"
    }

    async fn start(&self) -> Result<Box<dyn Session>, NotifyError> {
        let bot = Bot::new(&self.token);
        bot.get_me().await?;

        Ok(Box::new(TelegramSession {
            bot,
            chat_id: self.channel.chat_id(),
            topic_id: self.channel.topic_id(),
        }))
    }
}

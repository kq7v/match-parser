use async_trait::async_trait;
use teloxide_core::{
    ApiError, Bot, RequestError,
    prelude::*,
    types::{LinkPreviewOptions, MessageId, ThreadId},
};

use crate::notification::{Notification, NotifyError, Session};

const NO_PREVIEW: LinkPreviewOptions = LinkPreviewOptions {
    is_disabled: true,
    url: None,
    prefer_small_media: false,
    prefer_large_media: false,
    show_above_text: false,
};

pub struct TelegramSession {
    pub bot: Bot,
    pub chat_id: i64,
    pub topic_id: Option<i32>,
}

#[async_trait]
impl Session for TelegramSession {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        let mut request = self
            .bot
            .send_message(ChatId(self.chat_id), notification.text())
            .link_preview_options(NO_PREVIEW);

        if let Some(topic_id) = self.topic_id {
            request = request.message_thread_id(ThreadId(MessageId(topic_id)));
        }

        request.await?;

        Ok(())
    }
}

impl From<RequestError> for NotifyError {
    fn from(error: RequestError) -> Self {
        let reason = error.to_string();

        match error {
            RequestError::InvalidJson { .. }
            | RequestError::Api(ApiError::MessageIsTooLong | ApiError::MessageTextIsEmpty) => {
                Self::Rejected(reason)
            }
            _ => Self::Temporary(reason),
        }
    }
}

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TelegramConfig {
    pub token: String,
    pub channel: TelegramChannel,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TelegramChannel {
    Chat { id: i64 },
    Topic { id: i32, chat_id: i64 },
}

impl TelegramConfig {
    pub fn is_enabled(&self) -> bool {
        !self.token.is_empty()
    }
}

impl TelegramChannel {
    pub fn chat_id(&self) -> i64 {
        match self {
            Self::Chat { id } => *id,
            Self::Topic { chat_id, .. } => *chat_id,
        }
    }

    pub fn topic_id(&self) -> Option<i32> {
        match self {
            Self::Chat { .. } => None,
            Self::Topic { id, .. } => Some(*id),
        }
    }
}

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscordConfig {
    pub token: String,
    pub channel: DiscordChannel,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DiscordChannel {
    Text { id: u64 },
    Topic { id: u64 },
}

impl DiscordConfig {
    pub fn is_enabled(&self) -> bool {
        !self.token.is_empty()
    }
}

impl DiscordChannel {
    pub fn id(&self) -> u64 {
        match self {
            Self::Text { id } => *id,
            Self::Topic { id } => *id,
        }
    }
}

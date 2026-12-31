mod console;
mod discord;
mod telegram;

use serde::Deserialize;

use crate::notification::Integration;

pub use console::Console;
use discord::DiscordConfig;
use telegram::TelegramConfig;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NotifyConfig {
    discord: Option<DiscordConfig>,
    telegram: Option<TelegramConfig>,
}

impl NotifyConfig {
    pub fn integrations(self) -> Vec<Box<dyn Integration>> {
        let mut integrations: Vec<Box<dyn Integration>> = Vec::new();

        if let Some(discord) = self.discord.filter(DiscordConfig::is_enabled) {
            integrations.push(Box::new(discord));
        }

        if let Some(telegram) = self.telegram.filter(TelegramConfig::is_enabled) {
            integrations.push(Box::new(telegram));
        }

        integrations
    }
}

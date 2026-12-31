mod conditions;
mod metric;
mod template;

use anyhow::Result;
use domain::{GameMode, Hit, Match, Player};
use serde::Deserialize;

use conditions::{Conditions, ConditionsConfig};
use template::Template;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleConfig {
    title: String,
    message: String,
    #[serde(default = "all_pick")]
    modes: Vec<GameMode>,
    conditions: ConditionsConfig,
}

pub struct Rule {
    id: String,
    title: String,
    message: Template,
    modes: Vec<GameMode>,
    conditions: Conditions,
}

impl Rule {
    pub fn new(id: String, config: RuleConfig) -> Result<Self> {
        Ok(Self {
            id,
            title: config.title,
            message: Template::parse(&config.message)?,
            modes: config.modes,
            conditions: Conditions::new(config.conditions)?,
        })
    }

    pub fn check(&self, game: &Match, player: &Player) -> Option<Hit> {
        if !self.modes.contains(&game.info.mode) {
            return None;
        }

        if !self.conditions.matches(game, player) {
            return None;
        }

        Some(Hit {
            rule: self.id.clone(),
            title: self.title.clone(),
            message: self.message.render(game, player),
        })
    }
}

fn all_pick() -> Vec<GameMode> {
    vec![GameMode::AllPick]
}

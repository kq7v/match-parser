use std::collections::BTreeMap;

use anyhow::{Context, Result};
use domain::{Alert, Hit, Match, Player};

use crate::rule::{Rule, RuleConfig};

pub struct RuleSet {
    rules: Vec<Rule>,
}

impl RuleSet {
    pub fn new(configs: BTreeMap<String, RuleConfig>) -> Result<Self> {
        let mut rules = Vec::new();

        for (id, config) in configs {
            let rule = Rule::new(id.clone(), config).with_context(|| format!("rule `{id}`"))?;
            rules.push(rule);
        }

        Ok(Self { rules })
    }

    pub fn check(&self, game: &Match) -> Option<Alert> {
        let mut hits = Vec::new();

        for player in &game.players {
            hits.extend(self.check_player(game, player));
        }

        if hits.is_empty() {
            return None;
        }

        Some(Alert {
            game: game.info.clone(),
            hits,
        })
    }

    fn check_player(&self, game: &Match, player: &Player) -> Vec<Hit> {
        let mut hits: Vec<Hit> = Vec::new();

        for rule in &self.rules {
            let Some(hit) = rule.check(game, player) else {
                continue;
            };

            let is_reported = hits.iter().any(|other| other.title == hit.title);
            if !is_reported {
                hits.push(hit);
            }
        }

        hits
    }
}

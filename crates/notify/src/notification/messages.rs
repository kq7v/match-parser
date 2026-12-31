use std::collections::BTreeMap;

use domain::{Alert, GameMode, Lobby, MatchInfo};
use serde::Deserialize;

use super::{Cooldown, Notification, Section};

const MAX_SECTIONS: usize = 10;
const MAX_LINKS: usize = 3;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Messages {
    cooldown_minutes: u64,
    match_title: String,
    match_url: String,
    digest_title: String,
    ranked: String,
    unranked: String,
    dark_carnival: String,
    signature: String,
}

impl Messages {
    pub fn cooldown(&self) -> Cooldown {
        Cooldown::new(self.cooldown_minutes)
    }

    pub fn for_alert(&self, alert: &Alert) -> Notification {
        let mut lines_by_problem: BTreeMap<&str, Vec<String>> = BTreeMap::new();

        for hit in &alert.hits {
            let lines = lines_by_problem.entry(&hit.title).or_default();
            lines.push(hit.message.clone());
        }

        let mut sections = Vec::new();
        for (title, lines) in lines_by_problem.into_iter().take(MAX_SECTIONS) {
            sections.push(Section {
                title: title.to_string(),
                lines,
            });
        }

        Notification {
            title: self.match_title(&alert.game),
            url: Some(self.match_url(alert.game.id)),
            signature: self.signature.clone(),
            sections,
        }
    }

    pub fn for_digest(&self, alerts: &[&Alert]) -> Notification {
        let mut matches_by_rule: BTreeMap<&str, Vec<u64>> = BTreeMap::new();

        for alert in alerts {
            for hit in &alert.hits {
                let matches = matches_by_rule.entry(&hit.title).or_default();
                matches.push(alert.game.id);
            }
        }

        let mut sections = Vec::new();
        for (title, matches) in matches_by_rule.iter().take(MAX_SECTIONS) {
            sections.push(Section {
                title: format!("{title}: {}", matches.len()),
                lines: self.links(matches),
            });
        }

        Notification {
            title: self
                .digest_title
                .replace("{count}", &alerts.len().to_string()),
            url: None,
            signature: self.signature.clone(),
            sections,
        }
    }

    fn match_title(&self, game: &MatchInfo) -> String {
        let lobby = match (game.mode, game.lobby) {
            (GameMode::DarkCarnival, _) => &self.dark_carnival,
            (_, Lobby::Ranked) => &self.ranked,
            _ => &self.unranked,
        };
        let duration = format!("{}:{:02}", game.duration / 60, game.duration % 60);
        let score = format!("{}:{}", game.radiant_score, game.dire_score);

        self.match_title
            .replace("{lobby}", lobby)
            .replace("{id}", &game.id.to_string())
            .replace("{duration}", &duration)
            .replace("{score}", &score)
    }

    fn match_url(&self, id: u64) -> String {
        self.match_url.replace("{id}", &id.to_string())
    }

    fn links(&self, matches: &[u64]) -> Vec<String> {
        matches
            .iter()
            .take(MAX_LINKS)
            .map(|id| self.match_url(*id))
            .collect()
    }
}

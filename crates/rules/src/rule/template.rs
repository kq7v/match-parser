use anyhow::{Context, Result};
use domain::{Match, Player};

use super::metric::Metric;

enum Part {
    Text(String),
    Hero,
    Items,
    Metric(Metric),
}

pub struct Template {
    parts: Vec<Part>,
}

impl Template {
    pub fn parse(text: &str) -> Result<Self> {
        let mut parts = Vec::new();
        let mut rest = text.trim();

        while let Some((before, after)) = rest.split_once('{') {
            let (name, tail) = after.split_once('}').context("missing `}` in message")?;

            parts.push(Part::Text(before.to_string()));
            parts.push(Part::from_name(name)?);
            rest = tail;
        }
        parts.push(Part::Text(rest.to_string()));

        Ok(Self { parts })
    }

    pub fn render(&self, game: &Match, player: &Player) -> String {
        self.parts
            .iter()
            .map(|part| part.render(game, player))
            .collect()
    }
}

impl Part {
    fn from_name(name: &str) -> Result<Self> {
        match name {
            "hero" => Ok(Self::Hero),
            "items" => Ok(Self::Items),
            _ => Metric::from_name(name)
                .map(Self::Metric)
                .with_context(|| format!("unknown placeholder `{{{name}}}` in message")),
        }
    }

    fn render(&self, game: &Match, player: &Player) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Hero => domain::hero_name(player.hero_id),
            Self::Items => item_names(player).join(", "),
            Self::Metric(metric) => short_number(metric.value(game, player)),
        }
    }
}

fn short_number(value: u32) -> String {
    if value < 10_000 {
        return value.to_string();
    }

    format!("{}k", value / 1000)
}

fn item_names(player: &Player) -> Vec<String> {
    player
        .items
        .iter()
        .map(|id| domain::item_name(*id))
        .collect()
}

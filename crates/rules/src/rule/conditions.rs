use std::collections::{BTreeMap, HashSet};

use anyhow::{Context, Result, bail};
use domain::{Match, Player};
use serde::Deserialize;

use super::metric::Metric;

#[derive(Deserialize)]
pub struct ConditionsConfig {
    #[serde(default)]
    any_item: Vec<String>,
    #[serde(default = "one_copy")]
    copies: usize,
    #[serde(default)]
    except_items: Vec<String>,
    #[serde(default)]
    neutral_slot: Vec<String>,
    #[serde(default)]
    only_heroes: Vec<String>,
    #[serde(default)]
    except_heroes: Vec<String>,
    #[serde(flatten)]
    limits: BTreeMap<String, u32>,
}

impl ConditionsConfig {
    fn is_empty(&self) -> bool {
        let count = self.limits.len() + self.any_item.len() + self.neutral_slot.len();
        count == 0
    }
}

enum Limit {
    Min(Metric, u32),
    Max(Metric, u32),
}

pub struct Conditions {
    limits: Vec<Limit>,
    any_item: HashSet<u32>,
    copies: usize,
    except_items: HashSet<u32>,
    neutral_slot: HashSet<u32>,
    only_heroes: HashSet<u32>,
    except_heroes: HashSet<u32>,
}

impl Conditions {
    pub fn new(config: ConditionsConfig) -> Result<Self> {
        if config.is_empty() {
            bail!("conditions are empty");
        }

        let mut limits = Vec::new();
        for (name, value) in &config.limits {
            limits.push(Limit::new(name, *value)?);
        }

        Ok(Self {
            limits,
            any_item: find_items(&config.any_item)?,
            copies: config.copies,
            except_items: find_items(&config.except_items)?,
            neutral_slot: find_items(&config.neutral_slot)?,
            only_heroes: find_heroes(&config.only_heroes)?,
            except_heroes: find_heroes(&config.except_heroes)?,
        })
    }

    pub fn matches(&self, game: &Match, player: &Player) -> bool {
        if !self.only_heroes.is_empty() && !self.only_heroes.contains(&player.hero_id) {
            return false;
        }

        if self.except_heroes.contains(&player.hero_id) {
            return false;
        }

        if player.items.iter().any(|id| self.except_items.contains(id)) {
            return false;
        }

        if !self.has_required_item(player) {
            return false;
        }

        if !self.has_required_neutral(player) {
            return false;
        }

        self.limits.iter().all(|limit| limit.matches(game, player))
    }

    fn has_required_item(&self, player: &Player) -> bool {
        if self.any_item.is_empty() {
            return true;
        }

        self.any_item
            .iter()
            .any(|id| count_copies(player, *id) >= self.copies)
    }

    fn has_required_neutral(&self, player: &Player) -> bool {
        self.neutral_slot.is_empty() || self.neutral_slot.contains(&player.neutral_item)
    }
}

fn one_copy() -> usize {
    1
}

fn count_copies(player: &Player, wanted: u32) -> usize {
    player.items.iter().filter(|id| **id == wanted).count()
}

fn find_heroes(names: &[String]) -> Result<HashSet<u32>> {
    let mut heroes = HashSet::new();

    for name in names {
        let id = domain::hero_id(name).with_context(|| format!("unknown hero `{name}`"))?;
        heroes.insert(id);
    }

    Ok(heroes)
}

fn find_items(names: &[String]) -> Result<HashSet<u32>> {
    let mut items = HashSet::new();

    for name in names {
        let ids = domain::item_ids(name);
        if ids.is_empty() {
            bail!("unknown item `{name}`");
        }
        items.extend(ids);
    }

    Ok(items)
}

impl Limit {
    fn new(name: &str, value: u32) -> Result<Self> {
        let (kind, metric_name) = name
            .split_once('_')
            .with_context(|| format!("unknown condition `{name}`"))?;
        let metric = Metric::from_name(metric_name)
            .with_context(|| format!("unknown condition `{name}`"))?;

        match kind {
            "min" => Ok(Self::Min(metric, value)),
            "max" => Ok(Self::Max(metric, value)),
            _ => bail!("condition `{name}` must start with min_ or max_"),
        }
    }

    fn matches(&self, game: &Match, player: &Player) -> bool {
        match self {
            Self::Min(metric, value) => metric.value(game, player) >= *value,
            Self::Max(metric, value) => metric.value(game, player) <= *value,
        }
    }
}

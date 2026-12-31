use std::collections::HashMap;

use domain::{GameMode, Lobby, Match, MatchInfo, Player};
use serde::Deserialize;
use serde_json::Value;

const UNRANKED_LOBBY: i32 = 0;
const RANKED_LOBBY: i32 = 7;
const EVENT_LOBBY: i32 = 12;
const ALL_PICK_MODE: i32 = 22;
const EVENT_MODE: i32 = 19;
const ATTRIBUTE_BONUS: u32 = 730;

#[derive(Deserialize)]
pub struct Response {
    pub result: ResponseResult,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct ResponseResult {
    pub status: Option<u32>,
    #[serde(rename = "statusDetail")]
    pub status_detail: String,
    pub matches: Vec<Value>,
}

#[derive(Deserialize)]
pub struct RawMatch {
    match_id: u64,
    start_time: u64,
    duration: u32,
    lobby_type: i32,
    game_mode: i32,
    #[serde(default)]
    radiant_score: u32,
    #[serde(default)]
    dire_score: u32,
    #[serde(default)]
    players: Vec<RawPlayer>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawPlayer {
    hero_id: u32,
    level: u32,
    kills: u32,
    last_hits: u32,
    gold_per_min: u32,
    xp_per_min: u32,
    net_worth: u32,
    hero_damage: u32,
    gold_spent: u32,
    ability_upgrades: Vec<RawAbilityUpgrade>,
    item_0: u32,
    item_1: u32,
    item_2: u32,
    item_3: u32,
    item_4: u32,
    item_5: u32,
    backpack_0: u32,
    backpack_1: u32,
    backpack_2: u32,
    item_neutral: u32,
    item_neutral2: u32,
}

#[derive(Deserialize)]
struct RawAbilityUpgrade {
    ability: u32,
}

impl From<RawMatch> for Match {
    fn from(raw: RawMatch) -> Self {
        Self {
            info: MatchInfo {
                id: raw.match_id,
                start_time: raw.start_time,
                duration: raw.duration,
                lobby: lobby(raw.lobby_type),
                mode: game_mode(raw.game_mode, raw.lobby_type),
                radiant_score: raw.radiant_score,
                dire_score: raw.dire_score,
            },
            players: raw.players.into_iter().map(Player::from).collect(),
        }
    }
}

impl From<RawPlayer> for Player {
    fn from(raw: RawPlayer) -> Self {
        let mut items = vec![
            raw.item_0,
            raw.item_1,
            raw.item_2,
            raw.item_3,
            raw.item_4,
            raw.item_5,
            raw.backpack_0,
            raw.backpack_1,
            raw.backpack_2,
            raw.item_neutral,
            raw.item_neutral2,
        ];
        items.retain(|id| *id != 0);

        Self {
            hero_id: raw.hero_id,
            level: raw.level,
            kills: raw.kills,
            last_hits: raw.last_hits,
            gpm: raw.gold_per_min,
            xpm: raw.xp_per_min,
            net_worth: raw.net_worth,
            hero_damage: raw.hero_damage,
            gold_spent: raw.gold_spent,
            ability_points: raw.ability_upgrades.len() as u32,
            same_ability_points: same_ability_points(&raw.ability_upgrades),
            items,
            neutral_item: raw.item_neutral,
        }
    }
}

fn same_ability_points(upgrades: &[RawAbilityUpgrade]) -> u32 {
    let mut points: HashMap<u32, u32> = HashMap::new();

    for upgrade in upgrades {
        if upgrade.ability != ATTRIBUTE_BONUS {
            *points.entry(upgrade.ability).or_default() += 1;
        }
    }

    points.into_values().max().unwrap_or(0)
}

fn lobby(lobby_type: i32) -> Lobby {
    match lobby_type {
        RANKED_LOBBY => Lobby::Ranked,
        UNRANKED_LOBBY => Lobby::Unranked,
        _ => Lobby::Other,
    }
}

fn game_mode(mode: i32, lobby_type: i32) -> GameMode {
    match (mode, lobby_type) {
        (ALL_PICK_MODE, _) => GameMode::AllPick,
        (EVENT_MODE, EVENT_LOBBY) => GameMode::DarkCarnival,
        _ => GameMode::Other,
    }
}

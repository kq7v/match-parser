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
const FIRST_DIRE_SLOT: u32 = 128;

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
    player_slot: u32,
    leaver_status: u32,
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
        let radiant_leavers = count_leavers(&raw.players, true);
        let dire_leavers = count_leavers(&raw.players, false);

        let mut players = Vec::new();
        for raw_player in raw.players {
            let team_leavers = if raw_player.is_radiant() {
                radiant_leavers
            } else {
                dire_leavers
            };
            players.push(raw_player.into_player(team_leavers));
        }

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
            players,
        }
    }
}

impl RawPlayer {
    fn is_radiant(&self) -> bool {
        self.player_slot < FIRST_DIRE_SLOT
    }

    fn has_left(&self) -> bool {
        self.leaver_status != 0
    }

    fn into_player(self, team_leavers: u32) -> Player {
        let mut items = vec![
            self.item_0,
            self.item_1,
            self.item_2,
            self.item_3,
            self.item_4,
            self.item_5,
            self.backpack_0,
            self.backpack_1,
            self.backpack_2,
            self.item_neutral,
            self.item_neutral2,
        ];
        items.retain(|id| *id != 0);

        Player {
            hero_id: self.hero_id,
            level: self.level,
            kills: self.kills,
            last_hits: self.last_hits,
            gpm: self.gold_per_min,
            xpm: self.xp_per_min,
            net_worth: self.net_worth,
            hero_damage: self.hero_damage,
            gold_spent: self.gold_spent,
            ability_points: self.ability_upgrades.len() as u32,
            same_ability_points: same_ability_points(&self.ability_upgrades),
            items,
            neutral_item: self.item_neutral,
            team_leavers,
        }
    }
}

fn count_leavers(players: &[RawPlayer], radiant: bool) -> u32 {
    let mut count = 0;

    for player in players {
        if player.is_radiant() == radiant && player.has_left() {
            count += 1;
        }
    }

    count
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

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Match {
    pub info: MatchInfo,
    pub players: Vec<Player>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchInfo {
    pub id: u64,
    pub start_time: u64,
    pub duration: u32,
    pub lobby: Lobby,
    pub mode: GameMode,
    pub radiant_score: u32,
    pub dire_score: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lobby {
    Ranked,
    Unranked,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    AllPick,
    DarkCarnival,
    Other,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub hero_id: u32,
    pub level: u32,
    pub kills: u32,
    pub last_hits: u32,
    pub gpm: u32,
    pub xpm: u32,
    pub net_worth: u32,
    pub hero_damage: u32,
    pub gold_spent: u32,
    pub ability_points: u32,
    pub same_ability_points: u32,
    pub items: Vec<u32>,
    pub neutral_item: u32,
    pub team_leavers: u32,
}

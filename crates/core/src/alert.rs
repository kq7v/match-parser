use serde::{Deserialize, Serialize};

use crate::MatchInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hit {
    pub rule: String,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub game: MatchInfo,
    pub hits: Vec<Hit>,
}

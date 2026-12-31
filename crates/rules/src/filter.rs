use domain::{GameMode, Lobby, MatchInfo};

const MIN_DURATION_SECS: u32 = 300;

pub fn is_supported(game: &MatchInfo) -> bool {
    if game.duration < MIN_DURATION_SECS {
        return false;
    }

    match game.mode {
        GameMode::AllPick => game.lobby != Lobby::Other,
        GameMode::DarkCarnival => true,
        GameMode::Other => false,
    }
}

use domain::{Match, Player};

#[derive(Clone, Copy)]
pub enum Metric {
    Minutes,
    Level,
    Kills,
    Gpm,
    NetWorth,
    GoldSpent,
    TotalGold,
    UnexplainedGold,
    MatchUnexplainedGold,
    OverspentGold,
    Xpm,
    TotalXp,
    XpPerKill,
    LastHits,
    HeroDamage,
    HeroDamagePerMinute,
    ExtraAbilities,
    SameAbilityPoints,
    SameHeroes,
    Leavers,
}

impl Metric {
    pub fn from_name(name: &str) -> Option<Self> {
        let metric = match name {
            "minutes" => Self::Minutes,
            "level" => Self::Level,
            "kills" => Self::Kills,
            "gpm" => Self::Gpm,
            "net_worth" => Self::NetWorth,
            "gold_spent" => Self::GoldSpent,
            "total_gold" => Self::TotalGold,
            "unexplained_gold" => Self::UnexplainedGold,
            "match_unexplained_gold" => Self::MatchUnexplainedGold,
            "overspent_gold" => Self::OverspentGold,
            "xpm" => Self::Xpm,
            "total_xp" => Self::TotalXp,
            "xp_per_kill" => Self::XpPerKill,
            "last_hits" => Self::LastHits,
            "hero_damage" => Self::HeroDamage,
            "hero_damage_per_minute" => Self::HeroDamagePerMinute,
            "extra_abilities" => Self::ExtraAbilities,
            "same_ability_points" => Self::SameAbilityPoints,
            "same_heroes" => Self::SameHeroes,
            "leavers" => Self::Leavers,
            _ => return None,
        };

        Some(metric)
    }

    pub fn value(self, game: &Match, player: &Player) -> u32 {
        let duration = game.info.duration;

        match self {
            Self::Minutes => duration / 60,
            Self::Level => player.level,
            Self::Kills => player.kills,
            Self::Gpm => player.gpm,
            Self::NetWorth => player.net_worth,
            Self::GoldSpent => player.gold_spent,
            Self::TotalGold => total(player.gpm, duration),
            Self::UnexplainedGold => player.net_worth.saturating_sub(total(player.gpm, duration)),
            Self::MatchUnexplainedGold => match_unexplained_gold(game),
            Self::OverspentGold => player
                .gold_spent
                .saturating_sub(total(player.gpm, duration)),
            Self::Xpm => player.xpm,
            Self::TotalXp => total(player.xpm, duration),
            Self::XpPerKill => total(player.xpm, duration) / player.kills.max(1),
            Self::LastHits => player.last_hits,
            Self::HeroDamage => player.hero_damage,
            Self::HeroDamagePerMinute => per_minute(player.hero_damage, duration),
            Self::ExtraAbilities => player.ability_points.saturating_sub(player.level),
            Self::SameAbilityPoints => player.same_ability_points,
            Self::SameHeroes => count_same_heroes(game, player),
            Self::Leavers => player.team_leavers,
        }
    }
}

fn total(per_minute: u32, duration: u32) -> u32 {
    let total = u64::from(per_minute) * u64::from(duration) / 60;
    u32::try_from(total).unwrap_or(u32::MAX)
}

fn per_minute(total: u32, duration: u32) -> u32 {
    let per_minute = u64::from(total) * 60 / u64::from(duration.max(1));
    u32::try_from(per_minute).unwrap_or(u32::MAX)
}

fn match_unexplained_gold(game: &Match) -> u32 {
    let mut net_worth: u32 = 0;
    let mut earned: u32 = 0;

    for player in &game.players {
        net_worth = net_worth.saturating_add(player.net_worth);
        earned = earned.saturating_add(total(player.gpm, game.info.duration));
    }

    net_worth.saturating_sub(earned)
}

fn count_same_heroes(game: &Match, player: &Player) -> u32 {
    let mut count = 0;

    for other in &game.players {
        if other.hero_id == player.hero_id {
            count += 1;
        }
    }

    count
}

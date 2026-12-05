#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Genshin,
    StarRail,
    Zenless,
    Wuwa,
    WuwaRaw,
    Endfield,
    AzurPromilia,
}

impl GameKind {
    pub fn from_alias(input: &str) -> Self {
        match input.to_ascii_lowercase().as_str() {
            "gen" | "genshin" | "genshinimpact" => Self::Genshin,
            "hsr" | "honkaisr" | "honkaistarrail" | "starrail" => Self::StarRail,
            "zzz" | "zen" | "zenless" | "zenzero" | "zenlesszonezero" | "zenzonezero" => {
                Self::Zenless
            }
            "wuwa" | "wutheringwaves" => Self::Wuwa,
            "wuwa_raw" | "wutheringwaves_raw" => Self::WuwaRaw,
            "end" | "endfield" => Self::Endfield,
            "azur_promilia" | "ap" | "azur" | "아주르프로밀리아" | "아주르" => {
                Self::AzurPromilia
            }
            _ => Self::StarRail,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Genshin => "원신",
            Self::StarRail => "붕괴: 스타레일",
            Self::Zenless => "젠레스 존 제로",
            Self::Wuwa => "명조",
            Self::WuwaRaw => "명조(돌파권 미교환)",
            Self::Endfield => "엔드필드",
            Self::AzurPromilia => "아주르 프로밀리아",
        }
    }

    pub fn key_name(self) -> &'static str {
        match self {
            Self::Genshin => "gen",
            Self::StarRail => "hsr",
            Self::Zenless => "zzz",
            Self::Wuwa | Self::WuwaRaw => "wuwa",
            Self::Endfield => "end",
            Self::AzurPromilia => "azur_promilia",
        }
    }

    pub fn max_rank(self) -> u32 {
        match self {
            Self::Endfield => 5,
            _ => 6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogMode {
    V1,
    V2,
    None,
}

#[derive(Debug, Clone)]
pub enum Logs {
    V1 {
        log: Vec<String>,
        target: Vec<String>,
    },
    V2 {
        target: Vec<String>,
        other: Vec<String>,
        total: Vec<String>,
    },
    None,
}

impl Logs {
    pub fn new(mode: LogMode) -> Self {
        match mode {
            LogMode::V1 => Self::V1 {
                log: Vec::new(),
                target: Vec::new(),
            },
            LogMode::V2 => Self::V2 {
                target: Vec::new(),
                other: Vec::new(),
                total: Vec::new(),
            },
            LogMode::None => Self::None,
        }
    }

    pub fn push_v1_target(&mut self, log_line: String, target_marker: String) {
        if let Self::V1 { log, target } = self {
            log.push(log_line);
            target.push(target_marker);
        }
    }

    pub fn push_v1_other(&mut self, log_line: String) {
        if let Self::V1 { log, .. } = self {
            log.push(log_line);
        }
    }

    pub fn push_v2_target(&mut self, marker: String) {
        if let Self::V2 { target, total, .. } = self {
            target.push(marker.clone());
            total.push(marker);
        }
    }

    pub fn push_v2_other(&mut self, marker: String) {
        if let Self::V2 { other, total, .. } = self {
            other.push(marker.clone());
            total.push(marker);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PullCounts {
    FiveStar {
        pickup_5: u32,
        other_5: u32,
        star_4: u32,
        weapon_3: u32,
    },
    SixStar {
        pickup_6: u32,
        other_6: u32,
        star_5: u32,
        star_4: u32,
    },
}

#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub game: &'static str,
    pub target_rank: u32,
    pub total_pulls: u32,
    pub raw_pulls: u32,
    pub raw_cost: u64,
    pub after_exchange_pulls: u32,
    pub after_exchange_cost: u64,
    pub trucks_raw: u32,
    pub trucks_after_exchange: u32,
    pub trucks_raw_cost: u64,
    pub trucks_after_exchange_cost: u64,
    pub pull_counts: PullCounts,
    pub crumbs_total: u64,
    pub crumbs_tickets_changed: u64,
    pub crumbs_remaining: u64,
    pub logs: Logs,
}

pub fn finalize_with_pricing(
    game: GameKind,
    target_rank: u32,
    raw_pulls: u32,
    pull_counts: PullCounts,
    crumbs_total: u64,
    change_rate: u64,
    cost_per_truck: u64,
    pulls_per_truck: f64,
    logs: Logs,
) -> SimulationResult {
    let cost_per_pull = cost_per_truck as f64 / pulls_per_truck;

    let payback_tickets = crumbs_total / change_rate;
    let raw_cost = (raw_pulls as f64 * cost_per_pull).ceil() as u64;
    let after_exchange_pulls = (raw_pulls as i64 - payback_tickets as i64).max(1) as u32;
    let after_exchange_cost = (after_exchange_pulls as f64 * cost_per_pull).ceil() as u64;

    let trucks_raw = (raw_pulls as f64 / pulls_per_truck).ceil() as u32;
    let trucks_after_exchange = (after_exchange_pulls as f64 / pulls_per_truck).ceil() as u32;
    let trucks_raw_cost = trucks_raw as u64 * cost_per_truck;
    let trucks_after_exchange_cost = trucks_after_exchange as u64 * cost_per_truck;

    SimulationResult {
        game: game.display_name(),
        target_rank,
        total_pulls: raw_pulls,
        raw_pulls,
        raw_cost,
        after_exchange_pulls,
        after_exchange_cost,
        trucks_raw,
        trucks_after_exchange,
        trucks_raw_cost,
        trucks_after_exchange_cost,
        pull_counts,
        crumbs_total,
        crumbs_tickets_changed: payback_tickets,
        crumbs_remaining: crumbs_total % change_rate,
        logs,
    }
}

pub fn finalize_standard(
    game: GameKind,
    target_rank: u32,
    raw_pulls: u32,
    pull_counts: PullCounts,
    crumbs_total: u64,
    change_rate: u64,
    logs: Logs,
) -> SimulationResult {
    finalize_with_pricing(
        game,
        target_rank,
        raw_pulls,
        pull_counts,
        crumbs_total,
        change_rate,
        119_000,
        50.5,
        logs,
    )
}

pub fn finalize_endfield(
    game: GameKind,
    target_rank: u32,
    raw_pulls: u32,
    pull_counts: PullCounts,
    crumbs_total: u64,
    logs: Logs,
) -> SimulationResult {
    const COST_PER_TRUCK: u64 = 153_000;
    const PULLS_PER_TRUCK: f64 = 60.0;
    const COST_PER_PULL: f64 = COST_PER_TRUCK as f64 / PULLS_PER_TRUCK;
    const CRUMBS_PER_WEAPON_PULL: u64 = 198;

    let weapon_tickets = crumbs_total / CRUMBS_PER_WEAPON_PULL;
    let raw_cost = (raw_pulls as f64 * COST_PER_PULL).ceil() as u64;
    let trucks_raw = (raw_pulls as f64 / PULLS_PER_TRUCK).ceil() as u32;
    let trucks_raw_cost = trucks_raw as u64 * COST_PER_TRUCK;

    SimulationResult {
        game: game.display_name(),
        target_rank,
        total_pulls: raw_pulls,
        raw_pulls,
        raw_cost,
        after_exchange_pulls: raw_pulls,
        after_exchange_cost: raw_cost,
        trucks_raw,
        trucks_after_exchange: trucks_raw,
        trucks_raw_cost,
        trucks_after_exchange_cost: trucks_raw_cost,
        pull_counts,
        crumbs_total,
        crumbs_tickets_changed: weapon_tickets,
        crumbs_remaining: crumbs_total % CRUMBS_PER_WEAPON_PULL,
        logs,
    }
}

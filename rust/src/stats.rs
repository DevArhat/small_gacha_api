use rand::rngs::SmallRng;
use rayon::prelude::*;

use crate::games::simulate_game;
use crate::models::{GameKind, LogMode};

#[derive(Debug, Clone, Copy)]
pub struct StatPoint {
    pub pulls: u32,
    pub cost: u64,
    pub trucks: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct AverageStatPoint {
    pub pulls: f64,
    pub cost: f64,
    pub trucks: f64,
}

#[derive(Debug, Clone)]
pub struct MonteCarloStats {
    pub max: StatPoint,
    pub top_10: StatPoint,
    pub top_30: StatPoint,
    pub median: StatPoint,
    pub average: AverageStatPoint,
    pub bottom_30: StatPoint,
    pub bottom_10: StatPoint,
    pub min: StatPoint,
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

pub fn run_monte_carlo(
    game: GameKind,
    target_rank: i32,
    iterations: usize,
    use_exchange: bool,
) -> MonteCarloStats {
    assert!(iterations > 0, "iterations must be at least 1");

    let effective_game = if !use_exchange && game == GameKind::Wuwa {
        GameKind::WuwaRaw
    } else {
        game
    };

    let samples: Vec<(u32, u64, u32)> = (0..iterations)
        .into_par_iter()
        .map_init(
            || rand::make_rng::<SmallRng>(),
            |rng, _| {
                let res = simulate_game(effective_game, target_rank, LogMode::None, rng);
                if use_exchange {
                    (res.raw_pulls, res.after_exchange_cost, res.trucks_after_exchange)
                } else {
                    (res.raw_pulls, res.raw_cost, res.trucks_raw)
                }
            },
        )
        .collect();

    let n = samples.len();
    let mut pulls = Vec::with_capacity(n);
    let mut costs = Vec::with_capacity(n);
    let mut trucks = Vec::with_capacity(n);

    let mut sum_pulls = 0u64;
    let mut sum_costs = 0u128;
    let mut sum_trucks = 0u64;

    for &(p, c, t) in &samples {
        pulls.push(p);
        costs.push(c);
        trucks.push(t);
        sum_pulls += p as u64;
        sum_costs += c as u128;
        sum_trucks += t as u64;
    }

    pulls.par_sort_unstable();
    costs.par_sort_unstable();
    trucks.par_sort_unstable();

    let idx_min = 0;
    let idx_b10 = (n - 1) * 10 / 100;
    let idx_b30 = (n - 1) * 30 / 100;
    let idx_med = n / 2;
    let idx_t30 = (n - 1) * 70 / 100;
    let idx_t10 = (n - 1) * 90 / 100;
    let idx_max = n - 1;

    let at = |idx: usize| StatPoint {
        pulls: pulls[idx],
        cost: costs[idx],
        trucks: trucks[idx],
    };

    let n_f = n as f64;
    MonteCarloStats {
        max: at(idx_max),
        top_10: at(idx_t10),
        top_30: at(idx_t30),
        median: at(idx_med),
        average: AverageStatPoint {
            pulls: round2(sum_pulls as f64 / n_f),
            cost: round2(sum_costs as f64 / n_f),
            trucks: round2(sum_trucks as f64 / n_f),
        },
        bottom_30: at(idx_b30),
        bottom_10: at(idx_b10),
        min: at(idx_min),
    }
}

pub fn generate_all_statistics(
    iterations: usize,
    use_exchange: bool,
) -> Vec<(&'static str, Vec<(u32, MonteCarloStats)>)> {
    let games = [
        GameKind::Genshin,
        GameKind::Wuwa,
        GameKind::StarRail,
        GameKind::Zenless,
        GameKind::Endfield,
    ];

    games
        .into_iter()
        .map(|game| {
            let ranks = (0..=game.max_rank())
                .map(|rank| (rank, run_monte_carlo(game, rank as i32, iterations, use_exchange)))
                .collect();
            (game.key_name(), ranks)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PullCounts;
    use rand::SeedableRng;

    #[test]
    fn alias_resolution_and_defaults() {
        assert_eq!(GameKind::from_alias("GEN"), GameKind::Genshin);
        assert_eq!(GameKind::from_alias("hsr"), GameKind::StarRail);
        assert_eq!(GameKind::from_alias("zenzonezero"), GameKind::Zenless);
        assert_eq!(GameKind::from_alias("wuwa"), GameKind::Wuwa);
        assert_eq!(GameKind::from_alias("wuwa_raw"), GameKind::WuwaRaw);
        assert_eq!(GameKind::from_alias("endfield"), GameKind::Endfield);
        assert_eq!(GameKind::from_alias("unknown"), GameKind::StarRail);
    }

    #[test]
    fn rank_clamping_and_invariants() {
        let mut rng = SmallRng::seed_from_u64(42);
        let res = simulate_game(GameKind::Genshin, -5, LogMode::V1, &mut rng);
        assert_eq!(res.target_rank, 0);
        assert!(res.after_exchange_pulls >= 1);
        assert_eq!(res.total_pulls, res.raw_pulls);
        match res.pull_counts {
            PullCounts::FiveStar { pickup_5, .. } => assert_eq!(pickup_5, 1),
            _ => panic!("expected FiveStar"),
        }

        let res_end = simulate_game(GameKind::Endfield, 99, LogMode::V2, &mut rng);
        assert_eq!(res_end.target_rank, 5);
        match res_end.pull_counts {
            PullCounts::SixStar { pickup_6, .. } => assert_eq!(pickup_6, 6),
            _ => panic!("expected SixStar"),
        }

        let res_end_0 = simulate_game(GameKind::Endfield, 0, LogMode::None, &mut rng);
        assert!(res_end_0.raw_pulls <= 120);
    }

    #[test]
    fn wuwa_coral_exchange_reduces_avg_pulls_at_rank6() {
        let with_coral = run_monte_carlo(GameKind::Wuwa, 6, 5_000, true);
        let without_coral = run_monte_carlo(GameKind::Wuwa, 6, 5_000, false);
        assert!(with_coral.average.pulls < without_coral.average.pulls);
    }
}

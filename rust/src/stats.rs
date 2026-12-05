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
        GameKind::AzurPromilia,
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
    use crate::models::{Logs, PullCounts};
    use rand::SeedableRng;

    #[test]
    fn alias_resolution_and_defaults() {
        assert_eq!(GameKind::from_alias("GEN"), GameKind::Genshin);
        assert_eq!(GameKind::from_alias("hsr"), GameKind::StarRail);
        assert_eq!(GameKind::from_alias("zenzonezero"), GameKind::Zenless);
        assert_eq!(GameKind::from_alias("wuwa"), GameKind::Wuwa);
        assert_eq!(GameKind::from_alias("wuwa_raw"), GameKind::WuwaRaw);
        assert_eq!(GameKind::from_alias("endfield"), GameKind::Endfield);
        assert_eq!(GameKind::from_alias("azur_promilia"), GameKind::AzurPromilia);
        assert_eq!(GameKind::from_alias("AP"), GameKind::AzurPromilia);
        assert_eq!(GameKind::from_alias("azur"), GameKind::AzurPromilia);
        assert_eq!(GameKind::from_alias("아주르프로밀리아"), GameKind::AzurPromilia);
        assert_eq!(GameKind::from_alias("아주르"), GameKind::AzurPromilia);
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

    #[test]
    fn azur_promilia_5star_rate_boundaries() {
        use crate::games::azur_5star_rate;
        let expected = [
            (1, 0.008),
            (70, 0.008),
            (71, 0.028),
            (80, 0.208),
            (81, 0.288),
            (89, 0.928),
            (90, 1.0),
        ];
        for (pull, rate) in expected {
            assert_eq!(azur_5star_rate(pull), rate, "pull={pull}");
        }
    }

    #[test]
    fn azur_promilia_invariants_and_convergence() {
        let mut rng = SmallRng::seed_from_u64(2026);
        for rank in 0..=6 {
            let res_v1 = simulate_game(GameKind::AzurPromilia, rank, LogMode::V1, &mut rng);
            assert_eq!(res_v1.target_rank, rank as u32);
            assert!(res_v1.raw_pulls <= (rank as u32 + 1) * 90);
            assert_eq!(
                res_v1.raw_cost,
                (res_v1.raw_pulls as f64 * (93_000.0 / 35.0)).ceil() as u64
            );
            assert_eq!(
                res_v1.trucks_raw,
                (res_v1.raw_pulls as f64 / 35.0).ceil() as u32
            );
            assert_eq!(res_v1.trucks_raw_cost, res_v1.trucks_raw as u64 * 93_000);
            assert_eq!(
                res_v1.trucks_after_exchange_cost,
                res_v1.trucks_after_exchange as u64 * 93_000
            );
            match res_v1.pull_counts {
                PullCounts::FiveStar {
                    pickup_5, other_5, ..
                } => {
                    assert_eq!(pickup_5, rank as u32 + 1);
                    assert_eq!(other_5, 0);
                }
                _ => panic!("expected FiveStar"),
            }
            match &res_v1.logs {
                Logs::V1 { log, target } => {
                    assert_eq!(log.len(), rank as usize + 1);
                    assert_eq!(target.len(), rank as usize + 1);
                }
                _ => panic!("expected V1 logs"),
            }

            let res_v2 = simulate_game(GameKind::AzurPromilia, rank, LogMode::V2, &mut rng);
            match &res_v2.logs {
                Logs::V2 {
                    target,
                    other,
                    total,
                } => {
                    assert!(other.is_empty());
                    assert_eq!(target, total);
                    assert_eq!(target.len(), rank as usize + 1);
                }
                _ => panic!("expected V2 logs"),
            }
        }

        let mc = run_monte_carlo(GameKind::AzurPromilia, 0, 500_000, false);
        assert!(
            (mc.average.pulls - 58.27).abs() <= 0.2,
            "avg pulls {} out of range",
            mc.average.pulls
        );
        let eff_rate_pct = 100.0 / mc.average.pulls;
        assert!(
            (eff_rate_pct - 1.716).abs() <= 0.03,
            "effective rate {}% out of range",
            eff_rate_pct
        );
    }
}

use rand::RngExt;

use crate::models::{
    GameKind, LogMode, Logs, PullCounts, SimulationResult, finalize_endfield, finalize_standard,
    finalize_with_pricing,
};

pub fn simulate_game<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    match game {
        GameKind::Genshin => simulate_genshin(game, target_rank, log_mode, rng),
        GameKind::StarRail => simulate_standard_hoyo(game, target_rank, 0.051, "5★", log_mode, rng),
        GameKind::Zenless => simulate_standard_hoyo(game, target_rank, 0.094, "S급", log_mode, rng),
        GameKind::Wuwa => simulate_wuwa(game, target_rank, true, log_mode, rng),
        GameKind::WuwaRaw => simulate_wuwa(game, target_rank, false, log_mode, rng),
        GameKind::Endfield => simulate_endfield(game, target_rank, log_mode, rng),
        GameKind::AzurPromilia => simulate_azur_promilia(game, target_rank, log_mode, rng),
    }
}

fn handle_radiance<R: RngExt>(radiance_stack: u8, rng: &mut R) -> (bool, u8) {
    match radiance_stack {
        0 => {
            if rng.random::<f64>() < 0.00018 {
                (true, 0)
            } else {
                (false, 1)
            }
        }
        1 => {
            if rng.random::<f64>() < 0.05 {
                (true, 0)
            } else {
                (false, 2)
            }
        }
        2 => {
            if rng.random::<f64>() < 0.1 {
                (true, 0)
            } else {
                (false, 3)
            }
        }
        3 => (true, 1),
        _ => (false, radiance_stack),
    }
}

fn format_v1_pickup(tier_label: &str, pulls: u32, pickup_count: u32, prefix: &str) -> String {
    if pickup_count == 1 {
        format!("[Pull {pulls}] {prefix}{tier_label} 픽업 획득 (명함)")
    } else {
        format!(
            "[Pull {pulls}] {prefix}{tier_label} 픽업 획득 ({pickup_count}번 획득: {}돌)",
            pickup_count - 1
        )
    }
}

fn simulate_genshin<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    let rank = target_rank.clamp(0, 6) as u32;
    let target_copies = rank + 1;

    let mut raw_pulls = 0u32;
    let mut pickup_5 = 0u32;
    let mut other_5 = 0u32;
    let mut star_4 = 0u32;
    let mut weapon_3 = 0u32;
    let mut crumbs_total = 0u64;

    let mut stack_5 = 0u32;
    let mut stack_4 = 0u32;
    let mut guaranteed = false;
    let mut capturing_radiance_stack = 1u8;
    let mut logs = Logs::new(log_mode);

    while pickup_5 < target_copies {
        raw_pulls += 1;
        stack_5 += 1;
        stack_4 += 1;

        let curr_random = rng.random::<f64>();
        let rate_5 = if stack_5 >= 74 {
            0.006 + (stack_5 - 73) as f64 * 0.06
        } else {
            0.006
        };

        if stack_5 == 90 || curr_random < rate_5 {
            stack_5 = 0;
            let is_pickup: bool;
            let mut is_radiance = false;

            if guaranteed {
                is_pickup = true;
                guaranteed = false;
            } else if rng.random_bool(0.5) {
                is_pickup = true;
                capturing_radiance_stack = capturing_radiance_stack.saturating_sub(1);
            } else {
                let (radiance_win, next_stack) = handle_radiance(capturing_radiance_stack, rng);
                capturing_radiance_stack = next_stack;
                is_pickup = radiance_win;
                is_radiance = radiance_win;
                if !radiance_win {
                    guaranteed = true;
                }
            }

            if is_pickup {
                pickup_5 += 1;
                if pickup_5 != 1 {
                    crumbs_total += 10;
                }
                match log_mode {
                    LogMode::V1 => {
                        let prefix = if is_radiance { "별빛 포착! " } else { "" };
                        let marker = if is_radiance {
                            format!("R{raw_pulls}")
                        } else {
                            raw_pulls.to_string()
                        };
                        logs.push_v1_target(
                            format_v1_pickup("5★", raw_pulls, pickup_5, prefix),
                            marker,
                        );
                    }
                    LogMode::V2 => {
                        let marker = if is_radiance {
                            format!("R{raw_pulls}")
                        } else {
                            raw_pulls.to_string()
                        };
                        logs.push_v2_target(marker);
                    }
                    LogMode::None => {}
                }
            } else {
                other_5 += 1;
                crumbs_total += 10;
                match log_mode {
                    LogMode::V1 => {
                        logs.push_v1_other(format!("[Pull {raw_pulls}] 5★ 상시 획득 (픽뚫)"))
                    }
                    LogMode::V2 => logs.push_v2_other(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            }
            continue;
        }

        if stack_4 >= 10 || curr_random < 0.051 {
            star_4 += 1;
            crumbs_total += 5;
            stack_4 = 0;
            if rng.random::<f64>() < 0.25 {
                crumbs_total -= 3;
            }
            continue;
        }

        weapon_3 += 1;
    }

    finalize_standard(
        game,
        rank,
        raw_pulls,
        PullCounts::FiveStar {
            pickup_5,
            other_5,
            star_4,
            weapon_3,
        },
        crumbs_total,
        5,
        logs,
    )
}

fn simulate_standard_hoyo<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    rate_4: f64,
    tier_label: &str,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    let rank = target_rank.clamp(0, 6) as u32;
    let target_copies = rank + 1;

    let mut raw_pulls = 0u32;
    let mut pickup_5 = 0u32;
    let mut other_5 = 0u32;
    let mut star_4 = 0u32;
    let mut weapon_3 = 0u32;
    let mut crumbs_total = 0u64;

    let mut stack_5 = 0u32;
    let mut stack_4 = 0u32;
    let mut guaranteed = false;
    let mut logs = Logs::new(log_mode);

    while pickup_5 < target_copies {
        raw_pulls += 1;
        stack_5 += 1;
        stack_4 += 1;

        let curr_random = rng.random::<f64>();
        let rate_5 = if stack_5 >= 74 {
            0.006 + (stack_5 - 73) as f64 * 0.06
        } else {
            0.006
        };

        if stack_5 == 90 || curr_random < rate_5 {
            stack_5 = 0;
            let is_pickup = if guaranteed {
                guaranteed = false;
                true
            } else if rng.random_bool(0.5) {
                true
            } else {
                guaranteed = true;
                false
            };

            if is_pickup {
                pickup_5 += 1;
                if pickup_5 != 1 {
                    crumbs_total += 40;
                }
                match log_mode {
                    LogMode::V1 => logs.push_v1_target(
                        format_v1_pickup(tier_label, raw_pulls, pickup_5, ""),
                        raw_pulls.to_string(),
                    ),
                    LogMode::V2 => logs.push_v2_target(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            } else {
                other_5 += 1;
                crumbs_total += 40;
                match log_mode {
                    LogMode::V1 => logs.push_v1_other(format!(
                        "[Pull {raw_pulls}] {tier_label} 상시 획득 (픽뚫)"
                    )),
                    LogMode::V2 => logs.push_v2_other(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            }
            continue;
        }

        if stack_4 >= 10 || curr_random < rate_4 {
            star_4 += 1;
            crumbs_total += 20;
            stack_4 = 0;
            if rng.random::<f64>() < 0.25 {
                crumbs_total -= 12;
            }
            continue;
        }

        weapon_3 += 1;
    }

    finalize_standard(
        game,
        rank,
        raw_pulls,
        PullCounts::FiveStar {
            pickup_5,
            other_5,
            star_4,
            weapon_3,
        },
        crumbs_total,
        20,
        logs,
    )
}

fn simulate_wuwa<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    use_coral_exchange: bool,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    let rank = target_rank.clamp(0, 6) as u32;
    let target_copies = rank + 1;

    let mut raw_pulls = 0u32;
    let mut pickup_5 = 0u32;
    let mut other_5 = 0u32;
    let mut star_4 = 0u32;
    let mut weapon_3 = 0u32;
    let mut crumbs_total = 0u64;

    let mut stack_5 = 0u32;
    let mut stack_4 = 0u32;
    let mut crumbs_exchanged = 0u32;
    let mut guaranteed = false;
    let mut guaranteed_4 = false;
    let mut logs = Logs::new(log_mode);

    while pickup_5 < target_copies {
        if use_coral_exchange && crumbs_total >= 360 && crumbs_exchanged < 2 {
            pickup_5 += 1;
            crumbs_total -= 360;
            crumbs_exchanged += 1;
            match log_mode {
                LogMode::V1 => logs.push_v1_target(
                    format!(
                        "[Pull {raw_pulls}] 산호{crumbs_exchanged} 교환 완료 ({pickup_5}번 획득: {}돌)",
                        pickup_5 - 1
                    ),
                    format!("산호{crumbs_exchanged}"),
                ),
                LogMode::V2 => logs.push_v2_target(format!("산호{crumbs_exchanged}")),
                LogMode::None => {}
            }
            if pickup_5 >= target_copies {
                break;
            }
        }

        raw_pulls += 1;
        stack_5 += 1;
        stack_4 += 1;

        let curr_random = rng.random::<f64>();
        let rate_5 = if (66..71).contains(&stack_5) {
            0.008 + (stack_5 - 65) as f64 * 0.04
        } else if (71..76).contains(&stack_5) {
            0.208 + (stack_5 - 70) as f64 * 0.08
        } else if (76..80).contains(&stack_5) {
            0.608 + (stack_5 - 75) as f64 * 0.1
        } else {
            0.008
        };

        if stack_5 == 80 || curr_random < rate_5 {
            stack_5 = 0;
            stack_4 = 0;
            crumbs_total += 15;

            let is_pickup = if guaranteed {
                guaranteed = false;
                true
            } else if rng.random_bool(0.5) {
                true
            } else {
                guaranteed = true;
                false
            };

            if is_pickup {
                pickup_5 += 1;
                match log_mode {
                    LogMode::V1 => logs.push_v1_target(
                        format_v1_pickup("5★", raw_pulls, pickup_5, ""),
                        raw_pulls.to_string(),
                    ),
                    LogMode::V2 => logs.push_v2_target(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            } else {
                other_5 += 1;
                crumbs_total += 30;
                match log_mode {
                    LogMode::V1 => {
                        logs.push_v1_other(format!("[Pull {raw_pulls}] 5★ 상시 획득 (픽뚫)"))
                    }
                    LogMode::V2 => logs.push_v2_other(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            }
            continue;
        }

        if stack_4 >= 10 || curr_random < 0.06 {
            star_4 += 1;
            crumbs_total += 8;
            stack_4 = 0;
            if guaranteed_4 || rng.random_bool(0.5) {
                guaranteed_4 = false;
            } else {
                guaranteed_4 = true;
                if rng.random_bool(0.5) {
                    crumbs_total -= 5;
                }
            }
            continue;
        }

        weapon_3 += 1;
    }

    finalize_standard(
        game,
        rank,
        raw_pulls,
        PullCounts::FiveStar {
            pickup_5,
            other_5,
            star_4,
            weapon_3,
        },
        crumbs_total,
        8,
        logs,
    )
}

fn simulate_endfield<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    let rank = target_rank.clamp(0, 5) as u32;
    let target_copies = rank + 1;

    let mut raw_pulls = 0u32;
    let mut pickup_6 = 0u32;
    let mut other_6 = 0u32;
    let mut star_5 = 0u32;
    let mut star_4 = 0u32;

    let mut stacks = 0u32;
    let mut stacks_5 = 0u32;
    let mut guarantee_120_counter = 0u32;
    let mut guarantee_240_counter = 0u32;
    let mut used_120_guarantee = false;
    let mut logs = Logs::new(log_mode);

    while pickup_6 < target_copies {
        if raw_pulls == 30 {
            let mut emergency_5star = false;
            for i in 0..10 {
                let emergency_rnd = rng.random::<f64>();
                if emergency_rnd < 0.008 {
                    emergency_5star = true;
                    let idx = i + 1;
                    if rng.random_bool(0.5) {
                        pickup_6 += 1;
                        match log_mode {
                            LogMode::V1 => {
                                let line = if pickup_6 == 1 {
                                    format!("[긴급 {idx}] 6★ 픽업 획득 (명함)")
                                } else {
                                    format!(
                                        "[긴급 {idx}] 6★ 픽업 획득 ({pickup_6}번 획득: {}돌)",
                                        pickup_6 - 1
                                    )
                                };
                                logs.push_v1_target(line, format!("E{idx}"));
                            }
                            LogMode::V2 => logs.push_v2_target(format!("E{idx}")),
                            LogMode::None => {}
                        }
                    } else {
                        other_6 += 1;
                        match log_mode {
                            LogMode::V1 => {
                                logs.push_v1_other(format!("[긴급 {idx}] 6★ 상시 획득 (픽뚫)"))
                            }
                            LogMode::V2 => logs.push_v2_other(format!("E{idx}")),
                            LogMode::None => {}
                        }
                    }
                } else if emergency_rnd < 0.08 {
                    star_5 += 1;
                    emergency_5star = true;
                } else if i == 9 && !emergency_5star {
                    star_5 += 1;
                } else {
                    star_4 += 1;
                }
            }
            if pickup_6 >= target_copies {
                break;
            }
        }

        raw_pulls += 1;
        stacks += 1;
        stacks_5 += 1;
        guarantee_120_counter += 1;
        guarantee_240_counter += 1;
        let rnd = rng.random::<f64>();

        if guarantee_240_counter == 240 {
            pickup_6 += 1;
            guarantee_240_counter = 0;
            match log_mode {
                LogMode::V1 => logs.push_v1_target(
                    format!(
                        "[Pull {raw_pulls}] 240뽑 돌파권 획득 ({pickup_6}번 획득: {}돌)",
                        pickup_6 - 1
                    ),
                    format!("P{raw_pulls}"),
                ),
                LogMode::V2 => logs.push_v2_target(format!("P{raw_pulls}")),
                LogMode::None => {}
            }
            if pickup_6 >= target_copies {
                break;
            }
        }

        if guarantee_120_counter == 120 && !used_120_guarantee {
            pickup_6 += 1;
            used_120_guarantee = true;
            guarantee_120_counter = 0;
            stacks = 0;
            match log_mode {
                LogMode::V1 => logs.push_v1_target(
                    format!("[Pull {raw_pulls}] 6★ 픽업 획득 (확정명함 스택 소진)"),
                    raw_pulls.to_string(),
                ),
                LogMode::V2 => logs.push_v2_target(raw_pulls.to_string()),
                LogMode::None => {}
            }
            continue;
        }

        let rate_6 = if stacks >= 65 {
            0.008 + (stacks - 65) as f64 * 0.05
        } else {
            0.008
        };

        if stacks == 80 || rnd < rate_6 {
            stacks = 0;
            stacks_5 = 0;
            if rng.random_bool(0.5) {
                pickup_6 += 1;
                guarantee_120_counter = 0;
                match log_mode {
                    LogMode::V1 => {
                        let line = if pickup_6 == 1 && !used_120_guarantee {
                            format!("[Pull {raw_pulls}] 6★ 픽업 획득 (확정명함 스택 소진)")
                        } else {
                            format!(
                                "[Pull {raw_pulls}] 6★ 픽업 획득 ({pickup_6}번 획득: {}돌)",
                                pickup_6 - 1
                            )
                        };
                        logs.push_v1_target(line, raw_pulls.to_string());
                    }
                    LogMode::V2 => logs.push_v2_target(raw_pulls.to_string()),
                    LogMode::None => {}
                }
                used_120_guarantee = true;
            } else {
                other_6 += 1;
                match log_mode {
                    LogMode::V1 => {
                        logs.push_v1_other(format!("[Pull {raw_pulls}] 6★ 상시 획득 (픽뚫)"))
                    }
                    LogMode::V2 => logs.push_v2_other(raw_pulls.to_string()),
                    LogMode::None => {}
                }
            }
            continue;
        }

        if rnd < 0.08 || stacks_5 >= 10 {
            star_5 += 1;
            stacks_5 = 0;
            continue;
        }

        star_4 += 1;
    }

    let crumbs_total =
        (pickup_6 + other_6) as u64 * 2000 + star_5 as u64 * 200 + star_4 as u64 * 20;

    finalize_endfield(
        game,
        rank,
        raw_pulls,
        PullCounts::SixStar {
            pickup_6,
            other_6,
            star_5,
            star_4,
        },
        crumbs_total,
        logs,
    )
}

pub fn azur_5star_rate(current_pull: u32) -> f64 {
    if current_pull <= 70 {
        0.008
    } else if current_pull <= 80 {
        (8 + (current_pull - 70) * 20) as f64 / 1000.0
    } else if current_pull <= 89 {
        (208 + (current_pull - 80) * 80) as f64 / 1000.0
    } else {
        1.0
    }
}

fn simulate_azur_promilia<R: RngExt>(
    game: GameKind,
    target_rank: i32,
    log_mode: LogMode,
    rng: &mut R,
) -> SimulationResult {
    const BASE_4STAR_RATE: f64 = 0.06;
    const HARD_PITY_4STAR: u32 = 10;
    const REFUND_COST_PER_PULL: u64 = 10;
    const REFUND_5STAR_BASE: u64 = 20;
    const REFUND_5STAR_OVERFLOW: u64 = 50;
    const REFUND_4STAR_FULL_CONST: u64 = 10;
    const REFUND_4STAR_WEAPON_DIFF: u64 = 5;
    const WEAPON_4STAR_PROB: f64 = 0.25;

    let rank = target_rank.clamp(0, 6) as u32;
    let target_copies = rank + 1;

    let mut raw_pulls = 0u32;
    let mut pickup_5 = 0u32;
    let mut star_4 = 0u32;
    let mut weapon_3 = 0u32;
    let mut crumbs_total = 0u64;

    let mut pity_5 = 0u32;
    let mut pity_4 = 0u32;
    let mut logs = Logs::new(log_mode);

    while pickup_5 < target_copies {
        raw_pulls += 1;
        pity_5 += 1;
        pity_4 += 1;

        let curr_random = rng.random::<f64>();
        let rate_5 = azur_5star_rate(pity_5);

        if curr_random < rate_5 {
            pity_5 = 0;
            pickup_5 += 1;
            crumbs_total += if pickup_5 <= 7 {
                REFUND_5STAR_BASE
            } else {
                REFUND_5STAR_OVERFLOW
            };

            match log_mode {
                LogMode::V1 => logs.push_v1_target(
                    format_v1_pickup("5★", raw_pulls, pickup_5, ""),
                    raw_pulls.to_string(),
                ),
                LogMode::V2 => logs.push_v2_target(raw_pulls.to_string()),
                LogMode::None => {}
            }
            continue;
        }

        if pity_4 >= HARD_PITY_4STAR || curr_random < BASE_4STAR_RATE {
            star_4 += 1;
            pity_4 = 0;
            crumbs_total += REFUND_4STAR_FULL_CONST;
            if rng.random::<f64>() < WEAPON_4STAR_PROB {
                crumbs_total -= REFUND_4STAR_WEAPON_DIFF;
            }
            continue;
        }

        weapon_3 += 1;
    }

    finalize_with_pricing(
        game,
        rank,
        raw_pulls,
        PullCounts::FiveStar {
            pickup_5,
            other_5: 0,
            star_4,
            weapon_3,
        },
        crumbs_total,
        REFUND_COST_PER_PULL,
        93_000,
        35.0,
        logs,
    )
}

pub mod games;
pub mod models;
pub mod stats;

#[cfg(feature = "python")]
mod python_bindings {
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyDict;

    use crate::games::simulate_game;
    use crate::models::{GameKind, LogMode, Logs, PullCounts, SimulationResult};
    use crate::stats::{
        AverageStatPoint, MonteCarloStats, StatPoint,
        generate_all_statistics as rs_generate_all_statistics,
        run_monte_carlo as rs_run_monte_carlo,
    };

    fn result_to_pydict<'py>(
        py: Python<'py>,
        res: &SimulationResult,
    ) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("game", res.game)?;
        dict.set_item("target_rank", res.target_rank)?;
        dict.set_item("total_pulls", res.total_pulls)?;

        let raw = PyDict::new(py);
        raw.set_item("pulls", res.raw_pulls)?;
        raw.set_item("cost", res.raw_cost)?;
        dict.set_item("raw", raw)?;

        let after_exchange = PyDict::new(py);
        after_exchange.set_item("pulls", res.after_exchange_pulls)?;
        after_exchange.set_item("cost", res.after_exchange_cost)?;
        dict.set_item("after_exchange", after_exchange)?;

        let trucks = PyDict::new(py);
        trucks.set_item("raw", res.trucks_raw)?;
        trucks.set_item("after_exchange", res.trucks_after_exchange)?;
        trucks.set_item("raw_cost", res.trucks_raw_cost)?;
        trucks.set_item("after_exchange_cost", res.trucks_after_exchange_cost)?;
        dict.set_item("trucks", trucks)?;

        let pull_result = PyDict::new(py);
        match res.pull_counts {
            PullCounts::FiveStar {
                pickup_5,
                other_5,
                star_4,
                weapon_3,
            } => {
                pull_result.set_item("pickup_5", pickup_5)?;
                pull_result.set_item("other_5", other_5)?;
                pull_result.set_item("star_4", star_4)?;
                pull_result.set_item("weapon_3", weapon_3)?;
            }
            PullCounts::SixStar {
                pickup_6,
                other_6,
                star_5,
                star_4,
            } => {
                pull_result.set_item("pickup_6", pickup_6)?;
                pull_result.set_item("other_6", other_6)?;
                pull_result.set_item("star_5", star_5)?;
                pull_result.set_item("star_4", star_4)?;
            }
        }
        dict.set_item("pull_result", pull_result)?;

        let crumbs = PyDict::new(py);
        crumbs.set_item("total", res.crumbs_total)?;
        crumbs.set_item("tickets_changed", res.crumbs_tickets_changed)?;
        crumbs.set_item("remaining", res.crumbs_remaining)?;
        dict.set_item("crumbs", crumbs)?;

        let logs = PyDict::new(py);
        match &res.logs {
            Logs::V1 { log, target } => {
                logs.set_item("log", log)?;
                logs.set_item("target", target)?;
            }
            Logs::V2 {
                target,
                other,
                total,
            } => {
                logs.set_item("target", target)?;
                logs.set_item("other", other)?;
                logs.set_item("total", total)?;
            }
            Logs::None => {}
        }
        dict.set_item("logs", logs)?;

        Ok(dict)
    }

    fn stat_point_to_pydict<'py>(py: Python<'py>, pt: StatPoint) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("pulls", pt.pulls)?;
        d.set_item("cost", pt.cost)?;
        d.set_item("trucks", pt.trucks)?;
        Ok(d)
    }

    fn avg_point_to_pydict<'py>(
        py: Python<'py>,
        pt: AverageStatPoint,
    ) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("pulls", pt.pulls)?;
        d.set_item("cost", pt.cost)?;
        d.set_item("trucks", pt.trucks)?;
        Ok(d)
    }

    fn mc_stats_to_pydict<'py>(
        py: Python<'py>,
        stats: &MonteCarloStats,
    ) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("max", stat_point_to_pydict(py, stats.max)?)?;
        d.set_item("top_10", stat_point_to_pydict(py, stats.top_10)?)?;
        d.set_item("top_30", stat_point_to_pydict(py, stats.top_30)?)?;
        d.set_item("median", stat_point_to_pydict(py, stats.median)?)?;
        d.set_item("average", avg_point_to_pydict(py, stats.average)?)?;
        d.set_item("bottom_30", stat_point_to_pydict(py, stats.bottom_30)?)?;
        d.set_item("bottom_10", stat_point_to_pydict(py, stats.bottom_10)?)?;
        d.set_item("min", stat_point_to_pydict(py, stats.min)?)?;
        Ok(d)
    }

    #[pyfunction]
    fn simulate<'py>(
        py: Python<'py>,
        game_name: &str,
        target_rank: i32,
    ) -> PyResult<Bound<'py, PyDict>> {
        let game = GameKind::from_alias(game_name);
        let mut rng = rand::rng();
        let res = simulate_game(game, target_rank, LogMode::V1, &mut rng);
        result_to_pydict(py, &res)
    }

    #[pyfunction]
    fn v2_simulate<'py>(
        py: Python<'py>,
        game_name: &str,
        target_rank: i32,
    ) -> PyResult<Bound<'py, PyDict>> {
        let game = GameKind::from_alias(game_name);
        let mut rng = rand::rng();
        let res = simulate_game(game, target_rank, LogMode::V2, &mut rng);
        result_to_pydict(py, &res)
    }

    #[pyfunction]
    #[pyo3(signature = (game_name, target_rank, iterations=500_000, use_exchange=true))]
    fn run_monte_carlo<'py>(
        py: Python<'py>,
        game_name: &str,
        target_rank: i32,
        iterations: usize,
        use_exchange: bool,
    ) -> PyResult<Bound<'py, PyDict>> {
        if iterations == 0 {
            return Err(PyValueError::new_err("iterations must be at least 1"));
        }
        let game = GameKind::from_alias(game_name);
        let stats = py.detach(|| rs_run_monte_carlo(game, target_rank, iterations, use_exchange));
        mc_stats_to_pydict(py, &stats)
    }

    #[pyfunction]
    #[pyo3(signature = (iterations=500_000, use_exchange=true))]
    fn generate_all_statistics<'py>(
        py: Python<'py>,
        iterations: usize,
        use_exchange: bool,
    ) -> PyResult<Bound<'py, PyDict>> {
        if iterations == 0 {
            return Err(PyValueError::new_err("iterations must be at least 1"));
        }
        let all_stats = py.detach(|| rs_generate_all_statistics(iterations, use_exchange));
        let root = PyDict::new(py);
        for (game_key, ranks) in all_stats {
            let game_dict = PyDict::new(py);
            for (rank, stats) in ranks {
                game_dict.set_item(rank.to_string(), mc_stats_to_pydict(py, &stats)?)?;
            }
            root.set_item(game_key, game_dict)?;
        }
        Ok(root)
    }

    #[pymodule]
    pub fn gacha_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_function(wrap_pyfunction!(simulate, m)?)?;
        m.add_function(wrap_pyfunction!(v2_simulate, m)?)?;
        m.add_function(wrap_pyfunction!(run_monte_carlo, m)?)?;
        m.add_function(wrap_pyfunction!(generate_all_statistics, m)?)?;
        Ok(())
    }
}

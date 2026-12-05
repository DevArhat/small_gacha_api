import time

import gacha_core
import main
import main_v2
from models import SimulationResponse
from simulator.engine import USING_RUST_ENGINE, GachaSimulator
from simulator.statistics import get_gacha_statistics, v2_get_gacha_statistics


def verify_schemas_and_endpoints():
    assert USING_RUST_ENGINE, "gacha_core Rust 확장이 로드되지 않았습니다."
    rust_sim = GachaSimulator(use_rust=True)
    py_sim = GachaSimulator(use_rust=False)

    games = [
        "gen",
        "hsr",
        "zzz",
        "wuwa",
        "wuwa_raw",
        "end",
        "azur_promilia",
        "ap",
        "azur",
        "아주르프로밀리아",
        "아주르",
        "unknown",
    ]
    ranks = [-1, 0, 2, 6, 99]

    for game in games:
        for rank in ranks:
            r1 = rust_sim.simulate(game, rank)
            p1 = py_sim.simulate(game, rank)
            m1 = SimulationResponse.model_validate(r1)
            assert m1.game == p1["game"]
            assert m1.target_rank == p1["target_rank"]
            assert set(r1["logs"].keys()) == {"log", "target"}

            r2 = rust_sim.v2_simulate(game, rank)
            p2 = py_sim.v2_simulate(game, rank)
            m2 = SimulationResponse.model_validate(r2)
            assert m2.game == p2["game"]
            assert m2.target_rank == p2["target_rank"]
            assert set(r2["logs"].keys()) == {"target", "other", "total"}

    # FastAPI 엔드포인트 직접 호출 검증
    ep1 = main.simulate_gacha("gen", 2)
    SimulationResponse.model_validate(ep1)
    ep2 = main_v2.simulate_gacha("end", 5)
    SimulationResponse.model_validate(ep2)

    live = main_v2.get_live_statistics("hsr", 0, 10_000, True)
    assert live["iterations"] == 10_000
    assert "average" in live["statistics"]

    s1 = main.get_statistics("hsr", 0)
    s2 = main_v2.get_statistics("wuwa", 6)
    assert "median" in s1 and "median" in s2
    print("[PASS] Schema & FastAPI endpoint verification (all games, v1/v2, live stats)")


def verify_statistics_accuracy():
    iterations = 500_000
    cases = [
        ("gen", 0),
        ("gen", 6),
        ("hsr", 0),
        ("hsr", 6),
        ("zzz", 0),
        ("zzz", 6),
        ("wuwa", 0),
        ("wuwa", 6),
        ("end", 0),
        ("end", 5),
        ("azur_promilia", 0),
        ("azur_promilia", 6),
    ]

    v1_ref = get_gacha_statistics("all")
    v2_ref = v2_get_gacha_statistics("all")

    print("\n=== Statistical Accuracy Check (500,000 trials vs JSON baselines) ===")
    for use_exchange, label, ref in [
        (False, "v1 (no exchange)", v1_ref),
        (True, "v2 (with exchange)", v2_ref),
    ]:
        for game, rank in cases:
            rs = gacha_core.run_monte_carlo(game, rank, iterations, use_exchange)
            base = ref[game][str(rank)]

            pulls_diff = abs(rs["average"]["pulls"] - base["average"]["pulls"]) / base["average"]["pulls"]
            cost_diff = abs(rs["average"]["cost"] - base["average"]["cost"]) / base["average"]["cost"]

            assert pulls_diff <= 0.015, (
                f"{label} {game} r{rank} pulls mismatch: rs={rs['average']['pulls']} vs ref={base['average']['pulls']}"
            )
            assert cost_diff <= 0.015, (
                f"{label} {game} r{rank} cost mismatch: rs={rs['average']['cost']} vs ref={base['average']['cost']}"
            )
            print(
                f"  {label:18s} | {game:4s} r{rank} | "
                f"pulls {rs['average']['pulls']:6.2f} vs {base['average']['pulls']:6.2f} ({pulls_diff*100:.2f}%) | "
                f"cost {rs['average']['cost']:10.2f} vs {base['average']['cost']:10.2f} ({cost_diff*100:.2f}%)"
            )
    print("[PASS] Statistical accuracy within 1.5% tolerance")


def run_benchmarks():
    py_sim = GachaSimulator(use_rust=False)
    rs_sim = GachaSimulator(use_rust=True)

    # 1. Single-call simulation benchmark (10,000 runs per game, rank=6)
    n_single = 10_000
    print(f"\n=== Benchmark 1: Single Simulation ({n_single:,} calls, target_rank=6) ===")
    print(f"{'Game':10s} | {'Python (ms/call)':>16s} | {'Rust (ms/call)':>14s} | {'Speedup':>9s}")
    print("-" * 58)
    for game in ["gen", "hsr", "zzz", "wuwa", "wuwa_raw", "end", "azur_promilia"]:
        t0 = time.perf_counter()
        for _ in range(n_single):
            py_sim.simulate(game, 6)
        py_dt = time.perf_counter() - t0

        t0 = time.perf_counter()
        for _ in range(n_single):
            rs_sim.simulate(game, 6)
        rs_dt = time.perf_counter() - t0

        speedup = py_dt / rs_dt
        print(
            f"{game:10s} | {py_dt*1000/n_single:16.4f} | {rs_dt*1000/n_single:14.4f} | {speedup:8.2f}x"
        )

    # 2. 500,000-trial Monte Carlo benchmark (hsr, rank=6)
    n_py_sample = 5_000
    n_mc = 500_000
    t0 = time.perf_counter()
    for _ in range(n_py_sample):
        py_sim.v2_simulate("hsr", 6)
    py_sample_dt = time.perf_counter() - t0
    py_projected_dt = py_sample_dt * (n_mc / n_py_sample)

    t0 = time.perf_counter()
    gacha_core.run_monte_carlo("hsr", 6, n_mc, True)
    rs_mc_dt = time.perf_counter() - t0

    print(f"\n=== Benchmark 2: 500,000-Trial Monte Carlo (hsr, target_rank=6) ===")
    print(f"  Python ({n_py_sample:,} runs actual -> {n_mc:,} projected): {py_sample_dt:.3f}s -> {py_projected_dt:.2f}s")
    print(f"  Rust + Rayon ({n_mc:,} runs actual): {rs_mc_dt:.4f}s")
    print(f"  Speedup: {py_projected_dt / rs_mc_dt:.1f}x")

    # 3. Full 34-combo x 500,000 (17,000,000 simulations)
    t0 = time.perf_counter()
    all_stats = gacha_core.generate_all_statistics(n_mc, True)
    all_dt = time.perf_counter() - t0
    combo_count = sum(len(ranks) for ranks in all_stats.values())
    print(
        f"\n=== Benchmark 3: Full {combo_count}-Combo x {n_mc:,} ({combo_count * n_mc:,} simulations) ==="
    )
    print(f"  Rust + Rayon total wall-clock: {all_dt:.3f}s")


if __name__ == "__main__":
    verify_schemas_and_endpoints()
    verify_statistics_accuracy()
    run_benchmarks()

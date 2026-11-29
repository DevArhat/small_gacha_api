import time
from typing import Optional

from fastapi import APIRouter

from models import SimulationResponse, Gacha
from simulator import GachaSimulator
from simulator.statistics import v2_get_gacha_statistics, run_live_statistics

# SpringBoot의 @RequestMapping("/v2")와 유사한 역할
router = APIRouter(prefix="/v2")
gacha = GachaSimulator()


@router.get("/statistics")
def get_statistics(game: str = 'all', target_rank: Optional[int] = None):
    result = v2_get_gacha_statistics(game, target_rank)
    return result


@router.get("/statistics/live")
def get_live_statistics(
    game: str = 'hsr',
    target_rank: int = 0,
    iterations: int = 100_000,
    use_exchange: bool = True,
):
    clamped_iterations = max(1, min(iterations, 1_000_000))
    started = time.perf_counter()
    stats = run_live_statistics(game, target_rank, clamped_iterations, use_exchange)
    elapsed_ms = round((time.perf_counter() - started) * 1000, 3)
    return {
        "game": game,
        "target_rank": target_rank,
        "iterations": clamped_iterations,
        "use_exchange": use_exchange,
        "elapsed_ms": elapsed_ms,
        "statistics": stats,
    }


@router.get("/simulate", response_model=SimulationResponse)
def simulate_gacha(game: str = 'hsr', target_rank: int = 0):
    result = gacha.v2_simulate(game, target_rank)
    return result


@router.get("/simulate/{game}/{target_rank}", response_model=SimulationResponse)
def simulate_gacha_get(game: str, target_rank: int):
    result = gacha.v2_simulate(game, target_rank)
    return result


@router.post("/simulate/", response_model=SimulationResponse)
def simulate_gacha_post(gacha_request: Gacha):
    result = gacha.v2_simulate(gacha_request.game, gacha_request.target_rank)
    return result

import math

from simulator.games.hoyoverse import init_stats, v2_init_stats

COST_PER_TRUCK = 93_000
PULLS_PER_TRUCK = 35.0
COST_PER_PULL = COST_PER_TRUCK / PULLS_PER_TRUCK


def arrange_stats(stats: dict, change_rate: int = 10) -> dict:
    """아주르 프로밀리아 트럭(93,000원 / 5,600개 = 35뽑) 기준으로 비용과 환급 통계를 계산한다."""
    stats["total_pulls"] = stats["raw"]["pulls"]

    payback_tickets = stats["crumbs"]["total"] // change_rate

    stats["raw"]["cost"] = math.ceil(stats["raw"]["pulls"] * COST_PER_PULL)

    stats["after_exchange"]["pulls"] = max(1, stats["raw"]["pulls"] - payback_tickets)
    stats["after_exchange"]["cost"] = math.ceil(stats["after_exchange"]["pulls"] * COST_PER_PULL)

    stats["trucks"]["raw"] = math.ceil(stats["raw"]["pulls"] / PULLS_PER_TRUCK)
    stats["trucks"]["after_exchange"] = math.ceil(
        stats["after_exchange"]["pulls"] / PULLS_PER_TRUCK
    )
    stats["trucks"]["raw_cost"] = stats["trucks"]["raw"] * COST_PER_TRUCK
    stats["trucks"]["after_exchange_cost"] = stats["trucks"]["after_exchange"] * COST_PER_TRUCK

    stats["crumbs"]["tickets_changed"] = payback_tickets
    stats["crumbs"]["remaining"] = stats["crumbs"]["total"] % change_rate

    return stats


__all__ = ["arrange_stats", "init_stats", "v2_init_stats"]

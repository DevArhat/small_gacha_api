import random

from simulator.games._base import Game
from simulator.games.manjuu import arrange_stats, init_stats, v2_init_stats

BASE_5STAR_RATE = 0.008
BASE_4STAR_RATE = 0.06
HARD_PITY_4STAR = 10
REFUND_COST_PER_PULL = 10
REFUND_5STAR_BASE = 20
REFUND_5STAR_OVERFLOW = 50
REFUND_4STAR_FULL_CONST = 10
REFUND_4STAR_WEAPON_DIFF = 5
WEAPON_4STAR_PROB = 0.25


def get_5star_rate(current_pull: int) -> float:
    """직전 5성 이후 누적 회차(1-indexed)에 따른 5성 획득 확률을 반환한다."""
    if current_pull <= 70:
        return BASE_5STAR_RATE
    if current_pull <= 80:
        return (8 + (current_pull - 70) * 20) / 1000
    if current_pull <= 89:
        return (208 + (current_pull - 80) * 80) / 1000
    return 1.0


class AzurPromilia(Game):
    """아주르 프로밀리아 한정 캐릭터 배너(운명 관측) 시뮬레이터."""

    def run_simulation(self, target_rank: int) -> dict:
        return self._simulate(target_rank, is_v2=False)

    def v2_run_simulation(self, target_rank: int) -> dict:
        return self._simulate(target_rank, is_v2=True)

    def _simulate(self, target_rank: int, is_v2: bool) -> dict:
        clamped_rank = max(0, min(target_rank, 6))
        target_copies = clamped_rank + 1

        stats = v2_init_stats() if is_v2 else init_stats()
        stats["game"] = self.game_name
        stats["target_rank"] = clamped_rank

        pity_5 = 0
        pity_4 = 0

        while stats["pull_result"]["pickup_5"] < target_copies:
            stats["raw"]["pulls"] += 1
            pity_5 += 1
            pity_4 += 1

            curr_random = random.random()
            rate_5 = get_5star_rate(pity_5)

            if curr_random < rate_5:
                pity_5 = 0
                stats["pull_result"]["pickup_5"] += 1
                pickup_count = stats["pull_result"]["pickup_5"]
                stats["crumbs"]["total"] += (
                    REFUND_5STAR_BASE if pickup_count <= 7 else REFUND_5STAR_OVERFLOW
                )

                pull_num = stats["raw"]["pulls"]
                if is_v2:
                    stats["logs"]["total"].append(f"{pull_num}")
                    stats["logs"]["target"].append(f"{pull_num}")
                else:
                    if pickup_count == 1:
                        stats["logs"]["log"].append(f"[Pull {pull_num}] 5★ 픽업 획득 (명함)")
                    else:
                        stats["logs"]["log"].append(
                            f"[Pull {pull_num}] 5★ 픽업 획득 ({pickup_count}번 획득: {pickup_count - 1}돌)"
                        )
                    stats["logs"]["target"].append(f"{pull_num}")
                continue

            if pity_4 >= HARD_PITY_4STAR or curr_random < BASE_4STAR_RATE:
                stats["pull_result"]["star_4"] += 1
                pity_4 = 0
                stats["crumbs"]["total"] += REFUND_4STAR_FULL_CONST
                if random.random() < WEAPON_4STAR_PROB:
                    stats["crumbs"]["total"] -= REFUND_4STAR_WEAPON_DIFF
                continue

            stats["pull_result"]["weapon_3"] += 1

        return arrange_stats(stats, REFUND_COST_PER_PULL)

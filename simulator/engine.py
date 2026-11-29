from .games import get_game_strategy

try:
    import gacha_core
except ImportError:
    gacha_core = None

USING_RUST_ENGINE = gacha_core is not None


class GachaSimulator:
    def __init__(self, use_rust: bool = True):
        self._use_rust = use_rust and gacha_core is not None

    def simulate(self, game_name: str, target_rank: int):
        if self._use_rust:
            return gacha_core.simulate(game_name, target_rank)
        game_strategy = get_game_strategy(game_name)
        return game_strategy.run_simulation(target_rank)

    def v2_simulate(self, game_name: str, target_rank: int):
        if self._use_rust:
            return gacha_core.v2_simulate(game_name, target_rank)
        game_strategy = get_game_strategy(game_name)
        return game_strategy.v2_run_simulation(target_rank)

    def run_monte_carlo(
        self,
        game_name: str,
        target_rank: int,
        iterations: int = 500_000,
        use_exchange: bool = True,
    ) -> dict:
        if gacha_core is None:
            raise RuntimeError(
                "gacha_core Rust 확장이 설치되어 있지 않습니다. "
                "`maturin develop --release`로 먼저 빌드해 주세요."
            )
        return gacha_core.run_monte_carlo(
            game_name, target_rank, iterations, use_exchange
        )

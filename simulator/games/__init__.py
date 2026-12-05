from simulator.games.hoyoverse.genshin import GenshinImpact
from simulator.games.hoyoverse.starrail import HonkaiStarRail
from simulator.games.hoyoverse.zenless import ZenlessZoneZero
from simulator.games.kurogames.wuwa import WutheringWaves
from simulator.games.hypergryph.arknights import Arknights
from simulator.games.hypergryph.endfield import Endfield
from simulator.games.manjuu.azur_promilia import AzurPromilia


GAMES_CONFIG = {
    "원신": (GenshinImpact, ["gen", "genshin", "genshinimpact"]),
    "붕괴: 스타레일": (HonkaiStarRail, ["hsr", "honkaisr", "honkaistarrail", "starrail"]),
    "젠레스 존 제로": (ZenlessZoneZero, ["zzz", "zen", "zenless", "zenzero", "zenlesszonezero", "zenzonezero"]),
    "명조": (WutheringWaves, ["wuwa", "wutheringwaves"]),
    "명조(돌파권 미교환)": (WutheringWaves, ["wuwa_raw", "wutheringwaves_raw"]),
    "엔드필드": (Endfield, ["end", "endfield"]),
    "아주르 프로밀리아": (AzurPromilia, ["azur_promilia", "ap", "azur", "아주르프로밀리아", "아주르"]),
    # "명일방주": (Arknights, ["ark", "arknights"]),
}

ALIAS_MAP = {}

for display_name, (game_class, aliases) in GAMES_CONFIG.items():
    for alias in aliases:
        ALIAS_MAP[alias.lower()] = (game_class, display_name)

def get_game_strategy(input_name: str):
    key = input_name.lower()
    if key in ALIAS_MAP:
        game_class, display_name = ALIAS_MAP[key]
        return game_class(game_name=display_name)
    
    default_class, default_name = ALIAS_MAP["hsr"]
    return default_class(game_name=default_name)
    
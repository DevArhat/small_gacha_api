from fastapi import FastAPI, Request
import uvicorn
from main_v2 import router as v2_router

from simulator import GachaSimulator
from simulator.engine import USING_RUST_ENGINE
from simulator.games import GAMES_CONFIG
from simulator.statistics import get_gacha_statistics
from typing import Optional
from models import SimulationResponse, Gacha

app = FastAPI()
app.include_router(v2_router)
gacha = GachaSimulator()

@app.middleware("http")
async def add_charset_middleware(request: Request, call_next):
    response = await call_next(request)
    # 응답이 JSON이면 무조건 charset=utf-8을 명시해서 보냄
    if "application/json" in response.headers.get("content-type", ""):
        response.headers["content-type"] = "application/json; charset=utf-8"
    return response

@app.get("/")
def read_root():
    return {
        "title": "Gacha Simulator API",
        "description": "원신, 붕괴스타레일, 젠레스 존 제로, 명조, 엔드필드, 아주르 프로밀리아 가챠 시뮬레이터 API",
        "engine": "rust" if USING_RUST_ENGINE else "python",
        "usage": "자세한 사용법은 github README 또는 /docs를 참고하세요.",
        "links": {
            "documentation": "/docs",
            "github": "https://github.com/DevArhat/small_gacha_api"
        },
    }

@app.get("/list")
def get_games_list_json():
    games_data = []
    for display_name, (_, aliases) in GAMES_CONFIG.items():
        games_data.append({
            "name": display_name,
            "aliases": aliases,
            "id": aliases[0] # 대표 ID로 첫 번째 별칭 사용
        })
    return {"games": games_data}

@app.get("/list/aliases")
def get_games_list():
    keys = GAMES_CONFIG.keys()
    values = [GAMES_CONFIG[key][1] for key in keys]
    return {"games": dict(zip(keys, values))}

@app.get("/statistics")
def get_statistics(game: str = 'all', target_rank: Optional[int] = None):
    result = get_gacha_statistics(game, target_rank)
    return result



@app.get("/simulate", response_model=SimulationResponse)
def simulate_gacha(game: str = 'hsr', target_rank: int = 0):
    result = gacha.simulate(game, target_rank)
    return result

@app.get("/simulate/{game}/{target_rank}", response_model=SimulationResponse)
def simulate_gacha_get(game: str, target_rank: int):
    result = gacha.simulate(game, target_rank)
    return result

@app.post("/simulate/", response_model=SimulationResponse)
def simulate_gacha_post(gacha_request: Gacha):
    result = gacha.simulate(gacha_request.game, gacha_request.target_rank)
    return result

if __name__ == "__main__":
    uvicorn.run("main:app", reload=True)
# Nexus Trader

Vitrine technique du projet Nexus Trader : systeme de trading autonome AI-first, oriente robustesse, gestion du risque et execution fiable. Python pilote l analyse et l orchestration, Rust assure le coeur d execution bas latence. Ce depot met en avant une architecture modulaire, observable et industrialisable pour des clients Malt.

## Architecture

Pipeline modulaire et event-driven, orchestre via Docker Compose (Redis + Brain + Cerberus + Darwin).

```mermaid
flowchart LR
    Market["Market data\n(websocket + REST)"]
    News["News + sentiment"]
    Signal["Signal Factory\n+ indicators"]
    Context["Context pack\n+ memory"]
    Scoring["Hybrid Scoring V5.1\n+ LLM auditor"]
    Kinetic["Kinetic Gate\nvolatility filter"]
    Brain["Python Brain\nL2/L3 decision"]
    Guardian["Guardian\nrisk limits"]
    RustExec["Rust Execution Core\npre-trade gate + routing"]
    Exchange["Exchange"]
    Redis[(Redis state + metrics)]
    Recorder["Recorder\njournal + snapshots"]
    Darwin["Darwin\nstrategy evolution"]
    Cerberus["Cerberus\nmonitoring + kill switch"]

    Market --> Signal --> Scoring
    News --> Context --> Scoring
    Scoring --> Kinetic --> Brain --> Guardian --> RustExec --> Exchange
    Brain --> Redis
    Guardian --> Redis
    RustExec --> Redis
    Brain --> Recorder --> Darwin
    Redis <--> Cerberus
```

- Python Brain orchestre L2/L3, contexte et selection d action.
- Kinetic Gate filtre l entree selon volatilite et microstructure.
- Guardian applique les limites (levier, slippage, drawdown) avec fail-safe.
- Rust Execution Core applique les pre-trade checks et le routage d ordres.
- Cerberus supervise KPIs, alertes et kill switch en temps reel.
- Darwin analyse les journaux et propose des evolutions de strategie.
- Redis centralise etats, KPIs et snapshots pour une observabilite claire.

## Stack Technique

- **Langages**: Python 3.10 (analyse, orchestration), Rust (execution core)
- **Async/IO**: asyncio, aiohttp, websockets
- **Quant/TA**: pandas, numpy, scipy, ta, mplfinance
- **Exchange**: ccxt
- **IA/LLM**: openai, google-generativeai, sentence-transformers
- **Vector store**: chromadb
- **Schema/validation**: pydantic, pydantic-settings
- **Infra**: Docker, Docker Compose, Redis
- **Alerting**: Telegram Bot API, Twilio
- **Perf/IO**: orjson

## Roadmap (Rust expansion)

- **Data feeder Rust**: ingestion websocket/REST, normalisation temps reel, backpressure propre.
- **Risk engine Rust**: calculs deterministes (exposure, drawdown, stress), audits et traces.
- **Smart order routing Rust**: retry policies, market impact, idempotence forte.
- **Interop Python <-> Rust**: gRPC ou bindings pyo3 pour garder l orchestration Python.
- **Backtest engine Rust**: simulation rapide, replay event-driven, profiling reproductible.

## Snippets de code non sensibles

### config_dynamic.json (exemple de parametres)

```json
{
  "RISQUE_BASE": 0.99,
  "force_cooldown_minutes": 999,
  "TEST_KEY": "INTELLIGENCE_OK",
  "USE_HYBRID_V51": 1
}
```

### app/dynamic_config.py (bornage des parametres)

```python
_FLOAT_LIMITS = {
    "RISQUE_BASE": (0.005, 0.10),
    "RISQUE_BOOST": (0.005, 0.12),
    "RISQUE_DEFENSIF": (0.001, 0.05),
}

_INT_LIMITS = {
    "INTERVALLE_L2": (1, 16),
    "INTERVALLE_L3": (1, 32),
    "USE_HYBRID_V51": (0, 1),
}

ALLOWED_KEYS = set(_FLOAT_LIMITS) | set(_INT_LIMITS)

def sanitize_dynamic_config(raw, defaults, *, allow_unsafe=False):
    config = dict(defaults or {})
    changes = {}

    if not isinstance(raw, dict):
        return config, {"__error__": {"reason": "raw_not_a_dict"}}

    for key in ALLOWED_KEYS:
        if key not in raw:
            continue
        # clamp values and record changes
    return config, changes
```

### rust_execution/src/lib.rs (execution gate)

```rust
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct OrderRequest {
    pub price: f64,
    pub quantity: f64,
    pub leverage: u8,
    pub slippage_bps: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RiskLimits {
    pub max_leverage: u8,
    pub max_slippage_bps: u16,
    pub max_notional: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExecutionDecision {
    pub allow: bool,
    pub reason_code: u8,
    pub notional: f64,
}

pub const REASON_OK: u8 = 0;
pub const REASON_LEVERAGE: u8 = 1;
pub const REASON_SLIPPAGE: u8 = 2;
pub const REASON_NOTIONAL: u8 = 3;

#[no_mangle]
pub extern "C" fn nexus_pre_trade_check(
    req: OrderRequest,
    limits: RiskLimits,
) -> ExecutionDecision {
    let notional = req.price * req.quantity;
    if req.leverage > limits.max_leverage {
        return ExecutionDecision { allow: false, reason_code: REASON_LEVERAGE, notional };
    }
    if req.slippage_bps > limits.max_slippage_bps {
        return ExecutionDecision { allow: false, reason_code: REASON_SLIPPAGE, notional };
    }
    if limits.max_notional > 0.0 && notional > limits.max_notional {
        return ExecutionDecision { allow: false, reason_code: REASON_NOTIONAL, notional };
    }
    ExecutionDecision { allow: true, reason_code: REASON_OK, notional }
}
```

### app/risk_schema.py (schema de risque)

```python
class RiskTier(str, Enum):
    PLATINUM = "PLATINUM"
    GOLD = "GOLD"
    SILVER = "SILVER"
    BRONZE = "BRONZE"
    TRASH = "TRASH"

class RiskFlag(str, Enum):
    RISK_SPOOFING = "RISK_SPOOFING"
    NEWS_DANGER = "NEWS_DANGER"
    EXCHANGE_RISK = "EXCHANGE_RISK"
    DATA_STALE = "DATA_STALE"
    NONE = "NONE"

def normalize_flags(flags: Sequence[str]) -> List[str]:
    clean = []
    for f in flags or []:
        if f is None:
            continue
        f_str = str(f).strip().upper()
        if not f_str:
            continue
        if f_str not in {x.value for x in RiskFlag}:
            raise ValueError(f"Unknown flag: {f_str}")
        clean.append(f_str)
    return sorted(set(clean)) or [RiskFlag.NONE.value]
```

### docker-compose.yml (services principaux)

```yaml
services:
  redis:
    image: redis:alpine
    ports:
      - "127.0.0.1:6379:6379"
    command: redis-server --appendonly yes --protected-mode no

  nexus_bot:
    build: .
    depends_on:
      - redis
    volumes:
      - ./data:/app/data
      - ./.env:/app/.env
    environment:
      - REDIS_HOST=redis
    command: python app/main.py
```

## Screenshots

Exemples de sorties analytiques et dashboards (PNG dans `screenshots/`).

![Chart analysis](./screenshots/chart_analysis.png)
![Test chart](./screenshots/test_chart.png)

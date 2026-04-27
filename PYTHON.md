# arc-agi-rs Python Documentation 🐍

The **`arc-agi-rs`** package provides blazing-fast, synchronous Python bindings for the Rust `arc-agi-rs` library. Built with [maturin](https://www.maturin.rs/) and [pyo3](https://pyo3.rs/), it ships a pre-compiled native extension that embeds its own Tokio runtime, no `asyncio`, no event loops, just clean blocking calls.

## 📦 Installation

Install from PyPI (requires Python ≥ 3.12):

```sh
pip install arc-agi-rs
```

Or build locally from source:

```sh
# Create and activate a virtual environment
python3 -m venv .venv
source .venv/bin/activate

# Build the native extension
pip install maturin
maturin develop --features python
```

## 🚀 Quick Start

```python
from arc_agi_rs import ArcAgiClient

client = ArcAgiClient(api_key="your-api-key", cookie_store=True)

# List available environments
envs = client.list_environments()
print(f"{len(envs)} environments available")

# Open a scorecard and play one game
card_id = client.open_scorecard(tags=["agent"])
frame = client.reset("ls20", card_id, seed=42)
print(f"GUID: {frame.guid}  State: {frame.state}")

result = client.close_scorecard(card_id)
print(f"Final score: {result.score:.2f}")
```

## 🎮 Game Flow

```python
from arc_agi_rs import ArcAgiClient

client = ArcAgiClient(api_key="your-api-key", cookie_store=True)

card_id = client.open_scorecard(tags=["agent"])
envs = client.list_environments()
game_id = envs[0].game_id

# Reset the game
frame = client.reset(game_id, card_id)
guid = frame.guid

# Step through actions until the game ends
while frame.state == "NOT_FINISHED":
    action_id = frame.available_actions[0]
    frame = client.step(
        game_id, card_id, guid, action_id,
        data={"x": 0, "y": 0},
    )
    print(f"State: {frame.state}  Levels: {frame.levels_completed}/{frame.win_levels}")

scorecard = client.close_scorecard(card_id)
print(f"Final score: {scorecard.score:.2f}")
```

## 📖 API Reference

### `ArcAgiClient`

```python
ArcAgiClient(
    api_key: str | None = None,
    base_url: str | None = None,
    cookie_store: bool = False,
    proxy: str | None = None,
)
```

Falls back to the `ARC_API_KEY` and `ARC_BASE_URL` environment variables when the keyword arguments are omitted.

**Methods:**

| Method                                                            | Returns                 | Description                                 |
| ----------------------------------------------------------------- | ----------------------- | ------------------------------------------- |
| `get_anonymous_key()`                                             | `str`                   | Retrieve a temporary anonymous API key      |
| `list_environments()`                                             | `list[EnvironmentInfo]` | List all available game environments        |
| `get_environment(game_id)`                                        | `EnvironmentInfo`       | Get metadata for a single environment       |
| `open_scorecard(source_url?, tags?, competition_mode?)`           | `str`                   | Create a scorecard and return its `card_id` |
| `get_scorecard(card_id)`                                          | `EnvironmentScorecard`  | Retrieve an existing scorecard              |
| `close_scorecard(card_id)`                                        | `EnvironmentScorecard`  | Finalise a scorecard and return scores      |
| `reset(game_id, scorecard_id, guid?, seed?)`                      | `FrameData`             | Reset a game to its initial state           |
| `step(game_id, scorecard_id, guid, action_id, data?, reasoning?)` | `FrameData`             | Send one action and receive the next frame  |

All methods raise `RuntimeError` on network or HTTP failure.

### `EnvironmentInfo`

Read-only object returned by `list_environments` and `get_environment`.

| Attribute     | Type                | Description                            |
| ------------- | ------------------- | -------------------------------------- |
| `game_id`     | `str`               | Unique game identifier (e.g. `"ls20"`) |
| `title`       | `str \| None`       | Human-readable title                   |
| `default_fps` | `int \| None`       | Default frames-per-second              |
| `tags`        | `list[str] \| None` | Classification tags                    |

### `FrameData`

Read-only object returned by `reset` and `step`.

| Attribute           | Type          | Description                                                               |
| ------------------- | ------------- | ------------------------------------------------------------------------- |
| `game_id`           | `str`         | Game identifier                                                           |
| `guid`              | `str \| None` | Unique run identifier from the server                                     |
| `state`             | `str`         | Lifecycle state: `"NOT_PLAYED"`, `"NOT_FINISHED"`, `"WIN"`, `"GAME_OVER"` |
| `levels_completed`  | `int`         | Levels completed so far                                                   |
| `win_levels`        | `int`         | Total levels required to win                                              |
| `available_actions` | `list[int]`   | Action IDs the agent may send next                                        |
| `full_reset`        | `bool`        | Whether the response is a full game reset                                 |

### `EnvironmentScorecard`

Read-only object returned by `get_scorecard` and `close_scorecard`.

| Attribute                      | Type           | Description                         |
| ------------------------------ | -------------- | ----------------------------------- |
| `card_id`                      | `str`          | Scorecard identifier                |
| `score`                        | `float`        | Aggregate score (0.0–115.0)         |
| `competition_mode`             | `bool \| None` | Whether competition mode is enabled |
| `total_environments_completed` | `int \| None`  | Environments fully completed        |
| `total_environments`           | `int \| None`  | Total environments on the scorecard |
| `total_levels_completed`       | `int \| None`  | Total levels completed              |
| `total_levels`                 | `int \| None`  | Total levels on the scorecard       |
| `total_actions`                | `int \| None`  | Total actions taken                 |

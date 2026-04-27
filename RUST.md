# arc-agi-rs Rust Documentation 🦀

`arc-agi-rs` is a pure-Rust async client for the [ARC-AGI-3](https://three.arcprize.org) REST API. It is designed for seamless usage within the `tokio` ecosystem and exposes a fluent builder API mirroring the Python `Arcade` class.

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
arc-agi-rs = "0.1.0"
tokio = { version = "1", features = ["full"] }
```

## 🚀 Quick Start

```rust,no_run
use arc_agi_rs::client::Client;
use arc_agi_rs::params::{MakeParams, ScorecardParams};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::builder()
        .api_key("my-api-key")
        .cookie_store(true)
        .build()?;

    // Open a scored session
    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["agent".to_string()])))
        .await?;

    // Reset a game environment
    let frame = client
        .reset(MakeParams::new("ls20", &card_id).seed(42))
        .await?;

    println!("GUID: {:?}", frame.guid);
    println!("State: {}", frame.state);
    println!("Levels to complete: {}", frame.win_levels);

    // Close and retrieve the final score
    let result = client.close_scorecard(&card_id).await?;
    println!("Final score: {:.2}", result.score);

    Ok(())
}
```

## 🔧 Client Configuration

Use `Client::builder()` to configure the client before construction. All options fall back to environment variables when not set explicitly.

```rust,no_run
use arc_agi_rs::client::Client;

let client = Client::builder()
    .api_key("my-api-key")           // or set ARC_API_KEY env var
    .base_url("https://three.arcprize.org") // or set ARC_BASE_URL env var
    .cookie_store(true)              // required for session-based game flows
    .proxy("socks5://127.0.0.1:9050") // optional
    .build()
    .expect("failed to build client");
```

| Environment Variable | Description                        | Default                      |
| -------------------- | ---------------------------------- | ---------------------------- |
| `ARC_API_KEY`        | API key for authenticated requests | (empty)                      |
| `ARC_BASE_URL`       | Base URL of the ARC-AGI-3 server   | `https://three.arcprize.org` |

## 🎮 Game Flow

A typical agent run follows this sequence:

1. `open_scorecard`: create a scored session
1. `list_environments`: discover available game IDs
1. `reset`: initialise a game and receive the first frame
1. `step` (loop): send actions until the game ends
1. `close_scorecard`: finalise and retrieve scores

```rust,ignore
use arc_agi_rs::client::Client;
use arc_agi_rs::params::{MakeParams, StepParams};
use arc_agi_rs::serde_json::json;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::builder().cookie_store(true).build()?;

    let card_id = client.open_scorecard(None).await?;
    let envs = client.list_environments().await?;
    let game_id = &envs.first().expect("no environments available").game_id;

    let frame = client.reset(MakeParams::new(game_id, &card_id)).await?;
    let guid = frame.guid.expect("server always returns a guid on reset");

    // Step through an action
    let next = client
        .step(
            StepParams::new(game_id, &card_id, &guid, 1)
                .data(json!({"x": 0, "y": 0})),
        )
        .await?;

    println!("State after step: {}", next.state);

    let scorecard = client.close_scorecard(&card_id).await?;
    println!("Final score: {:.2}", scorecard.score);

    Ok(())
}
```

## 📖 API Reference

### `Client`

The main HTTP client. Create with `Client::new()` (reads from env vars) or `Client::builder()`.

| Method                     | Description                                     |
| -------------------------- | ----------------------------------------------- |
| `get_anonymous_key()`      | Retrieve a temporary anonymous API key          |
| `list_environments()`      | List all game environments on the server        |
| `get_environment(id)`      | Get metadata for a single environment           |
| `open_scorecard(params)`   | Create a new scorecard and return its `card_id` |
| `get_scorecard(card_id)`   | Retrieve an existing scorecard                  |
| `close_scorecard(card_id)` | Finalise a scorecard and return scores          |
| `reset(params)`            | Reset a game to its initial state               |
| `step(params)`             | Send one action and receive the next frame      |

### Request Builders

| Builder           | Purpose                                                     |
| ----------------- | ----------------------------------------------------------- |
| `ClientConfig`    | API key, base URL, and operation mode                       |
| `ScorecardParams` | Tags, source URL, and competition mode for `open_scorecard` |
| `MakeParams`      | Game ID, scorecard ID, seed, and GUID for `reset`           |
| `StepParams`      | Action ID, data payload, and reasoning for `step`           |

### Domain Types

| Type                   | Description                                                                   |
| ---------------------- | ----------------------------------------------------------------------------- |
| `EnvironmentInfo`      | Metadata for a single game environment                                        |
| `FrameData`            | Full response from `reset` or `step`                                          |
| `GameState`            | Lifecycle state (`NotPlayed`, `NotFinished`, `Win`, `GameOver`)               |
| `OperationMode`        | Environment discovery strategy (`Normal`, `Online`, `Offline`, `Competition`) |
| `EnvironmentScorecard` | Final or intermediate scorecard data                                          |

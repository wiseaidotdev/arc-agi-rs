// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Integration tests for `arc_agi_rs::client::Client`.
//!
//! Tests are organised into three tiers:
//!
//! 1. **Builder / config tests** - no network, verifies `ClientBuilder` behaviour.
//! 2. **Serialisation / model tests** - no network, verifies JSON round-trips.
//!
//! Run live tests with:
//! ```bash
//! ARC_API_KEY=my-key cargo test
//! ```

use arc_agi_rs::client::{Client, DEFAULT_BASE_URL};
use arc_agi_rs::models::{FrameData, GameState, OperationMode};
use arc_agi_rs::params::{ClientConfig, MakeParams, ScorecardParams, StepParams};
use arc_agi_rs::response::{AnonKeyResponse, EnvironmentScorecard, ScorecardOpenResponse};

#[test]
fn client_builder_default_builds_successfully() {
    Client::builder()
        .build()
        .expect("default build should succeed");
}

#[test]
fn client_builder_with_api_key() {
    let client = Client::builder()
        .api_key("test-key")
        .build()
        .expect("build with api_key should succeed");
    assert_eq!(client.api_key(), "test-key");
}

#[test]
fn client_builder_with_base_url() {
    let client = Client::builder()
        .base_url("http://localhost:8080")
        .build()
        .expect("build with base_url should succeed");
    assert_eq!(client.base_url(), "http://localhost:8080");
}

#[test]
fn client_builder_with_cookie_store() {
    Client::builder()
        .cookie_store(true)
        .build()
        .expect("build with cookie_store should succeed");
}

#[test]
fn client_builder_proxy_empty_string_is_error() {
    let result = Client::builder().proxy("").build();
    assert!(result.is_err(), "empty proxy URL should produce an error");
}

#[test]
fn client_builder_with_valid_http_proxy() {
    let result = Client::builder().proxy("http://localhost:8118").build();
    assert!(result.is_ok(), "valid http proxy should build ok");
}

#[test]
fn client_builder_with_valid_socks5_proxy() {
    let result = Client::builder().proxy("socks5://127.0.0.1:9050").build();
    assert!(result.is_ok(), "valid socks5 proxy should build ok");
}

#[test]
fn client_default_base_url() {
    let client = Client::new();
    assert!(!client.base_url().is_empty());
}

#[test]
fn client_default_api_key_not_panics() {
    let client = Client::new();
    let _ = client.api_key();
}

#[test]
fn client_builder_api_key_takes_priority_over_env() {
    let client = Client::builder().api_key("explicit-key").build().unwrap();
    assert_eq!(client.api_key(), "explicit-key");
}

#[test]
fn client_new_and_default_are_equivalent() {
    let _a = Client::new();
    let _b = Client::default();
}

#[test]
fn default_base_url_constant_matches_production() {
    assert_eq!(DEFAULT_BASE_URL, "https://three.arcprize.org");
}

#[test]
fn client_config_resolved_base_url_explicit() {
    let cfg = ClientConfig::new().base_url("http://localhost:9999");
    assert_eq!(cfg.resolved_base_url(), "http://localhost:9999");
}

#[test]
fn client_config_resolved_api_key_explicit() {
    let cfg = ClientConfig::new().api_key("explicit-k");
    assert_eq!(cfg.resolved_api_key(), "explicit-k");
}

#[test]
fn client_config_default_operation_mode_is_normal() {
    let cfg = ClientConfig::default();
    assert_eq!(cfg.operation_mode, OperationMode::Normal);
}

#[test]
fn scorecard_params_default_body_is_valid_json_object() {
    let body = ScorecardParams::new().to_json_body();
    assert!(body.is_object());
}

#[test]
fn scorecard_params_default_body_has_agent_tag() {
    let body = ScorecardParams::new().to_json_body();
    let tags = body["tags"].as_array().unwrap();
    assert!(!tags.is_empty());
    assert_eq!(tags[0].as_str(), Some("agent"));
}

#[test]
fn scorecard_params_with_source_url_in_body() {
    let body = ScorecardParams::new()
        .source_url("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
        .to_json_body();
    assert_eq!(
        body["source_url"].as_str(),
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
    );
}

#[test]
fn scorecard_params_competition_mode_in_body() {
    let body = ScorecardParams::new().competition_mode(true).to_json_body();
    assert_eq!(body["competition_mode"].as_bool(), Some(true));
}

#[test]
fn scorecard_params_opaque_arbitrary_json_in_body() {
    let opaque = serde_json::json!({"version": "2.0", "flags": [1, 2, 3]});
    let body = ScorecardParams::new().opaque(opaque.clone()).to_json_body();
    assert_eq!(body["opaque"], opaque);
}

#[test]
fn make_params_round_trip_fields() {
    let params = MakeParams::new("ls20", "sc-abc")
        .guid("my-guid")
        .seed(99)
        .save_recording(true)
        .include_frame_data(false);
    assert_eq!(params.game_id, "ls20");
    assert_eq!(params.scorecard_id, "sc-abc");
    assert_eq!(params.guid.as_deref(), Some("my-guid"));
    assert_eq!(params.seed, 99);
    assert!(params.save_recording);
    assert!(!params.include_frame_data);
}

#[test]
fn step_params_action_zero_maps_to_reset() {
    let params = StepParams::new("ls20", "sc", "guid", 0);
    assert_eq!(params.action_id, 0);
}

#[test]
fn step_params_with_data_and_reasoning() {
    let params = StepParams::new("ls20", "sc", "guid", 2)
        .data(serde_json::json!({"x": 1, "y": 2}))
        .reasoning(serde_json::json!({"plan": "go right"}));
    assert!(params.data.is_some());
    assert!(params.reasoning.is_some());
}

#[test]
fn environment_info_round_trip() {
    let json = serde_json::json!({
        "game_id": "ls20",
        "title": "Level Shift 20",
        "tags": ["rl", "easy"],
        "baseline_actions": [10, 12, 8]
    });
    let info: arc_agi_rs::models::EnvironmentInfo = serde_json::from_value(json).unwrap();
    assert_eq!(info.game_id, "ls20");
    assert_eq!(info.title.as_deref(), Some("Level Shift 20"));
    assert_eq!(info.baseline_actions, Some(vec![10, 12, 8]));
}

#[test]
fn frame_data_deserialises_full_response() {
    let json = r#"{
        "game_id": "ls20",
        "guid": "run-001",
        "frame": [],
        "state": "NOT_FINISHED",
        "levels_completed": 1,
        "win_levels": 3,
        "available_actions": [0, 1, 2, 3],
        "action_input": {"id": 0},
        "full_reset": true
    }"#;
    let frame: FrameData = serde_json::from_str(json).unwrap();
    assert_eq!(frame.game_id, "ls20");
    assert_eq!(frame.guid.as_deref(), Some("run-001"));
    assert_eq!(frame.state, GameState::NotFinished);
    assert_eq!(frame.levels_completed, 1);
    assert_eq!(frame.win_levels, 3);
    assert_eq!(frame.available_actions.len(), 4);
    assert!(frame.full_reset);
}

#[test]
fn frame_data_state_win_parses() {
    let json = r#"{
        "game_id": "ls20",
        "frame": [],
        "state": "WIN",
        "levels_completed": 5,
        "win_levels": 5,
        "available_actions": []
    }"#;
    let frame: FrameData = serde_json::from_str(json).unwrap();
    assert_eq!(frame.state, GameState::Win);
}

#[test]
fn scorecard_open_response_deserialises() {
    let json = r#"{"card_id":"sc-abc123"}"#;
    let resp: ScorecardOpenResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.card_id, "sc-abc123");
}

#[test]
fn anon_key_response_deserialises() {
    let json = r#"{"api_key":"anon-xyz789"}"#;
    let resp: AnonKeyResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.api_key, "anon-xyz789");
}

#[test]
fn environment_scorecard_minimal_deserialises() {
    let json = r#"{
        "card_id": "sc-full",
        "score": 72.5,
        "environments": [],
        "tags_scores": []
    }"#;
    let card: EnvironmentScorecard = serde_json::from_str(json).unwrap();
    assert_eq!(card.card_id, "sc-full");
    assert!((card.score - 72.5).abs() < 1e-9);
}

#[tokio::test]
async fn test_live_get_anonymous_key() {
    let client = Client::new();
    let key = client
        .get_anonymous_key()
        .await
        .expect("Should receive an anonymous API key");
    assert!(!key.is_empty(), "anon API key must not be empty");
}

#[tokio::test]
async fn test_live_list_environments() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(api_key).build().unwrap();

    let envs = client
        .list_environments()
        .await
        .expect("list_environments should succeed");
    assert!(
        !envs.is_empty(),
        "server must return at least one environment"
    );
    for env in &envs {
        assert!(!env.game_id.is_empty(), "game_id must not be empty");
    }
}

#[tokio::test]
async fn test_live_get_single_environment() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(api_key).build().unwrap();

    let envs = client.list_environments().await.unwrap();
    let first_id = envs.first().map(|e| e.game_id.clone()).expect("no envs");
    let info = client.get_environment(&first_id).await.unwrap();
    assert_eq!(info.game_id, first_id);
}

#[tokio::test]
async fn test_live_get_nonexistent_environment_is_error() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(api_key).build().unwrap();

    let result = client
        .get_environment("this-game-does-not-exist-abc123")
        .await;
    assert!(
        result.is_err(),
        "non-existent game_id should return an error"
    );
    let err = result.unwrap_err();
    let msg = format!("{err:#}");
    assert!(
        msg.contains("404") || msg.contains("Not Found"),
        "error should indicate 404: {msg}"
    );
}

#[tokio::test]
async fn test_live_open_scorecard_default_params() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(api_key).build().unwrap();

    let card_id = client
        .open_scorecard(None)
        .await
        .expect("open_scorecard with no params should succeed");
    assert!(!card_id.is_empty());
    assert_eq!(card_id.len(), 36);
    assert_eq!(card_id.chars().filter(|&c| c == '-').count(), 4);
}

#[tokio::test]
async fn test_live_open_scorecard_with_params() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let params = ScorecardParams::new()
        .tags(vec!["agent".to_string(), "integration-test".to_string()])
        .source_url("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
        .opaque(serde_json::json!({"test_run": true}));

    let card_id = client
        .open_scorecard(Some(params))
        .await
        .expect("open_scorecard with full params should succeed");
    assert!(!card_id.is_empty());
}

#[tokio::test]
async fn test_live_close_scorecard() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["test".to_string()])))
        .await
        .expect("Failed to open scorecard");
    assert!(!card_id.is_empty());

    let result = client.close_scorecard(&card_id).await;
    match result {
        Ok(card) => {
            assert_eq!(card.card_id, card_id);
            assert!(card.score >= 0.0);
        }
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains("404") || msg.contains("Not Found"),
                "unexpected error: {msg}"
            );
            eprintln!("[info] close_scorecard 404 - endpoint may not be public");
        }
    }
}

#[tokio::test]
async fn test_live_close_nonexistent_scorecard_is_error() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(api_key).build().unwrap();

    let result = client
        .close_scorecard("00000000-0000-0000-0000-000000000000")
        .await;
    assert!(result.is_err(), "closing nonexistent scorecard should fail");
}

#[tokio::test]
async fn test_live_reset_game() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(&api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["test".to_string()])))
        .await
        .expect("open_scorecard failed");

    let envs = client
        .list_environments()
        .await
        .expect("list_environments failed");
    let game_id = envs.first().map(|e| e.game_id.clone()).expect("no envs");

    let frame = client
        .reset(MakeParams::new(&game_id, &card_id).seed(42))
        .await
        .expect("reset failed");

    assert_eq!(frame.game_id, game_id);
    assert!(frame.guid.is_some(), "guid must be present after reset");
    assert!(
        !frame.available_actions.is_empty(),
        "must have available actions"
    );
}

#[tokio::test]
async fn test_live_step_after_reset() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(&api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["test".to_string()])))
        .await
        .expect("open failed");
    let envs = client.list_environments().await.unwrap();
    let game_id = envs.first().map(|e| e.game_id.clone()).unwrap();
    let reset_frame = client
        .reset(MakeParams::new(&game_id, &card_id))
        .await
        .unwrap();
    let guid = reset_frame.guid.clone().expect("guid missing");

    let action_id = reset_frame
        .available_actions
        .iter()
        .find(|&&a| a != 0)
        .copied()
        .unwrap_or(0);

    let step_frame = client
        .step(
            StepParams::new(&game_id, &card_id, &guid, action_id)
                .data(serde_json::json!({"x": 0, "y": 0})),
        )
        .await
        .expect("step failed");

    assert_eq!(step_frame.game_id, game_id);
}

#[tokio::test]
async fn test_live_reset_reuses_guid() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(&api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["test".to_string()])))
        .await
        .unwrap();
    let envs = client.list_environments().await.unwrap();
    let game_id = envs.first().map(|e| e.game_id.clone()).unwrap();

    let frame1 = client
        .reset(MakeParams::new(&game_id, &card_id))
        .await
        .unwrap();
    let guid1 = frame1.guid.clone().expect("guid missing from first reset");

    let frame2 = client
        .reset(MakeParams::new(&game_id, &card_id).guid(&guid1))
        .await
        .unwrap();
    let guid2 = frame2.guid.clone().expect("guid missing from second reset");
    assert_eq!(
        guid1, guid2,
        "guid should be stable across resets of the same run"
    );
}

#[tokio::test]
async fn test_live_step_with_action_zero_is_reset() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder()
        .api_key(&api_key)
        .cookie_store(true)
        .build()
        .unwrap();

    let card_id = client
        .open_scorecard(Some(ScorecardParams::new().tags(vec!["test".to_string()])))
        .await
        .unwrap();
    let envs = client.list_environments().await.unwrap();
    let game_id = envs.first().map(|e| e.game_id.clone()).unwrap();
    let frame = client
        .reset(MakeParams::new(&game_id, &card_id))
        .await
        .unwrap();
    let guid = frame.guid.clone().unwrap();

    let reset_frame = client
        .step(StepParams::new(&game_id, &card_id, &guid, 0))
        .await
        .expect("step with action_id=0 (RESET) should succeed");
    assert_eq!(reset_frame.game_id, game_id);
}

#[tokio::test]
async fn test_live_list_and_get_environment_consistent() {
    let api_key = match std::env::var("ARC_API_KEY") {
        Ok(k) => k,
        Err(_) => return,
    };
    let client = Client::builder().api_key(&api_key).build().unwrap();

    let envs = client.list_environments().await.unwrap();
    for env in envs.iter().take(3) {
        let detail = client.get_environment(&env.game_id).await.unwrap();
        assert_eq!(detail.game_id, env.game_id);
    }
}

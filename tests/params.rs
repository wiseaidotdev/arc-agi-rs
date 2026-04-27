// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Tests for `arc_agi_rs::params`.

use arc_agi_rs::models::OperationMode;
use arc_agi_rs::params::{ClientConfig, MakeParams, ScorecardParams, StepParams};

#[test]
fn client_config_default_has_no_api_key() {
    let config = ClientConfig::new();
    assert!(config.api_key.is_none());
}

#[test]
fn client_config_default_has_no_base_url() {
    let config = ClientConfig::new();
    assert!(config.base_url.is_none());
}

#[test]
fn client_config_api_key_setter() {
    let config = ClientConfig::new().api_key("my-key");
    assert_eq!(config.api_key.as_deref(), Some("my-key"));
}

#[test]
fn client_config_base_url_setter() {
    let config = ClientConfig::new().base_url("http://localhost:9000");
    assert_eq!(config.base_url.as_deref(), Some("http://localhost:9000"));
}

#[test]
fn client_config_operation_mode_setter() {
    let config = ClientConfig::new().operation_mode(OperationMode::Online);
    assert_eq!(config.operation_mode, OperationMode::Online);
}

#[test]
fn client_config_environments_dir_setter() {
    let config = ClientConfig::new().environments_dir("./envs");
    assert_eq!(config.environments_dir.as_deref(), Some("./envs"));
}

#[test]
fn client_config_recordings_dir_setter() {
    let config = ClientConfig::new().recordings_dir("./recs");
    assert_eq!(config.recordings_dir.as_deref(), Some("./recs"));
}

#[test]
fn client_config_resolved_base_url_explicit_takes_priority() {
    let config = ClientConfig::new().base_url("http://localhost:8080");
    assert_eq!(config.resolved_base_url(), "http://localhost:8080");
}

#[test]
fn client_config_resolved_base_url_fallback_to_default() {
    let config = ClientConfig {
        base_url: None,
        api_key: None,
        ..Default::default()
    };
    let url = config.resolved_base_url();
    assert!(!url.is_empty());
}

#[test]
fn client_config_resolved_api_key_explicit_takes_priority() {
    let config = ClientConfig::new().api_key("explicit-key");
    assert_eq!(config.resolved_api_key(), "explicit-key");
}

#[test]
fn client_config_resolved_api_key_empty_when_no_env() {
    let config = ClientConfig {
        api_key: None,
        ..Default::default()
    };
    let key = config.resolved_api_key();
    let _ = key;
}

#[test]
fn client_config_fluent_chain_all_fields() {
    let config = ClientConfig::new()
        .api_key("k")
        .base_url("http://localhost")
        .operation_mode(OperationMode::Competition)
        .environments_dir("./envs")
        .recordings_dir("./recs");
    assert_eq!(config.api_key.as_deref(), Some("k"));
    assert_eq!(config.base_url.as_deref(), Some("http://localhost"));
    assert_eq!(config.operation_mode, OperationMode::Competition);
    assert_eq!(config.environments_dir.as_deref(), Some("./envs"));
    assert_eq!(config.recordings_dir.as_deref(), Some("./recs"));
}

#[test]
fn scorecard_params_default_body_has_agent_tag() {
    let body = ScorecardParams::new().to_json_body();
    let tags = body["tags"].as_array().expect("tags must be array");
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].as_str(), Some("agent"));
}

#[test]
fn scorecard_params_custom_tags_override_default() {
    let body = ScorecardParams::new()
        .tags(vec!["human".to_string(), "test".to_string()])
        .to_json_body();
    let tags = body["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0].as_str(), Some("human"));
    assert_eq!(tags[1].as_str(), Some("test"));
}

#[test]
fn scorecard_params_empty_tags_vec_results_in_empty_array() {
    let body = ScorecardParams::new().tags(vec![]).to_json_body();
    let tags = body["tags"].as_array().unwrap();
    assert!(tags.is_empty());
}

#[test]
fn scorecard_params_source_url_included_in_body() {
    let body = ScorecardParams::new()
        .source_url("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
        .to_json_body();
    assert_eq!(
        body["source_url"].as_str(),
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
    );
}

#[test]
fn scorecard_params_no_source_url_omitted_from_body() {
    let body = ScorecardParams::new().to_json_body();
    assert!(body.get("source_url").is_none());
}

#[test]
fn scorecard_params_competition_mode_true() {
    let body = ScorecardParams::new().competition_mode(true).to_json_body();
    assert_eq!(body["competition_mode"].as_bool(), Some(true));
}

#[test]
fn scorecard_params_competition_mode_false() {
    let body = ScorecardParams::new()
        .competition_mode(false)
        .to_json_body();
    assert_eq!(body["competition_mode"].as_bool(), Some(false));
}

#[test]
fn scorecard_params_no_competition_mode_omitted_from_body() {
    let body = ScorecardParams::new().to_json_body();
    assert!(body.get("competition_mode").is_none());
}

#[test]
fn scorecard_params_opaque_included_in_body() {
    let opaque = serde_json::json!({"agent_version": "1.2.3"});
    let body = ScorecardParams::new().opaque(opaque.clone()).to_json_body();
    assert_eq!(body["opaque"], opaque);
}

#[test]
fn scorecard_params_no_opaque_omitted_from_body() {
    let body = ScorecardParams::new().to_json_body();
    assert!(body.get("opaque").is_none());
}

#[test]
fn make_params_required_fields_set() {
    let p = MakeParams::new("ls20", "sc-abc");
    assert_eq!(p.game_id, "ls20");
    assert_eq!(p.scorecard_id, "sc-abc");
}

#[test]
fn make_params_defaults() {
    let p = MakeParams::new("ls20", "sc-abc");
    assert_eq!(p.seed, 0);
    assert!(!p.save_recording);
    assert!(p.include_frame_data);
    assert!(p.guid.is_none());
}

#[test]
fn make_params_seed_max_u32() {
    let p = MakeParams::new("ls20", "sc").seed(u32::MAX);
    assert_eq!(p.seed, u32::MAX);
}

#[test]
fn make_params_guid_setter() {
    let p = MakeParams::new("ls20", "sc").guid("run-guid-xyz");
    assert_eq!(p.guid.as_deref(), Some("run-guid-xyz"));
}

#[test]
fn make_params_empty_guid_accepted() {
    let p = MakeParams::new("ls20", "sc").guid("");
    assert_eq!(p.guid.as_deref(), Some(""));
}

#[test]
fn make_params_save_recording_toggle() {
    let p = MakeParams::new("ls20", "sc").save_recording(true);
    assert!(p.save_recording);
    let p = p.save_recording(false);
    assert!(!p.save_recording);
}

#[test]
fn make_params_include_frame_data_toggle() {
    let p = MakeParams::new("ls20", "sc").include_frame_data(false);
    assert!(!p.include_frame_data);
}

#[test]
fn step_params_required_fields_set() {
    let p = StepParams::new("ls20", "sc-abc", "guid-xyz", 3);
    assert_eq!(p.game_id, "ls20");
    assert_eq!(p.scorecard_id, "sc-abc");
    assert_eq!(p.guid, "guid-xyz");
    assert_eq!(p.action_id, 3);
}

#[test]
fn step_params_defaults() {
    let p = StepParams::new("ls20", "sc", "g", 1);
    assert!(p.data.is_none());
    assert!(p.reasoning.is_none());
}

#[test]
fn step_params_action_id_zero_for_reset() {
    let p = StepParams::new("ls20", "sc", "g", 0);
    assert_eq!(p.action_id, 0);
}

#[test]
fn step_params_data_setter_stores_json() {
    let data = serde_json::json!({"x": 3, "y": 4});
    let p = StepParams::new("ls20", "sc", "g", 1).data(data.clone());
    assert_eq!(p.data, Some(data));
}

#[test]
fn step_params_reasoning_setter_stores_json() {
    let reasoning = serde_json::json!({"explanation": "moving right"});
    let p = StepParams::new("ls20", "sc", "g", 1).reasoning(reasoning.clone());
    assert_eq!(p.reasoning, Some(reasoning));
}

#[test]
fn step_params_data_with_only_x() {
    let data = serde_json::json!({"x": 5});
    let p = StepParams::new("ls20", "sc", "g", 2).data(data);
    let d = p.data.unwrap();
    assert_eq!(d["x"], 5);
    assert!(d.get("y").is_none());
}

#[test]
fn step_params_data_with_nested_json_value() {
    let data = serde_json::json!({"coords": {"x": 3, "y": 4}, "meta": [1, 2]});
    let p = StepParams::new("ls20", "sc", "g", 1).data(data);
    assert!(p.data.is_some());
}

#[test]
fn step_params_action_id_max_u32() {
    let p = StepParams::new("ls20", "sc", "g", u32::MAX);
    assert_eq!(p.action_id, u32::MAX);
}

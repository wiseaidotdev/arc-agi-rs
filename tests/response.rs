// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Tests for `arc_agi_rs::response`.

use arc_agi_rs::response::{
    AnonKeyResponse, EnvironmentScore, EnvironmentScorecard, ErrorResponse, ScorecardOpenResponse,
};

#[test]
fn scorecard_open_response_deserialises_card_id() {
    let json = r#"{"card_id":"sc-abc123"}"#;
    let resp: ScorecardOpenResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.card_id, "sc-abc123");
}

#[test]
fn scorecard_open_response_empty_card_id_accepted() {
    let json = r#"{"card_id":""}"#;
    let resp: ScorecardOpenResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.card_id, "");
}

#[test]
fn anon_key_response_deserialises_api_key() {
    let json = r#"{"api_key":"anon-xyz-789"}"#;
    let resp: AnonKeyResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.api_key, "anon-xyz-789");
}

#[test]
fn error_response_with_message() {
    let json = r#"{"error":"SERVER_ERROR","message":"game not found"}"#;
    let resp: ErrorResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.error, "SERVER_ERROR");
    assert_eq!(resp.message, Some("game not found".to_string()));
}

#[test]
fn error_response_without_message_field() {
    let json = r#"{"error":"VALIDATION_ERROR"}"#;
    let resp: ErrorResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.error, "VALIDATION_ERROR");
    assert!(resp.message.is_none());
}

#[test]
fn error_response_null_message_is_none() {
    let json = r#"{"error":"SERVER_ERROR","message":null}"#;
    let resp: ErrorResponse = serde_json::from_str(json).unwrap();
    assert!(resp.message.is_none());
}

#[test]
fn environment_score_default_values() {
    let score = EnvironmentScore::default();
    assert_eq!(score.score, 0.0);
    assert_eq!(score.levels_completed, 0);
    assert_eq!(score.actions, 0);
    assert!(score.id.is_none());
    assert!(score.guid.is_none());
    assert!(score.resets.is_none());
    assert!(score.state.is_none());
    assert!(score.completed.is_none());
    assert!(score.level_scores.is_none());
    assert!(score.level_actions.is_none());
    assert!(score.level_baseline_actions.is_none());
    assert!(score.number_of_levels.is_none());
    assert!(score.number_of_environments.is_none());
    assert!(score.message.is_none());
}

#[test]
fn environment_score_serde_round_trip() {
    let score = EnvironmentScore {
        id: Some("ls20".to_string()),
        score: 87.5,
        levels_completed: 4,
        actions: 140,
        completed: Some(true),
        level_scores: Some(vec![90.0, 85.0, 88.0, 87.0]),
        ..Default::default()
    };
    let json = serde_json::to_string(&score).unwrap();
    let decoded: EnvironmentScore = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, score.id);
    assert!((decoded.score - score.score).abs() < f64::EPSILON);
    assert_eq!(decoded.levels_completed, score.levels_completed);
    assert_eq!(decoded.completed, score.completed);
    assert_eq!(decoded.level_scores, score.level_scores);
}

#[test]
fn environment_score_negative_level_baseline_preserved() {
    let score = EnvironmentScore {
        level_baseline_actions: Some(vec![-1, 10, 20]),
        ..Default::default()
    };
    let json = serde_json::to_string(&score).unwrap();
    let decoded: EnvironmentScore = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.level_baseline_actions, Some(vec![-1, 10, 20]));
}

#[test]
fn environment_scorecard_minimal_deserialises() {
    let json = r#"{
        "card_id": "sc-xyz",
        "score": 0.0,
        "environments": [],
        "tags_scores": []
    }"#;
    let card: EnvironmentScorecard = serde_json::from_str(json).unwrap();
    assert_eq!(card.card_id, "sc-xyz");
    assert!((card.score - 0.0_f64).abs() < f64::EPSILON);
    assert!(card.environments.is_empty());
    assert!(card.tags_scores.is_empty());
}

#[test]
fn environment_scorecard_optional_fields_absent_are_none() {
    let json = r#"{
        "card_id": "sc-abc",
        "score": 55.0,
        "environments": [],
        "tags_scores": []
    }"#;
    let card: EnvironmentScorecard = serde_json::from_str(json).unwrap();
    assert!(card.source_url.is_none());
    assert!(card.tags.is_none());
    assert!(card.opaque.is_none());
    assert!(card.competition_mode.is_none());
    assert!(card.total_environments_completed.is_none());
    assert!(card.total_environments.is_none());
    assert!(card.total_levels_completed.is_none());
    assert!(card.total_levels.is_none());
    assert!(card.total_actions.is_none());
}

#[test]
fn environment_scorecard_competition_mode_true() {
    let json = r#"{
        "card_id": "sc-comp",
        "score": 100.0,
        "environments": [],
        "tags_scores": [],
        "competition_mode": true
    }"#;
    let card: EnvironmentScorecard = serde_json::from_str(json).unwrap();
    assert_eq!(card.competition_mode, Some(true));
}

#[test]
fn environment_scorecard_serde_round_trip_with_optional_fields() {
    let json = r#"{
        "card_id": "sc-full",
        "source_url": "https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent",
        "tags": ["agent", "test"],
        "score": 72.3,
        "environments": [],
        "tags_scores": [],
        "competition_mode": false,
        "total_environments_completed": 3,
        "total_environments": 5,
        "total_levels_completed": 12,
        "total_levels": 15,
        "total_actions": 300
    }"#;
    let card: EnvironmentScorecard = serde_json::from_str(json).unwrap();
    assert_eq!(
        card.source_url.as_deref(),
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
    );
    assert_eq!(
        card.tags.as_deref(),
        Some(&["agent".to_string(), "test".to_string()][..])
    );
    assert_eq!(card.competition_mode, Some(false));
    assert_eq!(card.total_environments_completed, Some(3));
    assert_eq!(card.total_environments, Some(5));
    assert_eq!(card.total_levels_completed, Some(12));
    assert_eq!(card.total_levels, Some(15));
    assert_eq!(card.total_actions, Some(300));
    let serialised = serde_json::to_string(&card).unwrap();
    let decoded: EnvironmentScorecard = serde_json::from_str(&serialised).unwrap();
    assert_eq!(decoded.card_id, "sc-full");
    assert!((decoded.score - 72.3).abs() < 1e-9);
}

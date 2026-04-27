// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Tests for `arc_agi_rs::models`.

use arc_agi_rs::models::{ActionInput, EnvironmentInfo, FrameData, GameState, OperationMode};
use std::str::FromStr;

#[test]
fn env_info_base_id_no_dash_returns_whole_id() {
    let info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        ..Default::default()
    };
    assert_eq!(info.base_id(), "ls20");
}

#[test]
fn env_info_base_id_single_dash_returns_prefix() {
    let info = EnvironmentInfo {
        game_id: "ls20-abc123".to_string(),
        ..Default::default()
    };
    assert_eq!(info.base_id(), "ls20");
}

#[test]
fn env_info_base_id_multiple_dashes_returns_first_segment() {
    let info = EnvironmentInfo {
        game_id: "a-b-c-d".to_string(),
        ..Default::default()
    };
    assert_eq!(info.base_id(), "a");
}

#[test]
fn env_info_base_id_empty_string() {
    let info = EnvironmentInfo {
        game_id: String::new(),
        ..Default::default()
    };
    assert_eq!(info.base_id(), "");
}

#[test]
fn env_info_version_without_dash_is_none() {
    let info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        ..Default::default()
    };
    assert_eq!(info.version(), None);
}

#[test]
fn env_info_version_single_dash() {
    let info = EnvironmentInfo {
        game_id: "ls20-abc123".to_string(),
        ..Default::default()
    };
    assert_eq!(info.version(), Some("abc123"));
}

#[test]
fn env_info_version_multiple_dashes_returns_remainder() {
    let info = EnvironmentInfo {
        game_id: "game-a-b-c".to_string(),
        ..Default::default()
    };
    assert_eq!(info.version(), Some("a-b-c"));
}

#[test]
fn env_info_effective_fps_defaults_to_5() {
    let info = EnvironmentInfo::default();
    assert_eq!(info.effective_fps(), 5);
}

#[test]
fn env_info_effective_fps_uses_explicit_value() {
    let info = EnvironmentInfo {
        default_fps: Some(30),
        ..Default::default()
    };
    assert_eq!(info.effective_fps(), 30);
}

#[test]
fn env_info_effective_fps_zero_is_preserved() {
    let info = EnvironmentInfo {
        default_fps: Some(0),
        ..Default::default()
    };
    assert_eq!(info.effective_fps(), 0);
}

#[test]
fn env_info_serde_round_trip_minimal() {
    let original = EnvironmentInfo {
        game_id: "bt11".to_string(),
        ..Default::default()
    };
    let json = serde_json::to_string(&original).unwrap();
    let decoded: EnvironmentInfo = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.game_id, original.game_id);
}

#[test]
fn env_info_local_dir_not_serialised() {
    let info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        local_dir: Some("/home/user/envs/ls20".to_string()),
        ..Default::default()
    };
    let json = serde_json::to_string(&info).unwrap();
    assert!(
        !json.contains("local_dir"),
        "local_dir should not be serialised"
    );
}

#[test]
fn env_info_private_tags_not_serialised() {
    let info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        private_tags: Some(vec!["secret".to_string()]),
        ..Default::default()
    };
    let json = serde_json::to_string(&info).unwrap();
    assert!(
        !json.contains("private_tags"),
        "private_tags should not be serialised"
    );
    assert!(!json.contains("secret"));
}

#[test]
fn env_info_deserialise_ignores_extra_fields() {
    let json = r#"{"game_id":"ls20","extra_field":42}"#;
    let info: EnvironmentInfo = serde_json::from_str(json).unwrap();
    assert_eq!(info.game_id, "ls20");
}

#[test]
fn operation_mode_as_str_all_variants() {
    assert_eq!(OperationMode::Normal.as_str(), "normal");
    assert_eq!(OperationMode::Online.as_str(), "online");
    assert_eq!(OperationMode::Offline.as_str(), "offline");
    assert_eq!(OperationMode::Competition.as_str(), "competition");
}

#[test]
fn operation_mode_from_str_lowercase() {
    assert_eq!(OperationMode::from_str("normal"), Ok(OperationMode::Normal));
    assert_eq!(OperationMode::from_str("online"), Ok(OperationMode::Online));
    assert_eq!(
        OperationMode::from_str("offline"),
        Ok(OperationMode::Offline)
    );
    assert_eq!(
        OperationMode::from_str("competition"),
        Ok(OperationMode::Competition)
    );
}

#[test]
fn operation_mode_from_str_uppercase_normalised() {
    assert_eq!(OperationMode::from_str("ONLINE"), Ok(OperationMode::Online));
    assert_eq!(
        OperationMode::from_str("OFFLINE"),
        Ok(OperationMode::Offline)
    );
}

#[test]
fn operation_mode_from_str_mixed_case_normalised() {
    assert_eq!(
        OperationMode::from_str("Competition"),
        Ok(OperationMode::Competition)
    );
}

#[test]
fn operation_mode_from_str_with_whitespace_normalised() {
    assert_eq!(
        OperationMode::from_str("  online  "),
        Ok(OperationMode::Online)
    );
}

#[test]
fn operation_mode_from_str_unknown_returns_none() {
    assert_eq!(OperationMode::from_str("unknown"), Err(()));
    assert_eq!(OperationMode::from_str(""), Err(()));
    assert_eq!(OperationMode::from_str("   "), Err(()));
}

#[test]
fn operation_mode_round_trips() {
    for mode in [
        OperationMode::Normal,
        OperationMode::Online,
        OperationMode::Offline,
        OperationMode::Competition,
    ] {
        let parsed = OperationMode::from_str(mode.as_str());
        assert_eq!(parsed, Ok(mode.clone()), "round-trip failed for {mode}");
    }
}

#[test]
fn operation_mode_default_is_normal() {
    assert_eq!(OperationMode::default(), OperationMode::Normal);
}

#[test]
fn game_state_as_str_all_variants() {
    assert_eq!(GameState::NotPlayed.as_str(), "NOT_PLAYED");
    assert_eq!(GameState::NotFinished.as_str(), "NOT_FINISHED");
    assert_eq!(GameState::Win.as_str(), "WIN");
    assert_eq!(GameState::GameOver.as_str(), "GAME_OVER");
}

#[test]
fn game_state_from_str_known_variants() {
    assert_eq!(GameState::from_str("NOT_PLAYED"), Ok(GameState::NotPlayed));
    assert_eq!(
        GameState::from_str("NOT_FINISHED"),
        Ok(GameState::NotFinished)
    );
    assert_eq!(GameState::from_str("WIN"), Ok(GameState::Win));
    assert_eq!(GameState::from_str("GAME_OVER"), Ok(GameState::GameOver));
}

#[test]
fn game_state_from_str_lowercase_returns_none() {
    assert_eq!(GameState::from_str("win"), Err(()));
    assert_eq!(GameState::from_str("game_over"), Err(()));
}

#[test]
fn game_state_from_str_empty_returns_none() {
    assert_eq!(GameState::from_str(""), Err(()));
}

#[test]
fn game_state_round_trips() {
    for state in [
        GameState::NotPlayed,
        GameState::NotFinished,
        GameState::Win,
        GameState::GameOver,
    ] {
        let parsed = GameState::from_str(state.as_str());
        assert_eq!(parsed, Ok(state.clone()), "round-trip failed for {state}");
    }
}

#[test]
fn game_state_serde_round_trip() {
    for state in [
        GameState::Win,
        GameState::GameOver,
        GameState::NotFinished,
        GameState::NotPlayed,
    ] {
        let json = serde_json::to_string(&state).unwrap();
        let decoded: GameState = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, state);
    }
}

#[test]
fn game_state_default_is_not_played() {
    assert_eq!(GameState::default(), GameState::NotPlayed);
}

#[test]
fn frame_data_default_is_empty() {
    let frame = FrameData::default();
    assert!(frame.is_empty());
}

#[test]
fn frame_data_not_empty_when_state_is_not_played_but_has_frame() {
    let frame = FrameData {
        frame: vec![serde_json::json!([[1, 2, 3]])],
        state: GameState::NotPlayed,
        ..Default::default()
    };
    assert!(
        !frame.is_empty(),
        "frame with data but NotPlayed state should not be 'empty'"
    );
}

#[test]
fn frame_data_not_empty_when_state_is_not_finished() {
    let frame = FrameData {
        state: GameState::NotFinished,
        ..Default::default()
    };
    assert!(!frame.is_empty());
}

#[test]
fn frame_data_deserialise_minimal() {
    let json = r#"{
        "game_id":"ls20","guid":"g1","frame":[],
        "state":"NOT_FINISHED","levels_completed":0,
        "win_levels":3,"available_actions":[0,1,2]
    }"#;
    let frame: FrameData = serde_json::from_str(json).unwrap();
    assert_eq!(frame.game_id, "ls20");
    assert_eq!(frame.guid, Some("g1".to_string()));
    assert_eq!(frame.win_levels, 3);
    assert_eq!(frame.available_actions.len(), 3);
}

#[test]
fn frame_data_full_reset_defaults_false() {
    let json = r#"{
        "game_id":"ls20","frame":[],"state":"NOT_PLAYED",
        "levels_completed":0,"win_levels":0,"available_actions":[]
    }"#;
    let frame: FrameData = serde_json::from_str(json).unwrap();
    assert!(!frame.full_reset);
}

#[test]
fn frame_data_win_state_deserialises() {
    let json = r#"{
        "game_id":"ls20","frame":[],"state":"WIN",
        "levels_completed":5,"win_levels":5,"available_actions":[]
    }"#;
    let frame: FrameData = serde_json::from_str(json).unwrap();
    assert_eq!(frame.state, GameState::Win);
}

#[test]
fn action_input_serde_round_trip() {
    let action = ActionInput {
        id: 3,
        data: Some(serde_json::json!({"x": 1, "y": 2})),
        reasoning: None,
    };
    let json = serde_json::to_string(&action).unwrap();
    let decoded: ActionInput = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, 3);
    assert_eq!(decoded.data, action.data);
}

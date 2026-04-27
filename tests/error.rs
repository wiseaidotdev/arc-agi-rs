// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Tests for `arc_agi_rs::error`.

use arc_agi_rs::error::{ApiError, ArcAgiError};
use std::str::FromStr;

#[test]
fn api_error_as_str_validation() {
    assert_eq!(ApiError::ValidationError.as_str(), "VALIDATION_ERROR");
}

#[test]
fn api_error_as_str_game_not_available() {
    assert_eq!(
        ApiError::GameNotAvailable.as_str(),
        "GAME_NOT_AVAILABLE_ERROR"
    );
}

#[test]
fn api_error_as_str_server_error() {
    assert_eq!(ApiError::ServerError.as_str(), "SERVER_ERROR");
}

#[test]
fn api_error_as_str_game_not_started() {
    assert_eq!(ApiError::GameNotStarted.as_str(), "GAME_NOT_STARTED_ERROR");
}

#[test]
fn api_error_from_str_all_known_variants() {
    let pairs = [
        ("VALIDATION_ERROR", ApiError::ValidationError),
        ("GAME_NOT_AVAILABLE_ERROR", ApiError::GameNotAvailable),
        ("SERVER_ERROR", ApiError::ServerError),
        ("GAME_NOT_STARTED_ERROR", ApiError::GameNotStarted),
    ];
    for (s, expected) in pairs {
        assert_eq!(ApiError::from_str(s), Ok(expected), "failed for: {s}");
    }
}

#[test]
fn api_error_from_str_empty_string_returns_none() {
    assert_eq!(ApiError::from_str(""), Err(()));
}

#[test]
fn api_error_from_str_unknown_code_returns_none() {
    assert_eq!(ApiError::from_str("SOME_UNKNOWN_CODE"), Err(()));
}

#[test]
fn api_error_from_str_lowercase_returns_none() {
    assert_eq!(ApiError::from_str("server_error"), Err(()));
}

#[test]
fn api_error_from_str_mixed_case_returns_none() {
    assert_eq!(ApiError::from_str("Server_Error"), Err(()));
}

#[test]
fn api_error_display_matches_as_str() {
    let variants = [
        ApiError::ValidationError,
        ApiError::GameNotAvailable,
        ApiError::ServerError,
        ApiError::GameNotStarted,
    ];
    for v in &variants {
        assert_eq!(format!("{v}"), v.as_str());
    }
}

#[test]
fn api_error_round_trips_through_str() {
    let variants = [
        ApiError::ValidationError,
        ApiError::GameNotAvailable,
        ApiError::ServerError,
        ApiError::GameNotStarted,
    ];
    for v in &variants {
        let parsed = ApiError::from_str(v.as_str());
        assert_eq!(parsed.as_ref(), Ok(v), "round-trip failed for {:?}", v);
    }
}

#[test]
fn arc_agi_error_new_message_round_trip() {
    let err = ArcAgiError::new("something went wrong");
    assert!(err.to_string().contains("something went wrong"));
}

#[test]
fn arc_agi_error_from_anyhow_preserves_message() {
    let inner = anyhow::anyhow!("inner cause");
    let err = ArcAgiError::from(inner);
    assert!(err.to_string().contains("inner cause"));
}

#[test]
fn arc_agi_error_from_serde_json_invalid_utf8() {
    let bad: Result<serde_json::Value, _> = serde_json::from_str("{invalid}");
    let serde_err = bad.unwrap_err();
    let err = ArcAgiError::from(serde_err);
    let msg = err.to_string();
    assert!(!msg.is_empty());
}

#[test]
fn arc_agi_error_display_is_non_empty() {
    let err = ArcAgiError::new("x");
    assert!(!err.to_string().is_empty());
}

#[test]
fn arc_agi_error_debug_is_non_empty() {
    let err = ArcAgiError::new("debug test");
    assert!(!format!("{:?}", err).is_empty());
}

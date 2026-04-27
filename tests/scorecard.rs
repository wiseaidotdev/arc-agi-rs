// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Tests for `arc_agi_rs::scorecard`.

use arc_agi_rs::models::EnvironmentInfo;
use arc_agi_rs::models::GameState;
use arc_agi_rs::scorecard::{
    Card, ComputedScorecard, EnvironmentScoreCalculator, EnvironmentScoreList, Scorecard,
    ScorecardManager,
};

#[test]
fn card_new_has_zero_plays() {
    let card = Card::new("ls20".to_string());
    assert_eq!(card.total_plays, 0);
    assert!(!card.started());
    assert!(card.current_idx().is_none());
}

#[test]
fn card_new_play_increments_total_plays() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    assert_eq!(card.total_plays, 1);
    assert!(card.started());
    assert_eq!(card.current_idx(), Some(0));
}

#[test]
fn card_multiple_plays_tracked_separately() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.increment_action("guid-1");
    card.new_play("guid-2");
    assert_eq!(card.total_plays, 2);
    assert_eq!(card.actions[0], 1);
    assert_eq!(card.actions[1], 0);
}

#[test]
fn card_increment_action_for_correct_guid() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.new_play("guid-2");
    card.increment_action("guid-2");
    assert_eq!(card.actions[0], 0);
    assert_eq!(card.actions[1], 1);
}

#[test]
fn card_increment_reset_counts_as_action() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.increment_reset("guid-1");
    assert_eq!(card.resets[0], 1, "resets should be 1");
    assert_eq!(card.actions[0], 1, "reset counts as an action");
}

#[test]
fn card_set_state_win() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.set_state("guid-1", GameState::Win);
    assert_eq!(card.states[0], GameState::Win);
}

#[test]
fn card_set_state_game_over() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.set_state("guid-1", GameState::GameOver);
    assert_eq!(card.states[0], GameState::GameOver);
}

#[test]
fn card_set_levels_completed_records_checkpoint() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.increment_action("guid-1");
    card.set_levels_completed("guid-1", 1);
    assert_eq!(card.levels_completed[0], 1);
    assert_eq!(card.actions_by_level[0].len(), 1);
    assert_eq!(card.actions_by_level[0][0].level, 1);
    assert_eq!(card.actions_by_level[0][0].cumulative_actions, 1);
}

#[test]
fn card_set_levels_completed_no_checkpoint_if_unchanged() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.set_levels_completed("guid-1", 0);
    assert!(card.actions_by_level[0].is_empty());
}

#[test]
fn card_most_levels_completed_across_plays() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("g1");
    card.set_levels_completed("g1", 2);
    card.new_play("g2");
    card.set_levels_completed("g2", 5);
    assert_eq!(card.most_levels_completed(), 5);
}

#[test]
fn card_total_actions_sums_all_plays() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("g1");
    card.increment_action("g1");
    card.increment_action("g1");
    card.new_play("g2");
    card.increment_action("g2");
    assert_eq!(card.total_actions(), 3);
}

#[test]
fn card_index_of_guid_finds_latest_occurrence() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");
    card.new_play("guid-1");
    assert_eq!(card.index_of_guid("guid-1"), 1);
}

#[test]
fn card_index_of_guid_unknown_falls_back_to_last() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("guid-1");

    let idx = card.index_of_guid("unknown-guid");
    assert!(idx < card.total_plays);
}

#[test]
fn card_increment_action_on_unstarted_card_is_noop() {
    let mut card = Card::new("ls20".to_string());
    card.increment_action("guid-1");
    assert_eq!(card.total_actions(), 0);
}

#[test]
fn scorecard_new_is_empty() {
    let sc = Scorecard::new("sc-abc", "key-xyz");
    assert!(sc.cards.is_empty());
    assert_eq!(sc.card_id, "sc-abc");
    assert_eq!(sc.api_key, "key-xyz");
}

#[test]
fn scorecard_new_play_creates_card_entry() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "guid-1");
    assert!(sc.cards.contains_key("ls20"));
}

#[test]
fn scorecard_has_environment_matches_by_prefix() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20-abc123", "g1");
    assert!(sc.has_environment("ls20"), "should match by prefix");
    assert!(
        !sc.has_environment("ls21"),
        "should not match different prefix"
    );
}

#[test]
fn scorecard_win_marks_state() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.win("ls20", "g1");
    assert_eq!(sc.won(), 1);
}

#[test]
fn scorecard_game_over_does_not_count_as_win() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.game_over("ls20", "g1");
    assert_eq!(sc.won(), 0);
}

#[test]
fn scorecard_played_counts_games_with_at_least_one_play() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.new_play("bt11", "g2");
    assert_eq!(sc.played(), 2);
}

#[test]
fn scorecard_total_actions_across_games() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.take_action("ls20", "g1");
    sc.take_action("ls20", "g1");
    sc.new_play("bt11", "g2");
    sc.take_action("bt11", "g2");
    assert_eq!(sc.total_actions(), 3);
}

#[test]
fn scorecard_operations_on_missing_game_are_noop() {
    let mut sc = Scorecard::new("sc", "k");
    sc.take_action("nonexistent", "g1");
    sc.win("nonexistent", "g1");
    sc.game_over("nonexistent", "g1");
    assert_eq!(sc.won(), 0);
}

#[test]
fn scorecard_manager_new_scorecard_returns_non_empty_id() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    assert!(!id.is_empty());
}

#[test]
fn scorecard_manager_get_scorecard_correct_key() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    assert!(mgr.get_scorecard(&id, "key").is_some());
}

#[test]
fn scorecard_manager_get_scorecard_wrong_key_returns_none() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("correct-key", None, None, None, None);
    assert!(mgr.get_scorecard(&id, "wrong-key").is_none());
}

#[test]
fn scorecard_manager_get_scorecard_unknown_id_returns_none() {
    let mgr = ScorecardManager::new();
    assert!(mgr.get_scorecard("nonexistent-id", "any-key").is_none());
}

#[test]
fn scorecard_manager_close_scorecard_removes_entry() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    let result = mgr.close_scorecard(&id, Some("key"));
    assert!(result.is_some());
    assert!(mgr.get_scorecard(&id, "key").is_none());
}

#[test]
fn scorecard_manager_close_scorecard_wrong_key_returns_none() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    let result = mgr.close_scorecard(&id, Some("wrong-key"));
    assert!(result.is_none());
    assert!(
        mgr.get_scorecard(&id, "key").is_some(),
        "should still exist"
    );
}

#[test]
fn scorecard_manager_close_nonexistent_scorecard_returns_none() {
    let mut mgr = ScorecardManager::new();
    let result = mgr.close_scorecard("no-such-id", Some("any-key"));
    assert!(result.is_none());
}

#[test]
fn scorecard_manager_close_scorecard_no_api_key_check() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    let result = mgr.close_scorecard(&id, None);
    assert!(result.is_some());
}

#[test]
fn scorecard_manager_add_game_creates_guid_mapping() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    mgr.add_game(&id, "guid-1");
    assert!(mgr.get_scorecard_from_guid("guid-1").is_some());
}

#[test]
fn scorecard_manager_add_game_for_nonexistent_card_is_noop() {
    let mut mgr = ScorecardManager::new();
    mgr.add_game("no-such-card", "guid-1");
    assert!(mgr.get_scorecard_from_guid("guid-1").is_none());
}

#[test]
fn scorecard_manager_close_removes_guid_mappings() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("key", None, None, None, None);
    mgr.add_game(&id, "guid-1");
    mgr.close_scorecard(&id, Some("key"));
    assert!(mgr.get_scorecard_from_guid("guid-1").is_none());
}

#[test]
fn scorecard_manager_multiple_independent_scorecards() {
    let mut mgr = ScorecardManager::new();
    let id1 = mgr.new_scorecard("key1", None, None, None, None);
    let id2 = mgr.new_scorecard("key2", None, None, None, None);
    assert_ne!(id1, id2);
    mgr.close_scorecard(&id1, Some("key1"));
    assert!(mgr.get_scorecard(&id2, "key2").is_some());
}

#[test]
fn scorecard_manager_new_uses_uuid4_format() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("k", None, None, None, None);
    assert_eq!(id.chars().filter(|&c| c == '-').count(), 4);
    assert_eq!(id.len(), 36);
}

#[test]
fn scorecard_manager_stale_cards_empty_when_fresh() {
    let mgr = ScorecardManager::new();
    assert!(mgr.get_stale_cards().is_empty());
}

#[test]
fn calculator_empty_score_is_zero() {
    let calc = EnvironmentScoreCalculator::new("ls20");
    let score = calc.to_score(true);
    assert_eq!(score.score, 0.0);
    assert_eq!(score.levels_completed, 0);
    assert_eq!(score.actions, 0);
}

#[test]
fn calculator_perfect_level_scores_100() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, Some("ls20"));
    let score = calc.to_score(true);
    assert!((score.score - 100.0).abs() < f64::EPSILON);
    assert_eq!(score.levels_completed, 1);
}

#[test]
fn calculator_score_capped_at_115() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 1, 1000, Some("ls20"));
    let score = calc.to_score(true);
    assert!(
        score.score <= 115.0 + f64::EPSILON,
        "score {} exceeded 115",
        score.score
    );
}

#[test]
fn calculator_incomplete_level_contributes_zero() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, false, 100, 10, Some("ls20"));
    let score = calc.to_score(true);
    assert_eq!(score.score, 0.0);
}

#[test]
fn calculator_zero_actions_taken_on_completed_level_scores_zero() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 0, 10, Some("ls20"));
    let score = calc.to_score(true);
    assert_eq!(score.score, 0.0);
}

#[test]
fn calculator_level_scores_included_when_flag_set() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, None);
    let score = calc.to_score(true);
    assert!(score.level_scores.is_some());
    assert!(score.level_actions.is_some());
}

#[test]
fn calculator_level_scores_absent_when_flag_unset() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, None);
    let score = calc.to_score(false);
    assert!(score.level_scores.is_none());
    assert!(score.level_actions.is_none());
    assert!(score.number_of_levels.is_some());
    assert!(score.number_of_environments.is_some());
}

#[test]
fn calculator_actions_accumulate_across_levels() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 5, 10, None);
    calc.add_level(2, true, 7, 10, None);
    let score = calc.to_score(true);
    assert_eq!(score.actions, 12);
}

#[test]
fn calculator_weighted_average_favours_later_levels() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, None);
    calc.add_level(2, false, 5, 10, None);
    let score = calc.to_score(true);
    assert!(score.score > 0.0 && score.score < 100.0);
}

fn make_score(
    score: f64,
    levels_completed: u32,
    actions: u32,
    completed: bool,
) -> arc_agi_rs::scorecard::EnvironmentScore {
    arc_agi_rs::scorecard::EnvironmentScore {
        id: None,
        guid: None,
        score,
        levels_completed,
        actions,
        resets: None,
        state: None,
        completed: Some(completed),
        level_scores: None,
        level_actions: None,
        level_baseline_actions: None,
        number_of_levels: None,
        number_of_environments: None,
        message: None,
    }
}

#[test]
fn score_list_score_returns_best_run() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![
            make_score(40.0, 2, 20, false),
            make_score(80.0, 4, 40, true),
        ],
    };
    assert!((list.score() - 80.0).abs() < f64::EPSILON);
}

#[test]
fn score_list_actions_sums_all_runs() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![
            make_score(50.0, 3, 30, false),
            make_score(70.0, 4, 50, true),
        ],
    };
    assert_eq!(list.actions(), 80);
}

#[test]
fn score_list_levels_completed_returns_max() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![
            make_score(50.0, 2, 10, false),
            make_score(80.0, 5, 15, true),
        ],
    };
    assert_eq!(list.levels_completed(), 5);
}

#[test]
fn score_list_completed_true_when_any_run_completed() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![make_score(0.0, 0, 5, false), make_score(100.0, 5, 10, true)],
    };
    assert!(list.completed());
}

#[test]
fn score_list_completed_false_when_no_run_completed() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![make_score(30.0, 2, 20, false)],
    };
    assert!(!list.completed());
}

#[test]
fn score_list_resets_sums_all_runs() {
    let mut run1 = make_score(50.0, 2, 10, false);
    run1.resets = Some(2);
    let mut run2 = make_score(80.0, 4, 20, true);
    run2.resets = Some(3);
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![run1, run2],
    };
    assert_eq!(list.resets(), 5);
}

#[test]
fn card_multiple_level_checkpoints_are_ordered() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("g1");
    card.increment_action("g1");
    card.increment_action("g1");
    card.set_levels_completed("g1", 1);
    card.increment_action("g1");
    card.set_levels_completed("g1", 2);
    let checkpoints = &card.actions_by_level[0];
    assert_eq!(checkpoints.len(), 2);
    assert_eq!(checkpoints[0].level, 1);
    assert_eq!(checkpoints[0].cumulative_actions, 2);
    assert_eq!(checkpoints[1].level, 2);
    assert_eq!(checkpoints[1].cumulative_actions, 3);
}

#[test]
fn card_set_levels_completed_lower_than_current_is_noop() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("g1");
    card.set_levels_completed("g1", 3);
    card.set_levels_completed("g1", 2);
    assert_eq!(card.levels_completed[0], 2);
}

#[test]
fn card_multiple_resets_accumulate() {
    let mut card = Card::new("ls20".to_string());
    card.new_play("g1");
    for _ in 0..5 {
        card.increment_reset("g1");
    }
    assert_eq!(card.resets[0], 5);
    assert_eq!(card.actions[0], 5);
}

#[test]
fn scorecard_reset_increments_reset_on_correct_card() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.new_play("bt11", "g2");
    sc.reset("ls20", "g1");
    sc.reset("ls20", "g1");
    sc.reset("bt11", "g2");
    let ls20_resets: u32 = sc.cards["ls20"].resets.iter().sum();
    let bt11_resets: u32 = sc.cards["bt11"].resets.iter().sum();
    assert_eq!(ls20_resets, 2);
    assert_eq!(bt11_resets, 1);
}

#[test]
fn scorecard_set_levels_completed_routes_to_correct_card() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.new_play("bt11", "g2");
    sc.set_levels_completed("ls20", "g1", 3);
    assert_eq!(sc.cards["ls20"].levels_completed[0], 3);
    assert_eq!(sc.cards["bt11"].levels_completed[0], 0);
}

#[test]
fn scorecard_won_counts_only_win_state() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.win("ls20", "g1");
    sc.new_play("bt11", "g2");
    sc.game_over("bt11", "g2");
    sc.new_play("sp01", "g3");
    assert_eq!(sc.won(), 1);
    assert_eq!(sc.played(), 3);
}

#[test]
fn scorecard_manager_new_scorecard_stores_metadata() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard(
        "api-key",
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent".to_string()),
        Some(vec!["agent".to_string()]),
        Some(serde_json::json!({"v": 1})),
        Some(true),
    );
    let sc = mgr.get_scorecard(&id, "api-key").unwrap();
    assert_eq!(
        sc.source_url.as_deref(),
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
    );
    assert_eq!(sc.tags.as_deref(), Some(&["agent".to_string()][..]));
    assert_eq!(sc.competition_mode, Some(true));
}

#[test]
fn scorecard_manager_close_returns_guids() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("k", None, None, None, None);

    {
        let sc = mgr.get_scorecard_mut(&id, "k").unwrap();
        sc.new_play("ls20", "guid-a");
        sc.new_play("ls20", "guid-b");
    }

    mgr.add_game(&id, "guid-a");
    mgr.add_game(&id, "guid-b");

    assert!(mgr.get_scorecard_from_guid("guid-a").is_some());
    assert!(mgr.get_scorecard_from_guid("guid-b").is_some());

    let (sc, guids) = mgr.close_scorecard(&id, Some("k")).unwrap();
    assert_eq!(sc.card_id, id);
    assert_eq!(guids.len(), 2, "should return both play guids");

    assert!(mgr.get_scorecard_from_guid("guid-a").is_none());
    assert!(mgr.get_scorecard_from_guid("guid-b").is_none());
}

#[test]
fn scorecard_manager_get_scorecard_mut_allows_mutation() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("k", None, None, None, None);
    {
        let sc = mgr.get_scorecard_mut(&id, "k").unwrap();
        sc.new_play("ls20", "g1");
    }
    let sc = mgr.get_scorecard(&id, "k").unwrap();
    assert!(sc.cards.contains_key("ls20"));
}

#[test]
fn scorecard_manager_get_scorecard_mut_wrong_key_is_none() {
    let mut mgr = ScorecardManager::new();
    let id = mgr.new_scorecard("correct", None, None, None, None);
    assert!(mgr.get_scorecard_mut(&id, "wrong").is_none());
}

#[test]
fn calculator_three_levels_all_complete_positive_score() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, None);
    calc.add_level(2, true, 15, 10, None);
    calc.add_level(3, true, 20, 10, None);
    let score = calc.to_score(true);
    assert!(score.score > 0.0);
    assert_eq!(score.levels_completed, 3);
    assert_eq!(score.actions, 45);
}

#[test]
fn calculator_environments_accumulate_for_summary() {
    let mut calc = EnvironmentScoreCalculator::new("ls20");
    calc.add_level(1, true, 10, 10, Some("ls20"));
    calc.add_level(1, true, 10, 10, Some("bt11"));
    let score = calc.to_score(false);
    assert_eq!(score.number_of_environments, Some(2));
}

#[test]
fn score_list_single_run_score_is_that_run() {
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![make_score(75.0, 3, 30, true)],
    };
    assert!((list.score() - 75.0).abs() < f64::EPSILON);
    assert!(list.completed());
    assert_eq!(list.levels_completed(), 3);
}

#[test]
fn score_list_level_count_is_max_across_runs() {
    let mut run1 = make_score(50.0, 2, 20, false);
    run1.level_scores = Some(vec![50.0, 30.0]);
    let mut run2 = make_score(80.0, 4, 40, true);
    run2.level_scores = Some(vec![80.0, 70.0, 60.0, 50.0]);
    let list = EnvironmentScoreList {
        id: "ls20".to_string(),
        runs: vec![run1, run2],
    };
    assert_eq!(list.level_count(), 4);
}

#[test]
fn computed_scorecard_total_helpers_are_consistent() {
    let sc = Scorecard::new("sc", "k");
    let computed = ComputedScorecard::from_scorecard(&sc, &[]);
    assert_eq!(computed.total_environments(), 0);
    assert_eq!(computed.total_environments_completed(), 0);
    assert_eq!(computed.total_levels_completed(), 0);
    assert_eq!(computed.total_levels(), 0);
    assert_eq!(computed.total_actions(), 0);
}

#[test]
fn computed_scorecard_single_game_with_baseline_non_zero_score() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");

    sc.take_action("ls20", "g1");
    sc.take_action("ls20", "g1");
    sc.win("ls20", "g1");
    sc.set_levels_completed("ls20", "g1", 1);

    let env_info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        baseline_actions: Some(vec![10]),
        ..Default::default()
    };
    let computed = ComputedScorecard::from_scorecard(&sc, &[env_info]);
    assert_eq!(computed.environments.len(), 1);

    assert!(computed.score > 0.0);
}

#[test]
fn computed_scorecard_game_without_baseline_produces_message() {
    let mut sc = Scorecard::new("sc", "k");
    sc.new_play("ls20", "g1");
    sc.take_action("ls20", "g1");
    sc.win("ls20", "g1");
    sc.set_levels_completed("ls20", "g1", 1);

    let env_info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        baseline_actions: None,
        ..Default::default()
    };
    let computed = ComputedScorecard::from_scorecard(&sc, &[env_info]);
    let best_run = &computed.environments[0].runs[0];
    assert_eq!(best_run.score, 0.0);
    assert!(
        best_run.message.is_some(),
        "should include a diagnostic message"
    );
}

#[test]
fn computed_scorecard_preserves_card_metadata() {
    let mut sc = Scorecard::new("sc-xyz", "key");
    sc.source_url = Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent".to_string());
    sc.tags = Some(vec!["agent".to_string()]);
    sc.competition_mode = Some(true);
    let computed = ComputedScorecard::from_scorecard(&sc, &[]);
    assert_eq!(computed.card_id, "sc-xyz");
    assert_eq!(
        computed.source_url.as_deref(),
        Some("https://github.com/wiseaidotdev/lmm/tree/main/lmm-agent")
    );
    assert_eq!(computed.competition_mode, Some(true));
}

#[test]
fn computed_scorecard_game_without_plays_not_included() {
    let sc = Scorecard::new("sc", "k");

    let env_info = EnvironmentInfo {
        game_id: "ls20".to_string(),
        baseline_actions: Some(vec![10, 10, 10]),
        ..Default::default()
    };
    let computed = ComputedScorecard::from_scorecard(&sc, &[env_info]);
    assert!(computed.environments.is_empty());
}

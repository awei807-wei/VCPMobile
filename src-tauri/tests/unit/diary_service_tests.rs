//! Unit tests for the diary remote service.
//!
//! Reached through `#[path]` from `src-tauri/src/vcp_modules/diary/diary_service.rs`,
//! so `super::*` exposes every private helper of that module.

use super::*;

#[test]
fn path_segment_accepts_plain_values() {
    assert!(validate_path_segment("默认文件夹", "文件夹").is_ok());
    assert!(validate_path_segment("2026-12-01.md", "文件名").is_ok());
}

#[test]
fn path_segment_rejects_traversal_and_separators() {
    for value in ["", ".", "..", "a/b", "a\\b", "C:", "line\nbreak"] {
        assert!(
            validate_path_segment(value, "文件夹").is_err(),
            "expected rejection for {value:?}"
        );
    }
}

#[test]
fn hash_must_be_sha256_hex() {
    assert!(validate_hash(&"a".repeat(64)).is_ok());
    assert!(validate_hash(&"0123456789abcdef".repeat(4)).is_ok());
    assert!(validate_hash(&"a".repeat(63)).is_err());
    assert!(validate_hash(&"a".repeat(65)).is_err());
    assert!(validate_hash(&"g".repeat(64)).is_err());
}

#[test]
fn search_term_is_trimmed_and_bounded() {
    assert!(validate_search_term("   ").is_err());
    assert!(validate_search_term("日记").is_ok());
    assert!(validate_search_term(&"字".repeat(MAX_SEARCH_TERM_CHARS)).is_ok());
    assert!(validate_search_term(&"字".repeat(MAX_SEARCH_TERM_CHARS + 1)).is_err());
}

#[test]
fn content_hash_is_stable_and_sensitive() {
    let hash = content_hash("hello");
    assert_eq!(hash.len(), 64);
    assert_eq!(hash, content_hash("hello"));
    assert_ne!(hash, content_hash("hello "));
}

#[test]
fn body_budget_is_enforced_while_reading() {
    assert_eq!(checked_body_size(0, 10, 10).expect("within budget"), 10);
    assert!(checked_body_size(5, 6, 10).is_err());
    assert!(checked_body_size(usize::MAX, 1, usize::MAX).is_err());
}

#[test]
fn tool_escape_markers_are_rewritten_and_reserved_markers_rejected() {
    assert_eq!(
        escape_tool_value(TOOL_REQUEST_START).expect("rewrites start marker"),
        TOOL_REQUEST_START_ESCAPE
    );
    assert_eq!(
        escape_tool_value(TOOL_REQUEST_END).expect("rewrites end marker"),
        TOOL_REQUEST_END_ESCAPE
    );
    assert!(escape_tool_value(TOOL_REQUEST_START_ESCAPE).is_err());
    assert!(escape_tool_value("「始escape」").is_err());
}

#[test]
fn ambiguous_mutations_are_flagged() {
    assert!(mutation_outcome_may_be_ambiguous(DiaryErrorCode::Timeout));
    assert!(mutation_outcome_may_be_ambiguous(
        DiaryErrorCode::ServerError
    ));
    assert!(!mutation_outcome_may_be_ambiguous(
        DiaryErrorCode::InvalidRequest
    ));
    assert!(!mutation_outcome_may_be_ambiguous(
        DiaryErrorCode::Cancelled
    ));
}

#[test]
fn semantic_score_parses_percentage() {
    let half = parse_semantic_score("[1] 相关性: 75.5%").expect("half score");
    assert!((half - 0.755).abs() < 1e-9);
    assert_eq!(parse_semantic_score("[1] 相关性：100%"), Some(1.0));
    assert_eq!(parse_semantic_score("无分数"), None);
}

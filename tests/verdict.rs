use ai_triage::prompt::DEFAULT_MODEL;
use ai_triage::verdict::{Usage, Verdict};
use serde_json::json;

fn answer(findings: serde_json::Value) -> serde_json::Value {
    answer_with_failures(findings, json!([]))
}

fn answer_with_failures(
    findings: serde_json::Value,
    failures: serde_json::Value,
) -> serde_json::Value {
    let verdict = json!({ "findings": findings, "failures": failures });
    json!({
        "content": [
            { "type": "thinking", "thinking": "" },
            { "type": "text", "text": verdict.to_string() },
        ],
    })
}

#[test]
fn parses_the_text_block_and_passes_when_nothing_is_exposed() {
    let message = answer(json!([
        { "advisory": "GHSA-1", "package": "tar", "exposed": false, "reason": "build only" },
    ]));
    let verdict = Verdict::from_message(&message).unwrap();
    assert!(!verdict.exposed());
    assert_eq!(
        verdict.lines(),
        vec!["not exposed: GHSA-1 (tar) - build only"]
    );
}

#[test]
fn fails_when_any_finding_is_exposed() {
    let message = answer(json!([
        { "advisory": "GHSA-1", "package": "tar", "exposed": false, "reason": "build only" },
        { "advisory": "GHSA-2", "package": "lodash", "exposed": true, "reason": "bundled" },
    ]));
    assert!(Verdict::from_message(&message).unwrap().exposed());
}

#[test]
fn an_empty_verdict_counts_as_exposed_and_says_so() {
    let verdict = Verdict::from_message(&answer(json!([]))).unwrap();
    assert!(verdict.exposed());
    assert_eq!(
        verdict.lines(),
        vec![
            "EXPOSED: the scan failed, but the triage found no failing finding or other failure cause"
        ]
    );
}

#[test]
fn an_exposed_failure_fails_and_is_listed_after_the_findings() {
    let message = answer_with_failures(
        json!([{ "advisory": "GHSA-1", "package": "tar", "exposed": false, "reason": "build only" }]),
        json!([{ "failure": "reboot required (libc6)", "exposed": true, "reason": "old libc loaded" }]),
    );
    let verdict = Verdict::from_message(&message).unwrap();
    assert!(verdict.exposed());
    assert_eq!(
        verdict.lines(),
        vec![
            "not exposed: GHSA-1 (tar) - build only",
            "EXPOSED: reboot required (libc6) - old libc loaded",
        ]
    );
}

#[test]
fn failures_that_are_not_exposed_pass() {
    let message = answer_with_failures(
        json!([]),
        json!([{ "failure": "stale cache", "exposed": false, "reason": "informational" }]),
    );
    assert!(!Verdict::from_message(&message).unwrap().exposed());
}

#[test]
fn a_message_without_text_is_an_error() {
    assert!(Verdict::from_message(&json!({ "content": [] })).is_err());
}

#[test]
fn usage_sums_requests_and_prices_them() {
    let mut usage = Usage::default();
    usage.add(&json!({ "usage": { "input_tokens": 600_000, "output_tokens": 100_000 } }));
    usage.add(&json!({ "usage": { "input_tokens": 400_000, "output_tokens": 0 } }));
    assert_eq!(usage.requests, 2);
    assert!((usage.cost() - 0.15).abs() < 1e-9);
    assert_eq!(
        usage.summary(DEFAULT_MODEL),
        "Triage used 1000000 input and 100000 output tokens in 2 requests, about $0.1500."
    );
}

#[test]
fn usage_of_another_model_names_it_without_a_price() {
    let mut usage = Usage::default();
    usage.add(&json!({ "usage": { "input_tokens": 10, "output_tokens": 5 } }));
    assert_eq!(
        usage.summary("claude-sonnet-5-5"),
        "Triage used 10 input and 5 output tokens in 1 requests with claude-sonnet-5-5."
    );
}

#[test]
fn reads_the_last_text_block_after_a_web_fetch() {
    let verdict = json!({
        "findings": [{ "advisory": "GHSA-1", "package": "tar", "exposed": false, "reason": "build only" }],
        "failures": [],
    });
    let message = json!({
        "content": [
            { "type": "text", "text": "Fetching the advisory." },
            { "type": "server_tool_use", "id": "s", "name": "web_fetch", "input": { "url": "https://api.osv.dev/v1/vulns/GHSA-1" } },
            { "type": "web_fetch_tool_result", "tool_use_id": "s", "content": {} },
            { "type": "text", "text": verdict.to_string() },
        ],
    });

    assert!(!Verdict::from_message(&message).unwrap().exposed());
}

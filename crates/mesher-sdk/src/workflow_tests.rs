// Copyright 2026 Contextual, Inc. https://mesher.sh
// This notice may not be modified or removed.
// SPDX-License-Identifier: Apache-2.0

use serde_json::json;

use super::*;

fn body(step: &str, result: &Value) -> String {
    json!({
        "run": {"id": "r1", "input": {"city": "Berlin"}},
        "step": step,
        "result": result,
        "error": null,
        "state": null
    })
    .to_string()
}

fn request(tool: &str, result: &Value) -> ToolRequest {
    ToolRequest {
        tool: tool.into(),
        body: body(tool, result),
        ..ToolRequest::default()
    }
}

#[allow(clippy::needless_pass_by_value)]
fn fetch(step: Step) -> StepResult {
    let city: String = step.result_at("/city")?;
    Ok(Next::new()
        .call("weather", "forecast", json!({"city": city}), "digest")
        .catch("report")
        .state(json!({"asked": 1})))
}

#[allow(clippy::needless_pass_by_value)]
fn digest(step: Step) -> StepResult {
    let wanted: Vec<u8> = step.result_as()?;
    if wanted.is_empty() {
        return Err(Failure::new("nothing to digest")
            .call("log", "write", json!({}), "report")
            .state(json!(7)));
    }
    Ok(Next::done(
        json!({"n": wanted.len(), "state": step.state_as::<Value>()?}),
    ))
}

const STEPS: &[(&str, StepFn)] = &[("fetch", fetch), ("digest", digest)];

fn structured(request: &ToolRequest) -> Value {
    let response = route(request, STEPS).unwrap();
    assert!(!response.is_error);
    serde_json::from_str(&response.structured.unwrap()).unwrap()
}

#[test]
fn an_ok_step_names_its_calls_and_state() {
    let out = structured(&request("fetch", &json!({"city": "Berlin"})));
    assert_eq!(
        out,
        json!({
            "status": "ok",
            "state": {"asked": 1},
            "calls": [{
                "connector": "weather", "tool": "forecast", "input": {"city": "Berlin"},
                "then": "digest", "catch": "report"
            }]
        })
    );
}

#[test]
fn a_step_may_end_the_branch_with_a_value() {
    let out = structured(&request("digest", &json!([1, 2])));
    assert_eq!(out["status"], "ok");
    assert_eq!(out["done"], json!({"n": 2, "state": null}));
    assert_eq!(out["calls"], json!([]));
}

#[test]
fn an_error_takes_the_error_path_with_its_own_calls() {
    let out = structured(&request("digest", &json!([])));
    assert_eq!(out["status"], "err");
    assert_eq!(out["message"], "nothing to digest");
    assert_eq!(out["state"], 7);
    assert_eq!(out["calls"][0]["then"], "report");
    assert!(out["calls"][0].get("catch").is_none());
}

#[test]
fn question_mark_turns_a_bad_result_into_the_error_path() {
    let out = structured(&request("fetch", &json!({"town": "Berlin"})));
    assert_eq!(out["status"], "err");
    assert!(
        out["message"]
            .as_str()
            .unwrap()
            .contains("nothing at \"/city\""),
        "{out}"
    );
    let out = structured(&request("fetch", &json!({"city": 5})));
    assert!(
        out["message"]
            .as_str()
            .unwrap()
            .contains("/city of the result in fetch"),
        "{out}"
    );
    let out = structured(&request("digest", &json!("x")));
    assert!(
        out["message"]
            .as_str()
            .unwrap()
            .contains("the result of the call before digest"),
        "{out}"
    );
}

#[test]
fn an_unknown_step_or_a_bad_body_is_an_error_not_an_answer() {
    assert_eq!(
        route(&request("nope", &json!(null)), STEPS),
        Err(ConnectorError::NotFound("no step nope".into()))
    );
    let bad = ToolRequest {
        tool: "fetch".into(),
        body: "{}".into(),
        ..ToolRequest::default()
    };
    assert!(matches!(
        route(&bad, STEPS),
        Err(ConnectorError::InvalidInput(_))
    ));
}

#[test]
fn failures_come_from_text_and_json_errors() {
    assert_eq!(Failure::from("a").message(), "a");
    assert_eq!(Failure::from(String::from("b")).message(), "b");
    let json_error = serde_json::from_str::<Value>("{").unwrap_err();
    assert!(Failure::from(json_error).message().contains("EOF"));
    // catch with no call before it changes nothing.
    assert_eq!(Failure::new("x").catch("r"), Failure::new("x"));
    assert_eq!(Next::new().catch("r"), Next::new());
}

#[test]
fn state_reads_back_what_the_last_step_passed() {
    #[derive(Deserialize)]
    struct S {
        n: u8,
    }

    let step = Step {
        run: RunInfo {
            id: "r".into(),
            input: json!(null),
        },
        step: "s".into(),
        result: json!(null),
        error: Some("boom".into()),
        state: json!({"n": 1}),
    };
    assert_eq!(step.state_as::<S>().unwrap().n, 1);
    assert!(
        step.state_as::<String>()
            .unwrap_err()
            .message()
            .contains("the state in step s")
    );
}

#[allow(clippy::needless_pass_by_value)]
fn pay(step: Step) -> StepResult {
    match step.step.as_str() {
        "pay" => Ok(Next::new()
            .wait("paid", "ship")
            .timeout(300)
            .catch("refund")),
        "nap" => Ok(Next::new().sleep(5, "ship")),
        _ => Err(Failure::new("late").wait("retry", "refund").timeout(60)),
    }
}

#[test]
fn a_step_may_wait_for_an_event_with_a_timeout_and_a_catch() {
    let steps: &[(&str, StepFn)] = &[("pay", pay), ("nap", pay), ("late", pay)];
    let out = |tool: &str| {
        let response = route(&request(tool, &json!(null)), steps).unwrap();
        serde_json::from_str::<Value>(&response.structured.unwrap()).unwrap()
    };
    assert_eq!(
        out("pay")["wait"],
        json!({"event": "paid", "timeoutSecs": 300, "then": "ship", "catch": "refund"})
    );
    assert_eq!(out("pay")["calls"], json!([]));
    assert_eq!(
        out("nap")["wait"],
        json!({"timeoutSecs": 5, "then": "ship"})
    );
    let late = out("late");
    assert_eq!(late["status"], "err");
    assert_eq!(
        late["wait"],
        json!({"event": "retry", "timeoutSecs": 60, "then": "refund"})
    );
}

#[test]
fn a_timeout_or_catch_with_nothing_to_apply_to_changes_nothing() {
    let next = Next::new().timeout(5);
    assert_eq!(answer(Ok(next))["wait"], Value::Null);
    let failure = Failure::new("x").timeout(5);
    assert!(answer(Err(failure)).get("wait").is_none());
    let sleeping = answer(Err(Failure::new("x").sleep(3, "refund")));
    assert_eq!(
        sleeping["wait"],
        json!({"timeoutSecs": 3, "then": "refund"})
    );
}

#[test]
fn either_path_may_say_what_the_step_did_for_people() {
    let ok = answer(Ok(Next::done(json!(7)).summary("7 rows imported")));
    assert_eq!(ok["summary"], "7 rows imported");
    let failed = answer(Err(Failure::new("401 from airtable")
        .summary(String::from("Airtable refused the API key"))
        .call("log", "write", json!({}), "report")));
    assert_eq!(failed["summary"], "Airtable refused the API key");
    assert_eq!(failed["message"], "401 from airtable");
    // Without one, the answer has no summary at all: older hosts read it.
    assert!(answer(Ok(Next::new())).get("summary").is_none());
    assert!(
        answer(Ok(Next::new().summary(" \n ")))
            .get("summary")
            .is_none()
    );
    let long = answer(Ok(Next::new().summary("x".repeat(SUMMARY_MAX_CHARS + 1))));
    assert_eq!(
        long["summary"].as_str().unwrap().chars().count(),
        SUMMARY_MAX_CHARS
    );
    assert!(answer(Err(Failure::new("x"))).get("summary").is_none());
}

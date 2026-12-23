//! eval-kit bridge (ADR-0038 lane B edge, ADR-0040 consumer): clawdius
//! evaluations recorded as eval-kit verdicts, and the promote gate as
//! eval-kit predicates — so "the evaluator passed" becomes a
//! byte-replayable verdict envelope, not a shell exit code.
//!
//! The scoring loop stays clawdius's own (gradient metrics per
//! [`Evaluated`]); this bridge wraps the RESULTS: one verdict per
//! evaluated program against a documented fitness threshold, and an
//! estate.data envelope that a later session can replay.

use eval_kit::verdict::{all_passed, summarize, RunSummary, Verdict};
use eval_kit::verdict as ek;

use super::evaluator::Evaluated;

/// The envelope kind for clawdius verdict sets.
pub const VERDICTS_KIND: &str = "clawdius.verdicts.v1";

/// Convert one evaluation into a verdict against a documented fitness
/// threshold: `metrics[fitness_metric] >= threshold` passes, and the
/// failed evidence (the metric's actual value) rides in `notes`.
#[must_use]
pub fn evaluated_to_verdict(
    program_id: &str,
    evaluated: &Evaluated,
    fitness_metric: &str,
    threshold: f64,
) -> Verdict {
    let actual = evaluated.metrics.get(fitness_metric).copied();
    let passed = actual.is_some_and(|v| v >= threshold);
    Verdict {
        case_id: program_id.to_string(),
        passed,
        notes: match actual {
            Some(v) => format!("{fitness_metric}={v:.6} threshold={threshold:.6}"),
            None => format!("metric {fitness_metric} absent from evaluation"),
        },
    }
}

/// Gate a verdict set the way the promote path must: green only when
/// every verdict passed (the empty set is not green), red carrying the
/// failed program ids.
pub fn promote_gate(verdicts: &[Verdict]) -> Result<RunSummary, Vec<String>> {
    let summary = ek::summarize(verdicts);
    if all_passed(verdicts) {
        Ok(summary)
    } else {
        Err(ek::failed_case_ids(verdicts))
    }
}

/// Render a verdict set as an estate.data v1 envelope (JSON text).
/// `updated_at` is caller-supplied so this stays deterministic and
/// clock-free (tests replay byte-identically).
#[must_use]
pub fn verdicts_envelope(
    updated_at: &str,
    program_id: &str,
    verdicts: &[Verdict],
) -> String {
    let cases: Vec<serde_json::Value> = verdicts
        .iter()
        .map(|v| {
            serde_json::json!({
                "case_id": v.case_id,
                "passed": v.passed,
                "notes": v.notes,
            })
        })
        .collect();
    let envelope = serde_json::json!({
        "fmt": "estate.data",
        "ver": 1,
        "kind": VERDICTS_KIND,
        "updated_at": updated_at,
        "data": {
            "program_id": program_id,
            "summary": {
                "cases": summarize(verdicts).cases,
                "passed": summarize(verdicts).passed,
                "pass_rate_permille": summarize(verdicts).pass_rate_permille,
            },
            "verdicts": cases,
        }
    });
    envelope.to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn evaluated(fitness: f64) -> Evaluated {
        let mut e = Evaluated::single("fitness", fitness);
        e.artifacts = Some("stderr tail".into());
        e
    }

    /// A passing fitness converts to a passing verdict with the
    /// metric evidence in notes.
    #[test]
    fn passing_evaluation_yields_passing_verdict() {
        let v = evaluated_to_verdict("prog-1", &evaluated(0.95), "fitness", 0.9);
        assert!(v.passed);
        assert!(v.notes.contains("0.950000"));
        assert_eq!(v.case_id, "prog-1");
    }

    /// Below-threshold and missing-metric evaluations fail, with the
    /// reason as the fix line.
    #[test]
    fn failing_and_missing_metrics_yield_failing_verdicts() {
        let below = evaluated_to_verdict("p", &evaluated(0.5), "fitness", 0.9);
        assert!(!below.passed);
        let missing = evaluated_to_verdict("p", &evaluated(0.5), "nope", 0.9);
        assert!(!missing.passed);
        assert!(missing.notes.contains("absent"));
    }

    /// The promote gate: mixed sets are red with named ids; all-green
    /// is a summary; empty is not green.
    #[test]
    fn promote_gate_splits_green_from_red() {
        let green = [evaluated_to_verdict("a", &evaluated(1.0), "fitness", 0.9)];
        assert!(promote_gate(&green).is_ok());
        let mixed = [
            evaluated_to_verdict("a", &evaluated(1.0), "fitness", 0.9),
            evaluated_to_verdict("b", &evaluated(0.1), "fitness", 0.9),
        ];
        assert_eq!(promote_gate(&mixed).unwrap_err(), ["b"]);
        assert!(promote_gate(&[]).is_err(), "empty is not green");
    }

    /// The envelope is estate.data v1 with the clawdius verdict kind
    /// and a deterministic, replayable payload.
    #[test]
    fn envelope_is_estate_data_and_deterministic() {
        let verdicts = [evaluated_to_verdict("a", &evaluated(1.0), "fitness", 0.9)];
        let a = verdicts_envelope("2026-12-16T00:00:00Z", "prog-9", &verdicts);
        let b = verdicts_envelope("2026-12-16T00:00:00Z", "prog-9", &verdicts);
        assert_eq!(a, b, "same inputs, byte-identical envelope");
        let parsed: serde_json::Value = serde_json::from_str(&a).expect("valid JSON");
        assert_eq!(parsed["fmt"], "estate.data");
        assert_eq!(parsed["kind"], VERDICTS_KIND);
        assert_eq!(parsed["data"]["program_id"], "prog-9");
        assert_eq!(parsed["data"]["verdicts"][0]["case_id"], "a");
    }
}

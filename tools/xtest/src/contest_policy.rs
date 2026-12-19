use std::{fs, path::Path};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

// A complete serial comparison can supply missing observations, but cannot
// resolve conflicting originals or contradictory results in the selected run set.
pub fn candidate_blockers(checks: &[Value], serial_passed: bool) -> Vec<String> {
    let mut blockers = Vec::new();
    for check in checks {
        let name = check["name"].as_str().unwrap_or("unknown");
        let Some(reasons) = check["reasons"].as_array() else {
            blockers.push(format!("candidate:{name}:invalid_check"));
            continue;
        };
        for reason in reasons {
            let reason = reason.as_str().unwrap_or("invalid_check");
            if !serial_passed
                || matches!(
                    reason,
                    "flaky" | "conflict" | "run_conflict" | "included" | "invalid_check"
                )
            {
                blockers.push(format!("candidate:{name}:{reason}"));
            }
        }
    }
    blockers
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetPolicy {
    pub version: u32,
    pub profile: String,
    pub total_time_limit_s: u64,
    pub ltp_time_limit_s: u64,
    pub safety_margin_s: u64,
    pub approved_by: String,
}

impl BudgetPolicy {
    pub fn validate(&self) -> std::result::Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.version != 1 {
            errors.push(format!("unsupported version: {}", self.version));
        }
        if self.profile != "contest" {
            errors.push(format!("invalid profile: {:?}", self.profile));
        }
        if self.total_time_limit_s == 0 {
            errors.push("total_time_limit_s must be positive".into());
        }
        if self.ltp_time_limit_s == 0 {
            errors.push("ltp_time_limit_s must be positive".into());
        }
        if self.total_time_limit_s > 0 && self.ltp_time_limit_s > self.total_time_limit_s {
            errors.push("ltp_time_limit_s must not exceed total_time_limit_s".into());
        }
        if self.safety_margin_s >= self.total_time_limit_s {
            errors.push("safety_margin_s must be less than total_time_limit_s".into());
        }
        if self.safety_margin_s >= self.ltp_time_limit_s {
            errors.push("safety_margin_s must be less than ltp_time_limit_s".into());
        }
        if self.approved_by.trim().is_empty() {
            errors.push("approved_by must not be blank".into());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BudgetInput {
    pub path: String,
    pub sha256: String,
    pub trusted: bool,
    pub policy: Option<Value>,
    pub errors: Vec<String>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn valid_confirmation(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn inspect(path: Option<&Path>, confirmation: Option<&str>) -> Result<Option<BudgetInput>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = fs::read(path)
        .with_context(|| format!("failed to read budget policy {}", path.display()))?;
    let sha256 = sha256_hex(&bytes);
    let mut errors = Vec::new();
    let mut policy = None;

    match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => match serde_json::from_value::<BudgetPolicy>(value.clone()) {
            Ok(parsed) => match parsed.validate() {
                Ok(()) => policy = Some(value),
                Err(mut validation) => errors.append(&mut validation),
            },
            Err(error) => errors.push(format!("invalid budget policy: {error}")),
        },
        Err(error) => errors.push(format!("invalid JSON: {error}")),
    }

    let confirmed = match confirmation {
        None => {
            errors.push("missing confirmation".into());
            false
        }
        Some(value) if !valid_confirmation(value) => {
            errors
                .push("invalid confirmation: expected 64 lowercase hexadecimal characters".into());
            false
        }
        Some(value) if value != sha256 => {
            errors.push(format!(
                "confirmation mismatch: expected {sha256}, got {value}"
            ));
            false
        }
        Some(_) => true,
    };

    let trusted = policy.is_some() && confirmed;
    Ok(Some(BudgetInput {
        path: path.to_string_lossy().into_owned(),
        sha256,
        trusted,
        policy,
        errors,
    }))
}

pub fn confirmed_binding(input: Option<&BudgetInput>) -> Option<Value> {
    let input = input?;
    if !input.trusted {
        return None;
    }
    let policy = input.policy.as_ref()?;
    Some(json!({"sha256": input.sha256, "policy": policy}))
}

pub fn confirmed_policy(input: Option<&BudgetInput>) -> Option<BudgetPolicy> {
    let input = input?;
    if !input.trusted {
        return None;
    }
    let policy: BudgetPolicy = serde_json::from_value(input.policy.clone()?).ok()?;
    policy.validate().ok()?;
    Some(policy)
}

pub fn binding_path(input: Option<&BudgetInput>) -> Option<&str> {
    let input = input?;
    input.trusted.then_some(input.path.as_str())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BudgetCheck {
    pub total_limit_s: u64,
    pub ltp_limit_s: u64,
    pub safety_margin_s: u64,
    pub total_s: f64,
    pub ltp_s: f64,
    pub total_remaining_s: f64,
    pub ltp_remaining_s: f64,
    pub violations: Vec<String>,
    pub passed: bool,
}

pub fn check(policy: &BudgetPolicy, total_s: f64, ltp_s: f64) -> BudgetCheck {
    let mut violations = Vec::new();
    for (name, actual) in [("total_s", total_s), ("ltp_s", ltp_s)] {
        if !actual.is_finite() {
            violations.push(format!("{name} must be finite"));
        } else if actual < 0.0 {
            violations.push(format!("{name} must be non-negative"));
        }
    }

    let total_remaining_s =
        policy.total_time_limit_s as f64 - policy.safety_margin_s as f64 - total_s;
    let ltp_remaining_s = policy.ltp_time_limit_s as f64 - policy.safety_margin_s as f64 - ltp_s;
    if total_remaining_s < 0.0 {
        violations.push(format!(
            "total_remaining_s must be non-negative: {total_remaining_s}"
        ));
    }
    if ltp_remaining_s < 0.0 {
        violations.push(format!(
            "ltp_remaining_s must be non-negative: {ltp_remaining_s}"
        ));
    }

    let passed = violations.is_empty() && total_remaining_s >= 0.0 && ltp_remaining_s >= 0.0;
    BudgetCheck {
        total_limit_s: policy.total_time_limit_s,
        ltp_limit_s: policy.ltp_time_limit_s,
        safety_margin_s: policy.safety_margin_s,
        total_s,
        ltp_s,
        total_remaining_s,
        ltp_remaining_s,
        violations,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn serial_evidence_fills_gaps_but_does_not_resolve_conflicts() {
        let checks = [
            json!({"name":"a","reasons":["missing_la_musl"]}),
            json!({"name":"b","reasons":["flaky","run_conflict"]}),
        ];
        assert_eq!(candidate_blockers(&checks, false).len(), 3);
        assert_eq!(
            candidate_blockers(&checks, true),
            ["candidate:b:flaky", "candidate:b:run_conflict"]
        );
        assert!(candidate_blockers(&checks[..1], true).is_empty());
    }

    fn valid_policy() -> BudgetPolicy {
        BudgetPolicy {
            version: 1,
            profile: "contest".into(),
            total_time_limit_s: 3600,
            ltp_time_limit_s: 1800,
            safety_margin_s: 60,
            approved_by: "reviewer".into(),
        }
    }

    fn write_policy(dir: &tempfile::TempDir, body: &[u8]) -> PathBuf {
        let path = dir.path().join("budget.json");
        fs::write(&path, body).unwrap();
        path
    }

    fn json_bytes(policy: &BudgetPolicy) -> Vec<u8> {
        serde_json::to_vec(policy).unwrap()
    }

    #[test]
    fn valid_policy_confirms_and_binds() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = json_bytes(&valid_policy());
        let path = write_policy(&dir, &bytes);
        let sha = sha256_hex(&bytes);

        let input = inspect(Some(&path), Some(&sha)).unwrap().unwrap();
        assert!(input.trusted);
        assert!(input.errors.is_empty());
        assert_eq!(input.sha256, sha);
        assert_eq!(input.path, path.to_string_lossy());
        assert_eq!(
            input.policy.as_ref().unwrap()["profile"],
            Value::String("contest".into())
        );
        assert_eq!(
            confirmed_binding(Some(&input)).unwrap(),
            json!({"sha256": sha, "policy": input.policy.as_ref().unwrap()})
        );
        assert_eq!(confirmed_policy(Some(&input)), Some(valid_policy()));
        assert_eq!(binding_path(Some(&input)), Some(path.to_str().unwrap()));
    }

    #[test]
    fn missing_and_unreadable_paths() {
        assert_eq!(inspect(None, None).unwrap(), None);
        let missing = Path::new("/definitely/not/a/budget-policy.json");
        assert!(inspect(Some(missing), None).is_err());
    }

    #[test]
    fn broken_json_is_untrusted_with_errors() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = b"{not json";
        let path = write_policy(&dir, bytes);
        let input = inspect(Some(&path), Some(&sha256_hex(bytes)))
            .unwrap()
            .unwrap();
        assert!(!input.trusted);
        assert!(input.policy.is_none());
        assert!(input.errors.iter().any(|e| e.contains("invalid JSON")));
        assert_eq!(confirmed_binding(Some(&input)), None);
        assert_eq!(confirmed_policy(Some(&input)), None);
        assert_eq!(binding_path(Some(&input)), None);
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = br#"{"version":1,"profile":"contest","total_time_limit_s":3600,"ltp_time_limit_s":1800,"safety_margin_s":60,"approved_by":"ok","extra":true}"#;
        let path = write_policy(&dir, bytes);
        let input = inspect(Some(&path), Some(&sha256_hex(bytes)))
            .unwrap()
            .unwrap();
        assert!(!input.trusted);
        assert!(input.policy.is_none());
        assert!(input.errors.iter().any(|e| e.contains("unknown field")));
    }

    #[test]
    fn invalid_field_values_collect_errors() {
        let dir = tempfile::tempdir().unwrap();
        let mut cases = Vec::new();

        let mut policy = valid_policy();
        policy.version = 2;
        cases.push((policy, "unsupported version"));

        let mut policy = valid_policy();
        policy.profile = "other".into();
        cases.push((policy, "invalid profile"));

        let mut policy = valid_policy();
        policy.total_time_limit_s = 0;
        cases.push((policy, "total_time_limit_s must be positive"));

        let mut policy = valid_policy();
        policy.ltp_time_limit_s = 0;
        cases.push((policy, "ltp_time_limit_s must be positive"));

        let mut policy = valid_policy();
        policy.ltp_time_limit_s = 4000;
        cases.push((
            policy,
            "ltp_time_limit_s must not exceed total_time_limit_s",
        ));

        let mut policy = valid_policy();
        policy.safety_margin_s = 3600;
        cases.push((
            policy,
            "safety_margin_s must be less than total_time_limit_s",
        ));

        let mut policy = valid_policy();
        policy.safety_margin_s = 1800;
        cases.push((policy, "safety_margin_s must be less than ltp_time_limit_s"));

        let mut policy = valid_policy();
        policy.approved_by = "   ".into();
        cases.push((policy, "approved_by must not be blank"));

        for (policy, expected) in cases {
            let bytes = json_bytes(&policy);
            let path = write_policy(&dir, &bytes);
            let input = inspect(Some(&path), Some(&sha256_hex(&bytes)))
                .unwrap()
                .unwrap();
            assert!(!input.trusted, "expected {expected}");
            assert!(input.policy.is_none());
            assert!(
                input.errors.iter().any(|e| e.contains(expected)),
                "missing {expected:?} in {:?}",
                input.errors
            );
        }
    }

    #[test]
    fn validate_boundaries() {
        let policy = valid_policy();
        assert_eq!(policy.validate(), Ok(()));

        let mut equal = valid_policy();
        equal.ltp_time_limit_s = equal.total_time_limit_s;
        assert_eq!(equal.validate(), Ok(()));

        let mut margin = valid_policy();
        margin.total_time_limit_s = 100;
        margin.ltp_time_limit_s = 50;
        margin.safety_margin_s = 49;
        assert_eq!(margin.validate(), Ok(()));

        let mut too_large = valid_policy();
        too_large.total_time_limit_s = 100;
        too_large.ltp_time_limit_s = 50;
        too_large.safety_margin_s = 50;
        assert!(too_large.validate().is_err());
    }

    #[test]
    fn confirmation_missing_invalid_case_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = json_bytes(&valid_policy());
        let path = write_policy(&dir, &bytes);
        let sha = sha256_hex(&bytes);

        let input = inspect(Some(&path), None).unwrap().unwrap();
        assert!(!input.trusted);
        assert!(input.errors.iter().any(|e| e == "missing confirmation"));
        assert!(confirmed_binding(Some(&input)).is_none());

        let short = inspect(Some(&path), Some("abc")).unwrap().unwrap();
        assert!(!short.trusted);
        assert!(
            short
                .errors
                .iter()
                .any(|e| e.contains("invalid confirmation"))
        );

        let uppercase = inspect(Some(&path), Some(&sha.to_uppercase()))
            .unwrap()
            .unwrap();
        assert!(!uppercase.trusted);
        assert!(
            uppercase
                .errors
                .iter()
                .any(|e| e.contains("invalid confirmation"))
        );

        let wrong = "0".repeat(64);
        let mismatch = inspect(Some(&path), Some(&wrong)).unwrap().unwrap();
        assert!(!mismatch.trusted);
        assert!(
            mismatch
                .errors
                .iter()
                .any(|e| e.contains("confirmation mismatch"))
        );
        assert!(confirmed_policy(Some(&mismatch)).is_none());
    }

    #[test]
    fn budget_check_boundaries_and_failures() {
        let policy = valid_policy();

        let exact = check(&policy, 3540.0, 1740.0);
        assert!(exact.passed);
        assert_eq!(exact.total_remaining_s, 0.0);
        assert_eq!(exact.ltp_remaining_s, 0.0);
        assert!(exact.violations.is_empty());

        let over_total = check(&policy, 3540.5, 1740.0);
        assert!(!over_total.passed);
        assert!(over_total.total_remaining_s < 0.0);
        assert_eq!(over_total.violations.len(), 1);

        let over_ltp = check(&policy, 3540.0, 1740.5);
        assert!(!over_ltp.passed);
        assert!(over_ltp.ltp_remaining_s < 0.0);
        assert_eq!(over_ltp.violations.len(), 1);

        let negative_total = check(&policy, -1.0, 0.0);
        assert!(!negative_total.passed);
        assert!(
            negative_total
                .violations
                .iter()
                .any(|e| e.contains("total_s"))
        );

        let negative_ltp = check(&policy, 0.0, -0.1);
        assert!(!negative_ltp.passed);
        assert!(negative_ltp.violations.iter().any(|e| e.contains("ltp_s")));

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let total_bad = check(&policy, bad, 0.0);
            assert!(!total_bad.passed);
            assert!(total_bad.violations.iter().any(|e| e.contains("total_s")));
            assert!(!check(&policy, 0.0, bad).passed);
        }
    }

    #[test]
    fn serde_round_trip() {
        let policy = valid_policy();
        let encoded = serde_json::to_string(&policy).unwrap();
        let decoded: BudgetPolicy = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, policy);

        let check_result = check(&policy, 100.0, 50.0);
        let encoded_check = serde_json::to_string(&check_result).unwrap();
        let value: Value = serde_json::from_str(&encoded_check).unwrap();
        assert_eq!(value["total_limit_s"], 3600);
        assert_eq!(value["passed"], true);

        let dir = tempfile::tempdir().unwrap();
        let bytes = json_bytes(&policy);
        let path = write_policy(&dir, &bytes);
        let input = inspect(Some(&path), Some(&sha256_hex(&bytes)))
            .unwrap()
            .unwrap();
        let encoded_input = serde_json::to_string(&input).unwrap();
        let value: Value = serde_json::from_str(&encoded_input).unwrap();
        assert_eq!(value["trusted"], true);
        assert_eq!(value["policy"]["profile"], "contest");
    }
}

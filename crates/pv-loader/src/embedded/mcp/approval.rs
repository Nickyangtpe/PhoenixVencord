//! Approval execution worker.
//!
//! After a human approves a request in the embedded GPUI panel the approval
//! record is claimed (`approved -> executing`) and executed on a background
//! thread. The worker re-validates expiry and the stored argument digest right
//! before execution (defense in depth), stores the redacted result or error,
//! and writes `execution_completed` / `execution_failed` audit entries.
//!
//! Mirrors the reference `ApprovalManager._execute` state transitions:
//! - expired before execution -> status `expired`, audit `approval_expired`
//! - digest mismatch -> status `failed` (`approval_arguments_tampered`), audit `approval_tampered`
//! - success -> status `completed` with redacted result (truncated past 256 KiB)
//! - failure -> status `failed` with redacted error payload

use super::exec;
use super::redact;
use super::sha256;
use super::{mcp_state, now_secs, ApprovalStatus};
use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::{json, Value};

const MAX_RESULT_BYTES: usize = 256 * 1024;
const MAX_AUDIT_RESULT_BYTES: usize = 16 * 1024;

/// Spawns the background execution worker for an already-approved request.
pub fn spawn_execution(id: String) {
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp/approval",
        "spawn_execution id={id}"
    );
    let _ = std::thread::Builder::new()
        .name("pv-mcp-exec".to_string())
        .spawn(move || run_execution(&id));
}

fn finalize_result(data: Value) -> Value {
    let redacted = redact::redact_value(&data);
    let size = serde_json::to_vec(&redacted)
        .map(|v| v.len())
        .unwrap_or(usize::MAX);
    if size > MAX_RESULT_BYTES {
        json!({
            "truncated": true,
            "reason": "result exceeded 256KiB, fetch with a narrower query"
        })
    } else {
        redacted
    }
}

fn audit_result_value(result: &Value) -> Value {
    let size = serde_json::to_vec(result).map(|v| v.len()).unwrap_or(0);
    if size > MAX_AUDIT_RESULT_BYTES {
        json!({"truncated": true, "bytes": size})
    } else {
        result.clone()
    }
}

/// Runs an approved request to completion. Public so tests can drive it
/// synchronously instead of racing a background thread.
pub fn run_execution(id: &str) {
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp/approval",
        "run_execution start id={id}"
    );
    let (tool, args, endpoint, risk) = {
        let mut state = match mcp_state().lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        let Some(req) = state.approvals.get(id).cloned() else {
            return;
        };
        if req.status != ApprovalStatus::Approved {
            return;
        }
        let now = now_secs();
        if now >= req.expires_at {
            if let Some(r) = state.approvals.get_mut(id) {
                r.status = ApprovalStatus::Expired;
                r.error = Some(json!({
                    "code": "approval_expired",
                    "message": "The approval expired before it could be executed"
                }));
                r.result_note = Some("The approval expired before it could be executed.".to_string());
            }
            state.push_audit(
                "approval_expired",
                json!({"approval_id": id, "tool": req.tool}),
            );
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Warn,
                "pv-loader/mcp/approval",
                "approval expired before execution id={id} tool={}",
                req.tool
            );
            return;
        }
        if sha256::args_digest(&req.arguments) != req.args_hash {
            if let Some(r) = state.approvals.get_mut(id) {
                r.status = ApprovalStatus::Failed;
                r.error = Some(json!({
                    "code": "approval_arguments_tampered",
                    "message": "Stored arguments no longer match the approved digest"
                }));
                r.result_note = Some("Stored arguments no longer match the approved digest.".to_string());
            }
            state.push_audit(
                "approval_tampered",
                json!({"approval_id": id, "tool": req.tool}),
            );
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Error,
                "pv-loader/mcp/approval",
                "approval arguments digest mismatch id={id} tool={}",
                req.tool
            );
            return;
        }
        let claimed = match state.approvals.get_mut(id) {
            Some(r) if r.status == ApprovalStatus::Approved => {
                r.status = ApprovalStatus::Executing;
                r.executed_at = Some(now);
                true
            }
            _ => false,
        };
        if !claimed {
            return;
        }
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/approval",
            "approval executing id={id} tool={} risk={}",
            req.tool,
            req.risk.as_str()
        );
        (
            req.tool,
            req.arguments,
            req.endpoint,
            req.risk.as_str().to_string(),
        )
    };

    let outcome = exec::execute_approved_tool(&tool, &args);
    let mut state = match mcp_state().lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    match outcome {
        Ok(data) => {
            let result = finalize_result(data);
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Info,
                "pv-loader/mcp/approval",
                "approval execution completed id={id} tool={tool} risk={risk}"
            );
            if let Some(req) = state.approvals.get_mut(id) {
                req.status = ApprovalStatus::Completed;
                req.result = Some(result.clone());
                req.error = None;
                req.result_note = Some("Execution completed.".to_string());
            }
            state.push_audit(
                "execution_completed",
                json!({
                    "approval_id": id,
                    "tool": tool,
                    "endpoint": endpoint,
                    "risk": risk,
                    "result": audit_result_value(&result),
                }),
            );
        }
        Err(err) => {
            let payload = redact::redact_value(&err.to_json());
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Warn,
                "pv-loader/mcp/approval",
                "approval execution failed id={id} tool={tool} risk={risk} code={}",
                err.code
            );
            if let Some(req) = state.approvals.get_mut(id) {
                req.status = ApprovalStatus::Failed;
                req.error = Some(payload.clone());
                req.result_note = Some(format!("Execution failed: {}", err.code));
            }
            state.push_audit(
                "execution_failed",
                json!({
                    "approval_id": id,
                    "tool": tool,
                    "risk": risk,
                    "error": payload,
                }),
            );
        }
    }
}

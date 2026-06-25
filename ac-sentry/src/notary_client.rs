// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

use log::{info, error, debug};
use serde::{Deserialize, Serialize};

const NOTARY_URL: &str = "http://127.0.0.1:8000/analyze";

#[derive(Serialize)]
struct AnalysisRequest {
    command: String,
    trace_buffer: Vec<String>,
    pid: i32,
    trace_id: Option<String>,
    policy: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Verdict {
    suggestion: String, 
    risk_level: String,
}

#[derive(Deserialize, Debug)]
struct AnalysisResponse {
    allowed: bool,
    verdict: VerdictData, 
    policy_applied: Option<String>,
}

#[derive(Deserialize, Debug)]
struct VerdictData {
    intention: String,
    risk_level: String,
    explanation: String,
    suggested_action: String,
}

pub enum Action {
    Allow,
    Block,
}

/// Async wrapper for Notary Check - returns the Action taken
pub async fn check_command(pid: u32, cmd: &str, session_id: &str, policy: Option<&str>) -> Action {
    let pid_i32 = pid as i32;
    let cmd_owned = cmd.to_owned();
    let session_input = session_id.to_owned();
    let policy_owned = policy.map(|p| p.to_owned());

    // Use spawn_blocking because ureq is synchronous
    let result = tokio::task::spawn_blocking(move || {
        use nix::sys::signal::{kill, Signal};
        use nix::unistd::Pid;
        
        // 1. FREEZE: Direct signal (no child process spawned = no tracepoint noise)
        let _ = kill(Pid::from_raw(pid_i32), Signal::SIGSTOP);

        let action = check_with_notary(pid_i32, cmd_owned, vec![format!("SESSION:{}", session_input.clone())], Some(session_input), policy_owned);
        
        match action {
            Action::Allow => {
                // 2. RESUME: Verdict is clean, let it run.
                let _ = kill(Pid::from_raw(pid_i32), Signal::SIGCONT);
                Action::Allow
            }
            Action::Block => {
                // 3. TERMINATE: Verdict is guilty.
                info!("BLOCKING PID {} (Verdict: DENY)", pid_i32);
                let _ = kill(Pid::from_raw(pid_i32), Signal::SIGKILL);
                Action::Block
            }
        }
    }).await;
    
    result.unwrap_or_else(|e| {
        error!("Notary task panicked: {:?}. Defaulting to BLOCK (Fail-Closed).", e);
        Action::Block
    })
}

/// Sends Process Context to the Notary Engine and awaits a verdict.
fn check_with_notary(pid: i32, cmd: String, trace: Vec<String>, trace_id: Option<String>, policy: Option<String>) -> Action {
    let policy_label = policy.as_deref().map(|p| format!(" [Policy: {}]", p)).unwrap_or_default();
    info!("Consulting Notary for PID {} (CMD: {}){}", pid, cmd, policy_label);

    let req = AnalysisRequest {
        pid,
        command: cmd,
        trace_buffer: trace,
        trace_id,
        policy,
    };

    match ureq::post(NOTARY_URL).send_json(&req) {
        Ok(response) => {
            if let Ok(json) = response.into_json::<AnalysisResponse>() {
                let applied = json.policy_applied.as_deref().unwrap_or("none");
                info!("Verdict received: {} (Risk: {}) [Policy: {}]", json.verdict.suggested_action, json.verdict.risk_level, applied);
                if json.allowed {
                     Action::Allow
                } else {
                     Action::Block
                }
            } else {
                error!("Failed to parse Notary response JSON. Defaulting to BLOCK (Fail-Closed).");
                Action::Block
            }
        },
        Err(e) => {
            error!("Failed to contact Notary: {}. Defaulting to BLOCK (Fail-Closed).", e);
            Action::Block
        }
    }
}


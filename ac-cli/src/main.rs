// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

use clap::{Parser, Subcommand};
use std::process::Command;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────
// CLI Definition
// ─────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "onefend-ac")]
#[command(version = "3.5.0")]
#[command(about = "Onefend Agent Control CLI — AI Agent Governance", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run an agent under Onefend Agent Control governance
    Run {
        /// The agent policy to apply (e.g. "developer", "sysadmin", "restricted")
        #[arg(short, long)]
        policy: Option<String>,

        /// Human-readable alias for this agent (e.g. "Finance Bot").
        /// If omitted, auto-resolved from ~/.onefend/aliases.json via the API.
        #[arg(short, long, value_name = "ALIAS")]
        name: Option<String>,

        /// The command to execute (e.g. "python agent.py")
        #[arg(last = true)]
        run_cmd: Vec<String>,
    },

    /// List registered agent aliases from ~/.onefend/aliases.json
    Aliases {
        /// Optional subcommand: add, remove
        #[command(subcommand)]
        action: Option<AliasAction>,
    },
}

#[derive(Subcommand, Clone)]
enum AliasAction {
    /// Register a new alias for a command
    Add {
        /// The command to alias (e.g. "python3 finance_agent.py")
        #[arg(long)]
        command: String,

        /// The human-readable alias (e.g. "Finance Bot")
        #[arg(long)]
        alias: String,

        /// Default policy to apply when this command auto-resolves
        #[arg(long)]
        policy: Option<String>,
    },

    /// Remove an alias by its command string
    Remove {
        /// The command whose alias to remove
        #[arg(long)]
        command: String,
    },
}

// ─────────────────────────────────────────────────────────────
// Registry Structures
// ─────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug)]
struct AcRegistry {
    sessions: HashMap<String, RegistryEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct RegistryEntry {
    pid: u32,
    policy: Option<String>,
    alias: Option<String>,   // Sprint 3.5: human-readable agent name
    started_at: String,
}

// ─────────────────────────────────────────────────────────────
// API Response Structures
// ─────────────────────────────────────────────────────────────

#[derive(Deserialize, Debug)]
struct AliasResolveResponse {
    found: bool,
    alias: Option<String>,
    policy: Option<String>,
    #[allow(dead_code)]
    id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct LocalAlias {
    command: String,
    alias: String,
    policy: Option<String>,
    created_at: String,
}

// ─────────────────────────────────────────────────────────────
// Entry Point
// ─────────────────────────────────────────────────────────────

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { run_cmd, policy, name } => {
            cmd_run(run_cmd, policy, name)?;
        }
        Commands::Aliases { action } => {
            cmd_aliases(action)?;
        }
    }

    Ok(())
}

// ─────────────────────────────────────────────────────────────
// Command: run
// ─────────────────────────────────────────────────────────────

fn cmd_run(run_cmd: Vec<String>, policy: Option<String>, name: Option<String>) -> anyhow::Result<()> {
    if run_cmd.is_empty() {
        println!("Usage: onefend-ac run [--policy <name>] [--name <alias>] -- <command>");
        return Ok(());
    }

    let cmd = &run_cmd[0];
    let args = &run_cmd[1..];
    let full_command = run_cmd.join(" ");

    // Generate Session ID
    let session_id = uuid::Uuid::new_v4().to_string();

    // ── Alias Resolution ─────────────────────────────────────
    // Priority: 1) --name flag (explicit)  2) API resolve  3) local file  4) None
    let (resolved_alias, resolved_policy) = resolve_alias(&full_command, name.clone(), policy.clone());

    // Final policy: explicit --policy takes precedence over alias-resolved policy
    let final_policy = policy.clone().or(resolved_policy);

    // ── Banner ───────────────────────────────────────────────
    println!();
    println!("┌─────────────────────────────────────────────┐");
    println!("│       Onefend Agent Control v3.5            │");
    println!("├─────────────────────────────────────────────┤");
    if let Some(ref a) = resolved_alias {
        println!("│  Agent:   {:<35}│", a);
    }
    println!("│  Command: {:<35}│", truncate(&full_command, 35));
    println!("│  Session: {}...  │", &session_id[..8]);
    println!("│  Policy:  {:<35}│", final_policy.as_deref().unwrap_or("none"));
    println!("└─────────────────────────────────────────────┘");
    println!();

    let base_url = format!("http://localhost:3000/v1/session/{}", session_id);

    // Spawn the child with env vars
    let mut child = Command::new(cmd)
        .args(args)
        .env("AC_TRACE_ID", &session_id)
        .env("AC_ALIAS", resolved_alias.as_deref().unwrap_or(""))
        .env("OPENAI_BASE_URL", &base_url)
        .env("ANTHROPIC_BASE_URL", &base_url)
        .spawn()
        .expect("Failed to spawn process");

    let pid = child.id();
    println!("[Agent Control] Supervising PID: {}", pid);

    // Register to JSON Registry
    register_session(pid, &session_id, final_policy.as_deref(), resolved_alias.as_deref())?;

    // Register to legacy ac.watch (backward compat for LSM seeding)
    register_pid_legacy(pid, &session_id)?;

    // Wait for child to finish
    child.wait()?;
    println!("[Agent Control] Process finished.");

    // Fetch session report from Notary before cleanup
    print_session_report(&session_id, resolved_alias.as_deref());

    // Cleanup: remove session from registry
    unregister_session(&session_id)?;

    Ok(())
}

// ─────────────────────────────────────────────────────────────
// Command: aliases
// ─────────────────────────────────────────────────────────────

fn cmd_aliases(action: Option<AliasAction>) -> anyhow::Result<()> {
    match action {
        None => {
            // List all aliases from local file
            let aliases = load_local_aliases();
            if aliases.is_empty() {
                println!("[Aliases] No aliases registered yet.");
                println!("  Tip: onefend-ac aliases add --command \"python3 agent.py\" --alias \"My Bot\"");
                return Ok(());
            }
            println!("\n  {:<20}  {:<30}  {}", "ALIAS", "COMMAND", "POLICY");
            println!("  {}", "─".repeat(65));
            for a in &aliases {
                println!("  {:<20}  {:<30}  {}",
                    a.alias,
                    truncate(&a.command, 30),
                    a.policy.as_deref().unwrap_or("—")
                );
            }
            println!();
        }

        Some(AliasAction::Add { command, alias, policy }) => {
            // Try to register via API first (authoritative)
            let registered_via_api = try_register_alias_api(&command, &alias, policy.as_deref());

            // Always write to local file as well (offline-resilient)
            save_local_alias(&command, &alias, policy.as_deref());

            if registered_via_api {
                println!("[Aliases] ✓ Registered '{}' → '{}' (API + local)", alias, command);
            } else {
                println!("[Aliases] ✓ Registered '{}' → '{}' (local only — API offline)", alias, command);
            }
            if let Some(p) = &policy {
                println!("[Aliases]   Default policy: {}", p);
            }
        }

        Some(AliasAction::Remove { command }) => {
            let removed = remove_local_alias(&command);
            if removed {
                // Also try to delete from API
                let _ = try_delete_alias_api(&command);
                println!("[Aliases] ✓ Removed alias for '{}'", command);
            } else {
                println!("[Aliases] No alias found for '{}'", command);
            }
        }
    }

    Ok(())
}

// ─────────────────────────────────────────────────────────────
// Alias Resolution Logic
// ─────────────────────────────────────────────────────────────

/// Returns (Option<alias>, Option<policy_from_alias>)
/// Priority: explicit --name > API resolve > local file resolve > None
fn resolve_alias(
    command: &str,
    explicit_name: Option<String>,
    explicit_policy: Option<String>,
) -> (Option<String>, Option<String>) {
    // 1. Explicit --name wins immediately (no policy override from alias)
    if let Some(n) = explicit_name {
        return (Some(n), None);
    }

    // 2. Try the AC Core API
    if let Some(resp) = try_resolve_alias_api(command) {
        if resp.found {
            let alias = resp.alias;
            // Don't override explicit policy
            let policy = if explicit_policy.is_none() { resp.policy } else { None };
            println!("[Aliases] Auto-resolved: '{}'", alias.as_deref().unwrap_or("?"));
            return (alias, policy);
        }
    }

    // 3. Fall back to local aliases file (offline-resilient)
    let aliases = load_local_aliases();
    for entry in &aliases {
        if entry.command.trim() == command.trim() {
            println!("[Aliases] Auto-resolved (local): '{}'", entry.alias);
            let policy = if explicit_policy.is_none() { entry.policy.clone() } else { None };
            return (Some(entry.alias.clone()), policy);
        }
    }

    // 4. No alias found
    (None, None)
}

fn try_resolve_alias_api(command: &str) -> Option<AliasResolveResponse> {
    let url = format!(
        "http://127.0.0.1:8000/aliases/resolve?command={}",
        urlencoding_simple(command)
    );
    match ureq::get(&url).call() {
        Ok(resp) => {
            let body = resp.into_string().ok()?;
            serde_json::from_str::<AliasResolveResponse>(&body).ok()
        }
        Err(_) => None,   // AC Core offline — silent fallback
    }
}

fn try_register_alias_api(command: &str, alias: &str, policy: Option<&str>) -> bool {
    let payload = serde_json::json!({
        "command": command,
        "alias": alias,
        "policy": policy,
    });
    match ureq::post("http://127.0.0.1:8000/aliases")
        .set("Content-Type", "application/json")
        .send_string(&payload.to_string())
    {
        Ok(resp) => resp.status() == 201,
        Err(_) => false,
    }
}

fn try_delete_alias_api(command: &str) -> bool {
    // NOTE: The delete-by-ID endpoint requires the MD5-first-12 hash computed in Python.
    // The local file removal is sufficient for CLI-side cleanup.
    // A future version will expose DELETE /aliases/by-command to avoid this coupling.
    let _ = command;
    false
}

// ─────────────────────────────────────────────────────────────
// Local Aliases File (~/.onefend/aliases.json)
// ─────────────────────────────────────────────────────────────

fn onefend_dir() -> PathBuf {
    let mut p = dirs_home();
    p.push(".onefend");
    let _ = fs::create_dir_all(&p);
    p
}

fn dirs_home() -> PathBuf {
    // Cross-platform home dir via env
    if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home)
    } else {
        PathBuf::from("/tmp")
    }
}

fn local_aliases_path() -> PathBuf {
    let mut p = onefend_dir();
    p.push("aliases.json");
    p
}

fn load_local_aliases() -> Vec<LocalAlias> {
    let path = local_aliases_path();
    if !path.exists() {
        return vec![];
    }
    let content = fs::read_to_string(&path).unwrap_or_default();
    // The API stores as HashMap<hash, {command, alias, policy, ...}>
    // Parse either format: HashMap or Vec
    if let Ok(map) = serde_json::from_str::<HashMap<String, LocalAlias>>(&content) {
        map.into_values().collect()
    } else {
        serde_json::from_str::<Vec<LocalAlias>>(&content).unwrap_or_default()
    }
}

fn save_local_alias(command: &str, alias: &str, policy: Option<&str>) {
    let path = local_aliases_path();

    // Load existing as map (same format the API uses)
    let content = fs::read_to_string(&path).unwrap_or_default();
    let mut map: HashMap<String, serde_json::Value> =
        serde_json::from_str(&content).unwrap_or_default();

    // Key: simple hash of command (matching Python MD5 logic)
    let key = simple_hash(command);
    let now = chrono::Local::now().to_rfc3339();

    map.insert(key, serde_json::json!({
        "command": command.trim(),
        "alias": alias.trim(),
        "policy": policy,
        "created_at": now,
    }));

    let json = serde_json::to_string_pretty(&map).unwrap_or_default();
    let _ = fs::write(&path, json);
}

fn remove_local_alias(command: &str) -> bool {
    let path = local_aliases_path();
    let content = fs::read_to_string(&path).unwrap_or_default();
    let mut map: HashMap<String, serde_json::Value> =
        serde_json::from_str(&content).unwrap_or_default();

    let key = simple_hash(command);
    let removed = map.remove(&key).is_some();

    if removed {
        let json = serde_json::to_string_pretty(&map).unwrap_or_default();
        let _ = fs::write(&path, json);
    }
    removed
}

/// Produces a 12-char pseudo-hash matching Python's md5(cmd)[:12].
/// We approximate with a simple hex of SipHash since we can't pull md5 easily.
/// The key point is consistency within Rust; the API has its own Python MD5 key.
fn simple_hash(s: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    s.trim().hash(&mut h);
    format!("{:016x}", h.finish())[..12].to_string()
}

// ─────────────────────────────────────────────────────────────
// Session Registry (/tmp/ac.registry.json)
// ─────────────────────────────────────────────────────────────

fn register_session(pid: u32, session_id: &str, policy: Option<&str>, alias: Option<&str>) -> anyhow::Result<()> {
    let path = Path::new("/tmp/ac.registry.json");

    let mut registry = if path.exists() {
        let content = fs::read_to_string(path).unwrap_or_default();
        serde_json::from_str::<AcRegistry>(&content).unwrap_or(AcRegistry {
            sessions: HashMap::new(),
        })
    } else {
        AcRegistry {
            sessions: HashMap::new(),
        }
    };

    let now = chrono::Local::now().to_rfc3339();
    registry.sessions.insert(session_id.to_string(), RegistryEntry {
        pid,
        policy: policy.map(String::from),
        alias: alias.map(String::from),
        started_at: now,
    });

    let json = serde_json::to_string_pretty(&registry)?;
    fs::write(path, json)?;

    let policy_label = policy.unwrap_or("none");
    let alias_label = alias.unwrap_or("—");
    println!("[Registry] Registered: PID {} | Alias: {} | Policy: {}", pid, alias_label, policy_label);
    Ok(())
}

fn unregister_session(session_id: &str) -> anyhow::Result<()> {
    let path = Path::new("/tmp/ac.registry.json");
    if !path.exists() { return Ok(()); }

    let content = fs::read_to_string(path).unwrap_or_default();
    if let Ok(mut registry) = serde_json::from_str::<AcRegistry>(&content) {
        registry.sessions.remove(session_id);
        let json = serde_json::to_string_pretty(&registry)?;
        fs::write(path, json)?;
    }

    Ok(())
}

fn register_pid_legacy(pid: u32, session_id: &str) -> anyhow::Result<()> {
    let path = Path::new("/tmp/ac.watch");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{}:{}", pid, session_id)?;
    Ok(())
}

// ─────────────────────────────────────────────────────────────
// Session Report Printer
// ─────────────────────────────────────────────────────────────

fn print_session_report(session_id: &str, alias: Option<&str>) {
    let url = format!("http://127.0.0.1:8000/session/{}/close", session_id);

    let response = match ureq::post(&url).call() {
        Ok(resp) => resp,
        Err(_) => return,  // Notary offline — skip silently
    };

    let body_str = match response.into_string() {
        Ok(s) => s,
        Err(_) => return,
    };

    let body: serde_json::Value = match serde_json::from_str(&body_str) {
        Ok(v) => v,
        Err(_) => return,
    };

    let summary = match body.get("summary") {
        Some(s) => s,
        None => return,
    };

    let total    = summary.get("total_commands").and_then(|v| v.as_u64()).unwrap_or(0);
    let allowed  = summary.get("allowed").and_then(|v| v.as_u64()).unwrap_or(0);
    let warned   = summary.get("warned").and_then(|v| v.as_u64()).unwrap_or(0);
    let blocked  = summary.get("blocked").and_then(|v| v.as_u64()).unwrap_or(0);
    let clean    = body.get("clean").and_then(|v| v.as_bool()).unwrap_or(true);
    let policy   = body.get("policy").and_then(|v| v.as_str()).unwrap_or("none");

    if total == 0 {
        return;
    }

    let agent_name = alias.unwrap_or("Unknown Agent");
    let session_short = &session_id[..8];
    let w = 46usize;

    println!();
    println!("╔{}╗", "═".repeat(w));
    println!("║{:^width$}║", " SESSION AUDIT REPORT ", width = w);
    println!("╠{}╣", "═".repeat(w));
    println!("║  Agent:   {:<width$}  ║", truncate(agent_name, w - 14), width = w - 14);
    println!("║  Session: {}...{:<width$}  ║", session_short, "", width = w - 22);
    println!("║  Policy:  {:<width$}  ║", truncate(policy, w - 14), width = w - 14);
    println!("╠{}╣", "═".repeat(w));
    println!("║  Commands Analyzed: {:<width$}  ║", total, width = w - 24);
    println!("║    ✅ Allowed: {:<width$}  ║", allowed, width = w - 19);
    println!("║    ⚠️  Warned:  {:<width$}  ║", warned, width = w - 19);
    println!("║    🚫 Blocked: {:<width$}  ║", blocked, width = w - 19);
    println!("╠{}╣", "═".repeat(w));

    if clean {
        println!("║{:^width$}║", " ✅ CLEAN SESSION — No violations ", width = w);
    } else {
        println!("║  🚨 VIOLATIONS DETECTED:{}║", " ".repeat(w - 25));
        if let Some(violations) = body.get("violations").and_then(|v| v.as_array()) {
            for v in violations.iter().take(5) {
                let cmd    = v.get("cmd").and_then(|c| c.as_str()).unwrap_or("?");
                let action = v.get("action").and_then(|a| a.as_str()).unwrap_or("?");
                let risk   = v.get("risk").and_then(|r| r.as_str()).unwrap_or("?");
                let icon   = if action == "BLOCK" { "🚫" } else { "⚠️ " };
                println!("║  {} {} [{}] {}{}║",
                    icon, action, risk,
                    truncate(cmd, 22),
                    " ".repeat(w - 30 - truncate(cmd, 22).len()),
                );
            }
            if violations.len() > 5 {
                println!("║     ... and {} more {}║",
                    violations.len() - 5,
                    " ".repeat(w - 22 - (violations.len() - 5).to_string().len())
                );
            }
        }
    }

    println!("╚{}╝", "═".repeat(w));
    println!();
}

// ─────────────────────────────────────────────────────────────
// Utilities
// ─────────────────────────────────────────────────────────────

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}

fn urlencoding_simple(s: &str) -> String {
    s.chars().map(|c| match c {
        ' '  => "%20".to_string(),
        '&'  => "%26".to_string(),
        '='  => "%3D".to_string(),
        '?'  => "%3F".to_string(),
        '#'  => "%23".to_string(),
        '+'  => "%2B".to_string(),
        _    => c.to_string(),
    }).collect()
}

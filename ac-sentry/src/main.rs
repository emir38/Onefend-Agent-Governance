// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

use std::fs::{self, File};
use std::io::{self, BufRead};
use std::collections::HashMap;
use std::path::Path;
use log::{info, warn, error};
use tokio::signal;
use aya::{Ebpf, Btf, programs::{TracePoint, Lsm}, maps::{perf::AsyncPerfEventArray, Array, HashMap as BpfHashMap}, util::online_cpus};
use std::os::fd::AsRawFd;
use bytes::BytesMut;
use ac_ebpf_common::AcEvent;
use std::process::Command;
use std::sync::{Arc, Mutex};
use serde::Deserialize;

/// Session metadata resolved from the registry
#[derive(Clone, Debug)]
struct SessionInfo {
    session_id: String,
    policy: Option<String>,
}

/// JSON structure for /tmp/ac.registry.json
#[derive(Deserialize, Debug)]
struct AegisRegistry {
    sessions: HashMap<String, RegistryEntry>,
}

#[derive(Deserialize, Debug)]
struct RegistryEntry {
    pid: u32,
    policy: Option<String>,
    #[serde(default)]
    started_at: Option<String>,
}


mod notary_client;

/// Raw BPF syscall struct for BPF_MAP_UPDATE_ELEM
#[repr(C)]
struct BpfMapUpdateAttr {
    map_fd: u32,
    key: u64,
    value: u64,
    flags: u64,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    env_logger::init();
    info!("Agent Control Sentry starting [eBPF Direct Mode]");

    // 1. Load eBPF Bytecode
    let data = fs::read("./ebpf_probe")
        .expect("Failed to read ./ebpf_probe. Is the eBPF binary copied?");
        
    let mut bpf_ref = Ebpf::load(&data)?;

    // 1b. Resolve Kernel Offsets (Robust Method)
    info!("🔍 Resolving Kernel Offsets...");
    let (real_parent_offset, tgid_offset) = get_kernel_offsets();
    
    info!("   -> real_parent offset: {}", real_parent_offset);
    info!("   -> tgid offset: {}", tgid_offset);

    // Write to CONFIG map
    let mut config: Array<_, u32> = bpf_ref.map_mut("CONFIG").unwrap().try_into()?;
    config.set(0, real_parent_offset, 0)?;
    config.set(1, tgid_offset, 0)?;

    let bpf = Box::leak(Box::new(bpf_ref));

    // ========================================================
    // 2. DUAL-ENGINE ATTACHMENT
    //    Strategy: Load BOTH tracepoint AND LSM simultaneously.
    //    - Tracepoint: Detection + Async Notary analysis (always active)
    //    - LSM: Pre-emptive blocking via kernel BLOCKLIST (if supported)
    // ========================================================
    
    // --- 2a. Always load the Tracepoint (Reactive Defense) ---
    info!("🔄 Loading Tracepoint (Reactive Defense)...");
    let program: &mut TracePoint = if bpf.program_mut("aegis_sys_enter_execve").is_some() {
        bpf.program_mut("aegis_sys_enter_execve").unwrap().try_into()?
    } else {
        bpf.program_mut("tracepoint")
            .expect("Failed to find 'aegis_sys_enter_execve' or 'tracepoint'")
            .try_into()?
    };
        
    program.load()?;
    program.attach("syscalls", "sys_enter_execve")?;
    info!("Tracepoint attached (EVENTS map active). REACTIVE defense is ONLINE.");

    // --- 2b. Attempt to also load LSM (Pre-emptive Defense) ---
    let mut lsm_active = false;
    
    info!("Attempting to load LSM Hook (Pre-emptive Blocking)...");
    let btf = Btf::from_sys_fs().ok();
    if let Some(ref btf) = btf {
        if let Some(lsm_prog) = bpf.program_mut("aegis_lsm_bprm_check_security") {
            match lsm_prog.try_into() {
                Ok(program) => {
                    let program: &mut Lsm = program;
                    match program.load("bprm_check_security", btf) {
                        Ok(()) => {
                            match program.attach() {
                                Ok(_) => {
                                    info!("LSM Hook attached. PRE-EMPTIVE defense is ONLINE.");
                                    info!("   → Blocklist-based instant denial active.");
                                    lsm_active = true;
                                },
                                Err(e) => warn!("LSM attach failed: {}. Kernel may not have lsm=bpf.", e),
                            }
                        },
                        Err(e) => warn!("LSM load failed: {}. BPF_LSM not supported on this kernel.", e),
                    }
                },
                Err(_) => warn!("Invalid LSM program format.")
            }
        } else {
            warn!("LSM program not found in eBPF binary.");
        }
    } else {
        warn!("Could not load BTF. LSM not available.");
    }

    // Print defense mode summary
    if lsm_active {
        info!("══════════════════════════════════════════════════");
        info!("  DUAL-ENGINE MODE: Tracepoint + LSM");
        info!("  → Reactive: SIGSTOP/SIGKILL via Tracepoint");
        info!("  → Pre-emptive: EPERM via LSM Blocklist");
        info!("══════════════════════════════════════════════════");
    } else {
        info!("══════════════════════════════════════════════════");
        info!("  SINGLE-ENGINE MODE: Tracepoint Only");
        info!("  → Reactive: SIGSTOP/SIGKILL via Tracepoint");
        info!("  → LSM not available on this kernel");
        info!("══════════════════════════════════════════════════");
    }

    // ========================================================
    // 3. Take WATCHED_PIDS map ownership (if LSM is active)
    //    Use take_map() so we can dynamically update it from the event loop.
    // ========================================================
    let watched_pids: Option<Arc<Mutex<BpfHashMap<aya::maps::MapData, u32, u32>>>> = if lsm_active {
        match bpf.take_map("WATCHED_PIDS") {
            Some(map) => {
                match BpfHashMap::try_from(map) {
                    Ok(mut hm) => {
                        // Seed from ac.watch
                        let watch_path = Path::new("/tmp/ac.watch");
                        if watch_path.exists() {
                            if let Ok(file) = File::open(watch_path) {
                                let reader = io::BufReader::new(file);
                                for line in reader.lines().flatten() {
                                    if let Some((pid_str, _session)) = line.split_once(':') {
                                        if let Ok(pid) = pid_str.trim().parse::<u32>() {
                                            let _ = hm.insert(pid, 1, 0);
                                            info!("WATCHED PID {} added to LSM enforcement.", pid);
                                        }
                                    }
                                }
                            }
                        }
                        info!("WATCHED_PIDS map acquired for dynamic updates.");
                        Some(Arc::new(Mutex::new(hm)))
                    },
                    Err(e) => {
                        warn!("Could not open WATCHED_PIDS map: {}", e);
                        None
                    }
                }
            },
            None => None,
        }
    } else {
        None
    };

    // ========================================================
    // 4. Take BLOCKLIST map ownership (if LSM is active)
    //    take_map() removes it from bpf, giving us full ownership
    //    so it won't conflict with EVENTS borrow.
    // ========================================================
    let blocklist: Option<Arc<Mutex<BpfHashMap<aya::maps::MapData, [u8; 64], u32>>>> = if lsm_active {
        match bpf.take_map("BLOCKLIST") {
            Some(map) => {
                match BpfHashMap::try_from(map) {
                    Ok(hm) => {
                        info!("BLOCKLIST map acquired. Sentry can add blocked binaries.");
                        Some(Arc::new(Mutex::new(hm)))
                    },
                    Err(e) => {
                        warn!("Could not open BLOCKLIST map: {}", e);
                        None
                    }
                }
            },
            None => None,
        }
    } else {
        None
    };

    // ========================================================
    // 5. Setup PerfEventArray
    // ========================================================
    let mut events: AsyncPerfEventArray<_> = bpf.map_mut("EVENTS").unwrap().try_into()?;

    // ========================================================
    // 6. Process Events from all online CPUs
    // ========================================================
    let process_cache: Arc<Mutex<HashMap<u32, SessionInfo>>> = Arc::new(Mutex::new(HashMap::new()));
    
    for cpu_id in online_cpus().unwrap() {
        let mut buf = events.open(cpu_id, None)?;
        let cache_ref = process_cache.clone();
        let watched_ref = watched_pids.clone();
        
        tokio::spawn(async move {
            let mut buffers = (0..10).map(|_| BytesMut::with_capacity(1024)).collect::<Vec<_>>();
            
            loop {
                let events_result = buf.read_events(&mut buffers).await;
                match events_result {
                    Ok(read_count) => {
                        for i in 0..read_count.read {
                             let buf = &buffers[i];
                             if buf.len() < std::mem::size_of::<AcEvent>() { continue; }
                             
                             let ptr = buf.as_ptr() as *const AcEvent;
                             let event = unsafe { ptr.read_unaligned() };
                             
                             // Decode Command
                             let mut parts = Vec::new();
                             for i in 0..4 {
                                 let start = i * 64;
                                 if start + 64 > event.command.len() { break; }
                                 let slice = &event.command[start..start+64];
                                 let len = slice.iter().position(|&x| x == 0).unwrap_or(64);
                                 let s = String::from_utf8_lossy(&slice[..len]);
                                 let s_clean = s.trim();
                                 if !s_clean.is_empty() {
                                     parts.push(s_clean.to_string());
                                 }
                             }
                             let cmd_str = parts.join(" ");
                             
                            let pid = event.pid;
                             let ppid = event.ppid;
                             
                             // Resolve Session using captured PPID + Cache
                             let session_info_opt = resolve_session(ppid, &cache_ref);
                             
                             if let Some(session_info) = session_info_opt {
                                 let id_len = std::cmp::min(session_info.session_id.len(), 8);
                                 let short_sid = &session_info.session_id[0..id_len];
                                 let policy_label = session_info.policy.as_deref().unwrap_or("none");
                                 info!("DETECTED [SID:{} Policy:{}]: PID={} PPID={} CMD={}", short_sid, policy_label, pid, ppid, cmd_str);
                                 
                                 // LEARN: This PID is now part of this Session (inherit policy).
                                 {
                                     let mut cache = cache_ref.lock().unwrap();
                                     if cache.len() > 10000 { cache.clear(); }
                                     cache.insert(pid, session_info.clone());
                                 }
                                 
                                 // DYNAMIC LSM: Register this PID in WATCHED_PIDS so LSM enforces blocklist for it
                                 if let Some(ref wp) = watched_ref {
                                     if let Ok(mut map) = wp.lock() {
                                         let _ = map.insert(pid, 1, 0);
                                     }
                                 }
                                 
                                 // Check Notary: SIGSTOP → AI analysis → SIGCONT or SIGKILL
                                 // Every command is analyzed individually by AI.
                                 // Policy is passed for role-specific context in the LLM prompt.
                                 let _action = notary_client::check_command(
                                     pid,
                                     &cmd_str,
                                     &session_info.session_id,
                                     session_info.policy.as_deref(),
                                 ).await;
                             } else {
                                 // Only log non-noise unresolved events
                                 if !cmd_str.contains("/kill ") {
                                     warn!("UNRESOLVED [PID={} PPID={}]: CMD={}", pid, ppid, cmd_str);
                                 }
                             }
                        }
                    },
                    Err(_) => break,
                }
            }
        });
    }

    // 7. Keep Alive
    signal::ctrl_c().await?;
    info!("Exiting...");

    Ok(())
}

fn resolve_session(ppid: u32, cache: &Arc<Mutex<HashMap<u32, SessionInfo>>>) -> Option<SessionInfo> {
    if ppid == 0 { return None; }
    
    // 1. JSON Registry lookup (primary — professional format)
    if let Some(info) = lookup_registry_session(ppid) { return Some(info); }
    
    // 2. Legacy flat-file lookup (backward compat)
    if let Some(info) = lookup_file_session(ppid) { return Some(info); }
    
    // 3. Cache lookup (Inheritance — child processes inherit parent's session + policy)
    if let Ok(c) = cache.lock() {
        if let Some(info) = c.get(&ppid) {
            return Some(info.clone());
        }
    }
    
    None
}

/// Lookup session from JSON registry (/tmp/ac.registry.json)
fn lookup_registry_session(target_pid: u32) -> Option<SessionInfo> {
    let path = Path::new("/tmp/ac.registry.json");
    if !path.exists() { return None; }

    let content = fs::read_to_string(path).ok()?;
    let registry: AegisRegistry = serde_json::from_str(&content).ok()?;

    for (session_id, entry) in &registry.sessions {
        if entry.pid == target_pid {
            return Some(SessionInfo {
                session_id: session_id.clone(),
                policy: entry.policy.clone(),
            });
        }
    }

    None
}

/// Legacy lookup from flat file (/tmp/ac.watch) — backward compat
fn lookup_file_session(target_pid: u32) -> Option<SessionInfo> {
    let path = Path::new("/tmp/ac.watch");
    if !path.exists() { return None; }

    if let Ok(file) = File::open(path) {
        let reader = io::BufReader::new(file);
        for line in reader.lines() {
            if let Ok(l) = line {
                if let Some((pid_str, session_uuid)) = l.split_once(':') {
                    if let Ok(pid) = pid_str.trim().parse::<u32>() {
                        if pid == target_pid {
                            return Some(SessionInfo {
                                session_id: session_uuid.trim().to_string(),
                                policy: None,
                            });
                        }
                    }
                } else if let Ok(pid) = l.trim().parse::<u32>() {
                    if pid == target_pid {
                        return Some(SessionInfo {
                            session_id: "LEGACY_SESSION".to_string(),
                            policy: None,
                        });
                    }
                }
            }
        }
    }
    None
}

use std::io::BufReader;

fn get_kernel_offsets() -> (u32, u32) {
    info!("🔍 Resolving Kernel Offsets via 'bpftool' (Text Parsing)...");
    
    let child = Command::new("bpftool")
        .args(&["btf", "dump", "file", "/sys/kernel/btf/vmlinux"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to execute bpftool");

    let reader = BufReader::new(child.stdout.expect("Failed to capture stdout"));
    
    let mut in_task_struct = false;
    let mut real_parent_offset = 0;
    let mut tgid_offset = 0;

    for line_res in reader.lines() {
        let line = line_res.unwrap_or_default();
        let trim = line.trim();
        
        if trim.contains("STRUCT 'task_struct'") {
            in_task_struct = true;
            continue;
        }
        
        if in_task_struct {
            if line.starts_with('[') {
                break; 
            }
            
            if trim.starts_with("'real_parent'") {
                real_parent_offset = parse_bits_offset(trim);
            } else if trim.starts_with("'tgid'") {
                tgid_offset = parse_bits_offset(trim);
            }
        }
    }

    if real_parent_offset == 0 {
        panic!("Failed to resolve 'real_parent' offset from BTF.");
    }

    (real_parent_offset, tgid_offset)
}

fn parse_bits_offset(line: &str) -> u32 {
    for part in line.split_whitespace() {
        if part.starts_with("bits_offset=") {
            let val_str = part.trim_start_matches("bits_offset=");
            let bits: u32 = val_str.parse().expect("Failed to parse bits_offset number");
            return bits / 8;
        }
    }
    0
}

// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 Emir Ataide

#![no_std]
#![no_main]
#![allow(static_mut_refs)]

use aya_ebpf::{
    macros::{map, tracepoint, lsm},
    maps::{PerfEventArray, PerCpuArray, Array, HashMap},
    programs::{TracePointContext, LsmContext},
    helpers::{bpf_probe_read_user, bpf_probe_read_user_str_bytes, bpf_get_current_task, bpf_probe_read_kernel},
    EbpfContext,
};
use ac_ebpf_common::AcEvent;

// ============================================================
// SHARED MAPS
// ============================================================

// Map for Configuration: [0] = real_parent_offset, [1] = tgid_offset
#[map]
static mut CONFIG: Array<u32> = Array::with_max_entries(2, 0);

// Event output channel (shared by Tracepoint AND LSM)
#[map]
static mut EVENTS: PerfEventArray<AcEvent> = PerfEventArray::new(0);

// Scratch space for building events without blowing the stack
#[map]
static mut EVENT_HEAP: PerCpuArray<AcEvent> = PerCpuArray::with_max_entries(1, 0);

// ============================================================
// LSM-SPECIFIC MAPS
// ============================================================

/// BLOCKLIST: Key = binary path (first 64 bytes), Value = 1 (blocked)
/// Sentry populates this map when the Notary returns a BLOCK verdict.
/// The LSM hook checks this map synchronously to deny execution.
#[map]
static mut BLOCKLIST: HashMap<[u8; 64], u32> = HashMap::with_max_entries(256, 0);

/// WATCHED_PIDS: Key = PID (tgid), Value = 1 (under governance)
/// Sentry populates this with PIDs from ac.watch sessions.
/// LSM only enforces blocklist for watched PIDs to avoid system-wide impact.
#[map]
static mut WATCHED_PIDS: HashMap<u32, u32> = HashMap::with_max_entries(4096, 0);

// ============================================================
// PROGRAM 1: TRACEPOINT (Reactive Detection + Async Analysis)
// Always active. Captures events and sends to Sentry for Notary analysis.
// ============================================================

#[tracepoint]
pub fn aegis_sys_enter_execve(ctx: TracePointContext) -> u32 {
    let current_pid_tgid = ctx.tgid();
    
    let event_ptr = unsafe { EVENT_HEAP.get_ptr_mut(0).ok_or(0).unwrap_or(core::ptr::null_mut()) };
    if event_ptr.is_null() { return 0; }
    
    let event = unsafe { &mut *event_ptr };
    
    event.pid = current_pid_tgid;
    event.ppid = 0; 
    event.cmd_len = 256;
    
    // CRITICAL: Zero out the command buffer
    for i in 0..256 {
        event.command[i] = 0;
    }

    // --- Dynamic PPID Capture ---
    let real_parent_offset = unsafe { CONFIG.get(0).unwrap_or(&0) };
    let tgid_offset = unsafe { CONFIG.get(1).unwrap_or(&0) };

    if *real_parent_offset != 0 && *tgid_offset != 0 {
        unsafe {
            let task = bpf_get_current_task();
            
            let real_parent_ptr_addr = (task as usize + *real_parent_offset as usize) as *const *const u8;
            let mut real_parent_ptr: *const u8 = core::ptr::null();
            
            if bpf_probe_read_kernel(real_parent_ptr_addr as *const _).map(|p| real_parent_ptr = p).is_ok() {
                if !real_parent_ptr.is_null() {
                    let tgid_ptr_addr = (real_parent_ptr as usize + *tgid_offset as usize) as *const u32;
                    let mut ppid: u32 = 0;
                    if bpf_probe_read_kernel(tgid_ptr_addr as *const _).map(|v| ppid = v).is_ok() {
                        event.ppid = ppid;
                    }
                }
            }
        }
    }

    let filename_ptr: u64 = unsafe { 
        match ctx.read_at(16) { Ok(p) => p, Err(_) => return 0 } 
    };

    let _ = unsafe { 
        bpf_probe_read_user_str_bytes(filename_ptr as *const u8, &mut event.command[0..64]) 
    };

    let argv_ptr: u64 = unsafe { 
        match ctx.read_at(24) { Ok(p) => p, Err(_) => 0 } 
    };

    if argv_ptr != 0 {
        for i in 1..4 { 
            let start = i * 64;
            let end = start + 64;
            
            if start >= 256 || end > 256 { break; }
             
            let arg_ptr_addr = argv_ptr + (i as u64 * 8);
            let arg_ptr: u64 = unsafe {
                match bpf_probe_read_user(arg_ptr_addr as *const u64) { Ok(p) => p, Err(_) => 0 }
            };
             
            if arg_ptr == 0 { break; }

            let _ = unsafe { 
                bpf_probe_read_user_str_bytes(arg_ptr as *const u8, &mut event.command[start..end]) 
            };
        }
    }

    unsafe { EVENTS.output(&ctx, event, 0); }
    0
}

// ============================================================
// PROGRAM 2: LSM (Pre-emptive Blocking via Kernel Blocklist)
// Runs synchronously BEFORE the process starts.
// Checks the BLOCKLIST map populated by Sentry.
// ============================================================

#[lsm(hook = "bprm_check_security")]
pub fn aegis_lsm_bprm_check_security(ctx: LsmContext) -> i32 {
    match try_lsm_check(&ctx) {
        Ok(ret) => ret,
        Err(_) => 0, // On error, fail-open (allow)
    }
}

#[inline(always)]
fn try_lsm_check(ctx: &LsmContext) -> Result<i32, i64> {
    // NOTE: We do NOT check WATCHED_PIDS here. The LSM hook fires BEFORE
    // the tracepoint, so new PIDs are never in WATCHED_PIDS yet.
    // Instead, we enforce the BLOCKLIST globally. This is safe because
    // the BLOCKLIST only contains binaries explicitly flagged by the AI
    // Notary as malicious — they shouldn't run anywhere on the system.

    // 2. Read linux_binprm->filename
    //    In the LSM hook bprm_check_security, the first argument is *linux_binprm.
    //    linux_binprm.filename is at a dynamic offset, but typically the 
    //    `interp` field (the resolved interpreter/binary path) is what we want.
    //    We read the first argument (bprm pointer) from the context.
    let bprm: *const u8 = ctx.arg(0);
    if bprm.is_null() {
        return Ok(0);
    }

    // linux_binprm.filename is a pointer whose offset varies by kernel version.
    // Kernel 6.17: BTF shows 'filename' bits_offset=768 → 768/8 = 96 bytes.
    // TODO: Resolve this dynamically via BTF in Sentry and pass via CONFIG map.
    const FILENAME_OFFSET: usize = 96;
    
    let filename_ptr_addr = (bprm as usize + FILENAME_OFFSET) as *const *const u8;
    let filename_ptr: *const u8 = unsafe { 
        match bpf_probe_read_kernel(filename_ptr_addr as *const _) {
            Ok(p) => p,
            Err(_) => return Ok(0),
        }
    };

    if filename_ptr.is_null() {
        return Ok(0);
    }

    // 3. Read filename into a fixed-size key buffer using bpf_probe_read_kernel
    let mut key: [u8; 64] = match unsafe { bpf_probe_read_kernel(filename_ptr as *const [u8; 64]) } {
        Ok(v) => v,
        Err(_) => return Ok(0),
    };

    // 4. CRITICAL: Zero out all bytes after the null terminator.
    //    bpf_probe_read_kernel reads exactly 64 bytes, but after the string's
    //    null terminator there's random kernel memory. The BLOCKLIST keys from
    //    userspace have trailing zeros, so we must match that format.
    let mut found_null = false;
    let mut i: usize = 0;
    while i < 64 {
        if found_null {
            key[i] = 0;
        } else if key[i] == 0 {
            found_null = true;
        }
        i += 1;
    }

    // 5. Check BLOCKLIST
    let blocked = unsafe { BLOCKLIST.get(&key) };
    if let Some(&verdict) = blocked {
        if verdict == 1 {
            return Ok(-1); // -EPERM
        }
    }

    // 6. Not in blocklist -> Allow
    Ok(0)
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe { core::hint::unreachable_unchecked() }
}

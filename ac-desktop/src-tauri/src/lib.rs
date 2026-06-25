// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

use sysinfo::System;
use std::os::unix::net::UnixStream;
use std::io::Write;

#[derive(serde::Serialize)]
struct ProcessEntry {
    pid: u32,
    name: String,
    memory_mb: u64,
}

#[tauri::command]
fn monitor_pid(pid: u32) -> String {
    let socket_path = "/tmp/onefend.sock";
    match UnixStream::connect(socket_path) {
        Ok(mut stream) => {
            let command = format!("WATCH:{}", pid);
            match stream.write_all(command.as_bytes()) {
                Ok(_) => format!("Success: Sent WATCH intent for PID {}", pid),
                Err(e) => format!("Error: Failed to write to IPC socket: {}", e),
            }
        }
        Err(e) => format!("Error: Could not connect to Sentry daemon. Is it running as root? ({})", e),
    }
}

#[tauri::command]
fn get_running_processes() -> Vec<ProcessEntry> {
    let mut sys = System::new_all();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let my_pid = std::process::id();
    let mut grouped_processes: std::collections::HashMap<String, ProcessEntry> = std::collections::HashMap::new();

    // NOISE: Strict filtering of non-user system processes
    // This list is the result of deep forensic analysis of standard Linux/Gnome environments.
    let ignore_substrings = [
        // Kernel & Hardware
        "systemd", "kworker", "init", "dmcrypt", "ecryptfs", "hwrng", "cpuhp", "rcu_", "irq/", 
        "migration", "watchdog", "card1-crtc", "ksoftirqd", "kcompactd", "khugepaged",
        "idle_inject", "oom_", "kdev", "bio_", "kauditd", "scsi_eh", "kerneloops", 
        "kthreadd", "ksmd", "kswapd", "krfcommd", "khungtaskd", "jbd2", "psimon", "usb-storage", // New Kernel
        
        // GNOME Core & Services
        "gnome", "gjs", "mutter", "dconf", "goa-", "gvfs", "gsd-", "evolution", "ibus", 
        "at-spi", "colord", "accounts-daemon", "upower", "polkit", "geoclue", "rtkit", 
        "packagekit", "udisks", "wpa_supplicant", "avahi", "cups", "bluetooth", "gcr-",
        "tracker", "wireplumber", "pipewire", "pulseaudio", "alsactl", "gdm", "fwupd", // New Services
        "sd-", "rsyslog", "cron", "ModemManager", "power-profiles-", "switcheroo",
        
        // Graphics & Interface (X11/Wayland)
        "Xorg", "Xwayland", "wayland", "plymouth", "dbus", "kwin", "plasma",
        "xdg-", "VBlank", "Signal", "Monitor", "Xwayla", "Core:", 
        
        // Container Infrastructure (Usually user wants to see the container, not the engine)
        "dockerd", "containerd", "docker-proxy", "podman", "conmon", "snap", "flatpak",
        
        // Browser/Electron Internals & Generic Threads
        "ThreadPool", "Compositor", "Viz", "Utility", "gpu-process", "broker", "Privileged", 
        "Isolated", "Web Content", "Socket", "Gpu", "Renderer", "Extension", "Network", 
        "Audio", "Video", "Bio", "Cache", "Sandbox", "Zygote", "Watcher", "manager", 
        "monitor", "tracer", "crashpad", "MemoryInfra", "PerfettoTrace", "DedicatedWorker",
        "JS Helper", "V8Worker", "libuv-worker", "CrShutdown", "Bluez", "pw-", "KMS",
        "ReceiveQueue", "Thread", "Worker", "helper", "service", "daemon",
        "gmain", "pool", "threaded-ml", "WebKit", "cleanup", "persistent", "background",
        "Storage", "ebsiteDataStore", "EventDispatcher", "rruptDispatcher", "CryptoQueue",
        "erialBackground", "module-rt", "SPARQL", "fuse", "timer", "probing-thread",
        "Delayed", "udev", "in:im", "javalloc", "jemalloc", "rs:", // New Random
        
        // Self (Recursive filtering)
        "ac-desktop", "ac-sentry", "tauri", "registry", "aegis-", 
        
        // Random Noise
        "bash", "sh", "zsh", "fish", "sudo", "su", "update-notifier", "sleep", "cat", "npm"
    ];

    for (pid, process) in sys.processes() {
        if pid.as_u32() == my_pid { continue; }
        
        let cmd = process.cmd();
        // Safe conversion including spaces in paths
        let cmd_str = cmd.iter()
            .map(|s| s.to_string_lossy().to_string())
            .collect::<Vec<String>>()
            .join(" ");

        let raw_name = process.name().to_string_lossy().to_string();

        // 🛡️ LEVEL 1: COMMAND LINE FILTER (Technical Noise)
        if cmd_str.contains("--type=") || 
           cmd_str.contains("extensions/") || 
           cmd_str.contains("node_modules") || 
           cmd_str.contains("crashpad") || 
           cmd_str.contains("lib/tsserver") ||
           cmd_str.contains("typingsInstaller") ||
           cmd_str.contains("/proc/self/exe") {
            continue;
        }
        
        // 🗑️ CLEANING NAME based on Binary Path (Normalization)
        let mut clean_name = raw_name.clone();
        
        // Map simplified names from binary paths
        if cmd_str.contains("/antigravity") { clean_name = "Antigravity".to_string(); }
        else if cmd_str.contains("/spotify") { clean_name = "Spotify".to_string(); }
        else if cmd_str.contains("/code") || cmd_str.contains("/Code") { clean_name = "VS Code".to_string(); }
        else if cmd_str.contains("/cursor") { clean_name = "Cursor".to_string(); }
        else if cmd_str.contains("discord") || cmd_str.contains("Discord") { clean_name = "Discord".to_string(); }
        else if cmd_str.contains("chrome") { clean_name = "Chrome".to_string(); }
        else if cmd_str.contains("node") { clean_name = "Node.js".to_string(); }
        else if cmd_str.contains("python") { clean_name = "Python".to_string(); }

        // Sanitize truncated names as fallback
        if clean_name.to_lowercase().starts_with("antigrav") { clean_name = "Antigravity".to_string(); }
        
        // 🛡️ LEVEL 2: SEMANTIC BLOCKLIST (The "Great Purge")
        // Check if ANY of the ignore substrings are in the raw name OR the clean name
        // EXCEPT if it is a whitelisted app like Antigravity
        let is_whitelisted = clean_name.eq("Antigravity") || clean_name.eq("VS Code") || clean_name.eq("Cursor");
        
        let is_noise = ignore_substrings.iter().any(|noise| 
            (raw_name.contains(noise) || clean_name.contains(noise)) 
        );

        if is_noise && !is_whitelisted { continue; }
        
        // Only show if it looks like a real app
        if clean_name.len() < 2 { continue; }

        let mem_mb = process.memory() / 1024 / 1024;
        
        grouped_processes.entry(clean_name.clone())
            .and_modify(|e| {
                e.memory_mb += mem_mb; 
                if pid.as_u32() < e.pid { 
                     e.pid = pid.as_u32(); 
                }
            })
            .or_insert(ProcessEntry {
                pid: pid.as_u32(),
                name: clean_name,
                memory_mb: mem_mb,
            });
    }

    let mut result: Vec<ProcessEntry> = grouped_processes.into_values().collect();
    result.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb));
    result.into_iter().take(50).collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_running_processes, monitor_pid])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

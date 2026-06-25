# Testing Guide — Sprint 3.2: Adaptive Defense (Dual-Engine)

## Prerequisites

Verify that BPF LSM is active:
```bash
cat /sys/kernel/security/lsm
# Must include "bpf" in the list
```

---

## Step 1: Build Everything

```bash
# 1a. Build the eBPF probe
cd ac-ebpf
cargo build -p ac-ebpf

# 1b. Copy the compiled probe to the Sentry directory
cp target/debug/build/ac-ebpf-cdbe235d665698f5/out/aya-build/target/ac-ebpf-ebpf/bpfel-unknown-none/release/ac-ebpf ../ac-sentry/ebpf_probe

# NOTE: If the directory hash changed, find it with:
# find target -name "ac-ebpf" -path "*/bpfel-*" | head -1

# 1c. Build the Sentry
cd ac-sentry
cargo build

# 1d. Build the CLI
cd ac-cli
cargo build

# 1e. Build the Gateway
cd ac-gateway
cargo build
```

---

## Step 2: Launch the Components (4 terminals)

### Terminal 1 — Onefend Notary (AI brain)
```bash
cd ac-core
# If you don't have the venv:
# python3 -m venv venv && source venv/bin/activate && pip install fastapi uvicorn groq

source venv/bin/activate
python3 src/server.py
# Should display: Uvicorn running on http://0.0.0.0:8000
```

### Terminal 2 — Onefend Sentry (eBPF + enforcement)
```bash
cd ac-sentry
sudo ./target/debug/ac-sentry

# SUCCESS if you see:
# Onefend Sentry Starting [eBPF Direct Mode]
# Loading Tracepoint (Reactive Defense)...
# Tracepoint Attached. REACTIVE defense is ONLINE.
# LSM Hook Attached! PRE-EMPTIVE defense is ONLINE.
# ══════════════════════════════════════════════════
#   DUAL-ENGINE MODE: Tracepoint + LSM
# ══════════════════════════════════════════════════

# If you see SINGLE-ENGINE MODE, the LSM failed to load.
# Check that "bpf" is in: cat /sys/kernel/security/lsm
```

### Terminal 3 — Onefend Gateway (API proxy)
```bash
cd ac-gateway
./target/debug/ac-gateway
# Should display: Onefend Gateway listening on 0.0.0.0:3000
```

### Terminal 4 — Your test terminal
This is the terminal where you will run the test commands.

---

## Step 3: Basic Test — Verify Tracepoint

In **Terminal 4**, run simple commands directly to see if the Sentry detects them:

```bash
# First, register a PID manually for a quick test
echo "$$:TEST_SESSION_001" > /tmp/ac.watch

# Now any child of this shell will be monitored
ls /tmp
whoami
```

In **Terminal 2 (Sentry)** you should see:
```
DETECTED [SID:TEST_SES]: PID=12345 PPID=12344 CMD=/usr/bin/ls /tmp
Consulting Notary for PID 12345 (CMD: /usr/bin/ls /tmp)
Verdict Received: ALLOW (Risk: LOW)
```

---

## Step 4: Test with Onefend CLI (Full Session)

In **Terminal 4**:

```bash
cd ac-cli

# Launch a shell governed by Onefend
./target/debug/ac-cli run -- bash

# You are now INSIDE a governed shell.
# Everything you run will be intercepted by the Sentry.
```

Inside the governed shell, try:
```bash
# Safe command (should pass)
echo "hello world"

# Command that the Notary should analyze
cat /etc/passwd

# More suspicious command
curl http://example.com

# Exit the governed shell
exit
```

In **Terminal 2 (Sentry)** you should see each command being detected,
sent to the Notary, and each verdict (ALLOW/WARN/BLOCK).

---

## Step 5: Blocking Test (SIGKILL)

To test that blocking works, you need the Notary to return BLOCK.
This depends on the Notary configuration and the AI.

Inside the governed shell:
```bash
# Commands that should typically be blocked:
rm -rf /tmp/test_file    # Recursive deletion
chmod 777 /etc/shadow     # Permission change on sensitive files
```

If the Notary returns BLOCK, in the **Sentry** you will see:
```
BLOCKING PID 12345 (Verdict: DENY)
BLOCKLIST UPDATED: '/usr/bin/rm' added to kernel pre-emptive blocklist!
```

---

## Step 6: LSM Pre-emptive Test (The Dual-Engine magic)

**This is the most important test:**

After a binary was BLOCKED in Step 5 (and added to the BLOCKLIST),
try running the SAME binary again:

```bash
# If in the previous step '/usr/bin/rm' was blocked:
rm -rf /tmp/something
```

This time, instead of SIGSTOP -> Notary -> SIGKILL (reactive),
the **LSM will block it INSTANTLY** before the process even exists.

The shell should display:
```
bash: /usr/bin/rm: Operation not permitted
```

And in the Sentry you should NOT see Notary logs for this command,
because the kernel rejected it before the tracepoint could capture it.

**That is PRE-EMPTIVE blocking!**

---

## Step 7: Cleanup

```bash
# Stop all components with Ctrl+C in each terminal

# Clean up the watchlist
rm /tmp/ac.watch
```

---

## Validation Summary

| # | Test | Expected Result |
|:--|:-----|:----------------|
| 1 | Sentry starts | Displays **DUAL-ENGINE MODE** |
| 2 | Simple command (ls) | Detected -> Notary -> ALLOW |
| 3 | Suspicious command | Detected -> Notary -> BLOCK -> SIGKILL |
| 4 | Same command again | **LSM blocks INSTANTLY** (no Notary) |
| 5 | Fallback without LSM | If you disable `bpf` from the kernel -> SINGLE-ENGINE MODE works |

---

## Troubleshooting

**"Failed to read ./ebpf_probe"**
-> Copy the compiled eBPF probe to the Sentry directory (Step 1b).

**"SINGLE-ENGINE MODE" when you expected DUAL**
-> Verify: `cat /sys/kernel/security/lsm` must include `bpf`.

**"Notary unreachable. Defaulting to ALLOW"**
-> Make sure the Notary (Terminal 1) is running on port 8000.
-> Verify: `curl http://127.0.0.1:8000/docs`

**Commands are not detected**
-> Verify that Terminal 4 has a PID registered in `/tmp/ac.watch`.
-> Or use `ac-cli run -- bash` to create a session automatically.

**The Notary does not block anything**
-> This depends on the AI (Groq/Llama-3). If GROQ_API_KEY is not configured,
   the Notary may fail silently. Verify with:
   `echo $GROQ_API_KEY`

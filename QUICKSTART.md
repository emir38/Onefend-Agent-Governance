# Onefend - Complete Getting Started Guide

This guide will walk you through going from zero to a fully functional Onefend setup with the real-time dashboard.

**Estimated time**: 10-15 minutes

---

## Prerequisites

Before you begin, verify that you have the following installed:

```bash
# Check versions
rustc --version    # Must be 1.70+
cargo --version
node --version     # Must be 18+
npm --version
python3 --version  # Must be 3.8+
```

You will also need:
- Linux with kernel 5.8+ (required for eBPF)
- sudo permissions (required to run eBPF)
- Groq API Key (free at https://console.groq.com)

---

## Step 1: Build the eBPF Probe

The eBPF probe is the component that intercepts syscalls at the kernel level.

```bash
# Navigate to the eBPF directory
cd ac-ebpf

# Build the probe (you only need to do this once)
cargo build --release

# Verify it compiled correctly
find target -name "ac-ebpf" -type f | grep bpfel-unknown-none
```

**Expected**: You should see an `ac-ebpf` file of several KB.

---

## Step 2: Build the Sentry (Rust Backend)

The Sentry is the user-space controller that manages the eBPF probe and the WebSocket server.

```bash
# Navigate to the Sentry directory
cd ac-sentry

# Copy the compiled eBPF probe (automatically finds the correct path)
EBPF_PATH=$(find ../ac-ebpf/target -name "ac-ebpf" -type f | grep bpfel-unknown-none | head -1)
cp $EBPF_PATH ebpf_probe

# Verify it was copied
ls -lh ebpf_probe

# Build the Sentry (WITHOUT sudo)
cargo build

# Verify it compiled
ls -lh target/debug/ac-sentry
```

**Expected**: You should see the `ac-sentry` binary at ~80-90 MB.

**Note**: We build WITHOUT sudo to avoid issues with Cargo.lock.

---

## Step 3: Configure the Notary (AI Brain)

The Notary is the Python service that analyzes commands using AI (Groq/Llama-3).

```bash
# Navigate to the Core directory
cd ac-core

# Create a virtual environment (first time only)
python3 -m venv venv

# Activate the virtual environment
source venv/bin/activate

# Install dependencies (first time only)
pip install -r requirements.txt

# Set your Groq API Key
export GROQ_API_KEY="gsk_your_api_key_here"

# Verify the API key is set
echo $GROQ_API_KEY
```

**Expected**: You should see your API key printed.

**Important**: Keep your API key somewhere safe. You can add it to your `~/.bashrc` so you don't have to export it every time:

```bash
echo 'export GROQ_API_KEY="gsk_your_api_key_here"' >> ~/.bashrc
```

---

## Step 4: Install Dashboard Dependencies

The dashboard is a Tauri application (React + Rust) that displays events in real time.

```bash
# Navigate to the desktop directory
cd ac-desktop

# Install Node dependencies (first time only)
npm install

# Verify it installed correctly
ls -d node_modules
```

**Expected**: You should see the `node_modules` directory created.

---

## Step 5: Run Onefend (3 Terminals)

Now we will run all 3 components. You will need **3 open terminals**.

### Terminal 1: Sentry (eBPF Backend)

```bash
cd ac-sentry

# Run with sudo (required for eBPF)
sudo ./target/debug/ac-sentry
```

**Expected**:
```
🛡️ Onefend Sentry Starting [eBPF Direct Mode]
🔍 Resolving Kernel Offsets...
   -> real_parent offset: 1128
   -> tgid offset: 1068
🦅 eBPF Probe Attached (EVENTS map active).
🌐 WebSocket Server listening on 127.0.0.1:9001
```

You will then see many `UNRESOLVED` messages -- this is normal. These are system processes that are not being supervised.

**Checkpoint**: The Sentry is running when you see "WebSocket Server listening".

---

### Terminal 2: Notary (AI Brain)

```bash
cd ac-core

# Activate the virtual environment
source venv/bin/activate

# Make sure the API key is set
export GROQ_API_KEY="gsk_your_api_key_here"

# Start the server
python src/server.py
```

**Expected**:
```
INFO:     Started server process [12345]
INFO:     Waiting for application startup.
INFO:     Application startup complete.
INFO:     Uvicorn running on http://127.0.0.1:8000 (Press CTRL+C to quit)
```

**Checkpoint**: The Notary is running when you see "Uvicorn running".

---

### Terminal 3: Dashboard (UI)

```bash
cd ac-desktop

# Run in development mode
npm run tauri dev
```

**Expected**: 
- The code will compile (this may take 1-2 minutes the first time)
- A window will open with the Onefend dashboard

**Checkpoint**: The dashboard is running when you see the window open.

---

## Step 6: Verify Everything Works

### 6.1 Verify WebSocket Connection

In the dashboard:
1. Go to the **"Event Stream"** tab
2. Look at the upper-left corner
3. You should see **"connected"** in green

If it says "disconnected" or "error":
- Verify that the Sentry is running (Terminal 1)
- Verify that port 9001 is open: `netstat -tulpn | grep 9001`

### 6.2 Verify Services

```bash
# In a new terminal (Terminal 4)

# Verify Sentry
ps aux | grep ac-sentry

# Verify Notary
curl http://127.0.0.1:8000/health

# Verify WebSocket
netstat -tulpn | grep 9001
```

**Expected**: All services should respond correctly.

---

## Step 7: Generate Test Events

Now we will generate events to see the dashboard in action.

### 7.1 Register a Process for Supervision

```bash
# In Terminal 4 (or a new terminal)

# Get the PID of your current shell
echo $$

# Register this PID with a unique session ID
echo "$$:test-session-$(uuidgen)" > /tmp/ac.watch

# Verify it was registered
cat /tmp/ac.watch
```

**Expected**: You should see something like `12345:test-session-a1b2c3d4-...`

### 7.2 Run Test Commands

Now, in the **same terminal** where you registered the PID, run:

```bash
# Safe command (should be ALLOWED - green)
ls -la

# Read command (should be ALLOWED - green)
cat /etc/hostname

# "Dangerous" command (should be BLOCKED - red)
rm -rf /tmp/archivo-que-no-existe-aegis-test
```

### 7.3 View Events in the Dashboard

In the dashboard:
1. Go to the **"Event Stream"** tab
2. You should see events appearing in real time:
   - **Detected** (blue): Command intercepted
   - **Allowed** (green): Command permitted by the Notary
   - **Blocked** (red): Command blocked and terminated

### 7.4 Test Filters

In the dashboard:
1. Click **"Detected"** -- You will only see detected events
2. Click **"Allowed"** -- You will only see allowed events
3. Click **"Blocked"** -- You will only see blocked events
4. Click **"All"** -- You will see all events

---

## Step 8: Test Process Monitor

1. In the dashboard, go to the **"Process Monitor"** tab
2. You will see a list of running processes
3. Find your `bash` or `zsh` process
4. Click **"Watch"**
5. The button should change to **"Watching"** (green)
6. Run commands in a terminal
7. Go to the "Event Stream" tab to see the events

---

## Success

If you made it this far, Onefend is fully operational. You should have:

- Sentry intercepting syscalls with eBPF
- Notary analyzing commands with AI
- Dashboard displaying events in real time
- Filters working correctly
- Process Monitor registering processes

---

## Troubleshooting

### Problem: WebSocket Does Not Connect

**Symptoms**: Dashboard shows "disconnected" or "error"

**Solutions**:
```bash
# Verify the Sentry is running
ps aux | grep ac-sentry

# Verify port 9001
netstat -tulpn | grep 9001

# Restart the Sentry
# In Terminal 1: Ctrl+C
sudo ./target/debug/ac-sentry
```

---

### Problem: No Events Appearing

**Symptoms**: Dashboard is connected but does not show events

**Solutions**:
```bash
# Verify the watch file exists
cat /tmp/ac.watch

# Verify you are running commands in the correct terminal
# (the same one where you ran echo $$ > /tmp/ac.watch)

# Check the Sentry logs in Terminal 1
# You should see lines like:
# ⚡ DETECTED [SID:test-ses]: PID=12345 PPID=12344 CMD=ls -la
```

---

### Problem: Notary Not Responding

**Symptoms**: Events stay in "Detected" and never transition to "Allowed" or "Blocked"

**Solutions**:
```bash
# Verify the Notary is running
curl http://127.0.0.1:8000/health

# Verify the API key
echo $GROQ_API_KEY

# Check the Notary logs in Terminal 2
# You should see incoming requests

# Restart the Notary
# In Terminal 2: Ctrl+C
source venv/bin/activate
export GROQ_API_KEY="your-key"
python src/server.py
```

---

### Problem: Cargo.lock Compilation Error

**Symptoms**: `error: lock file version 4 requires -Znext-lockfile-bump`

**Solution**:
```bash
cd ac-sentry

# Delete the Cargo.lock
rm Cargo.lock

# Rebuild
cargo build

# Run with sudo using the binary directly
sudo ./target/debug/ac-sentry
```

---

### Problem: Dashboard Does Not Open

**Symptoms**: `npm run tauri dev` fails or does not open a window

**Solutions**:
```bash
cd ac-desktop

# Clean and reinstall
rm -rf node_modules dist
npm install

# Try again
npm run tauri dev

# If the issue persists, check the terminal logs
```

---

## Next Steps

Now that Onefend is running, you can:

1. **Experiment**: Run different commands and observe how the Notary analyzes them
2. **Monitor Agents**: Register real AI agent processes for supervision
3. **Implement Human-in-the-Loop**: Add a modal to request user permission
4. **Advance to Sprint 3.1**: Implement the Dual-Layer Gateway

---

## Additional Help

If you run into problems:

1. **Check the logs** for each component in their respective terminals
2. **Consult the documentation**:
   - `ARCHITECTURE.md` - System architecture
   - `ROADMAP.md` - Development plan
   - `PROJECT_STATUS.md` - Current status
   - `docs/SPRINT_3.0_COMPLETION.md` - Implementation details
3. **Verify requirements**: Make sure you have the correct versions of Rust, Node, and Python

---

## Quick Reference Commands

```bash
# Start Onefend (3 terminals)
# Terminal 1:
cd ac-sentry && sudo ./target/debug/ac-sentry

# Terminal 2:
cd ac-core && source venv/bin/activate && python src/server.py

# Terminal 3:
cd ac-desktop && npm run tauri dev

# Register a process for supervision (Terminal 4):
echo "$$:test-$(uuidgen)" > /tmp/ac.watch

# Verify services:
ps aux | grep ac-sentry
curl http://127.0.0.1:8000/health
netstat -tulpn | grep 9001
```

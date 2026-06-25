# Onefend - Verification Checklist

Use this checklist to make sure everything is set up correctly.

---

## Prerequisites

```bash
# Run these commands and verify the versions:

rustc --version
# Expected: rustc 1.70.0 or higher

cargo --version  
# Expected: cargo 1.70.0 or higher

node --version
# Expected: v18.0.0 or higher

npm --version
# Expected: 8.0.0 or higher

python3 --version
# Expected: Python 3.8.0 or higher

uname -r
# Expected: Kernel 5.8 or higher
```

**Status**: [ ] All versions correct

---

## Build

### 1. eBPF Probe

```bash
cd ac-ebpf
cargo build --release
find target -name "ac-ebpf" -type f | grep bpfel-unknown-none
```

- [ ] Build successful
- [ ] File `ac-ebpf` found
- [ ] Path contains `bpfel-unknown-none`

### 2. Sentry (Backend)

```bash
cd ac-sentry
EBPF_PATH=$(find ../ac-ebpf/target -name "ac-ebpf" -type f | grep bpfel-unknown-none | head -1)
cp $EBPF_PATH ebpf_probe
ls -lh ebpf_probe
cargo build
ls -lh target/debug/ac-sentry
```

- [ ] Build successful
- [ ] File `ebpf_probe` copied
- [ ] Binary `ac-sentry` exists (~80-90 MB)

### 3. Notary (AI Brain)

```bash
cd ac-core
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

- [ ] Virtual environment created
- [ ] Dependencies installed without errors
- [ ] Groq API Key configured: `export GROQ_API_KEY="..."`

### 4. Dashboard (UI)

```bash
cd ac-desktop
npm install
ls -d node_modules
```

- [ ] Dependencies installed
- [ ] Directory `node_modules` exists

---

## Running (3 Terminals)

### Terminal 1: Sentry

```bash
cd ac-sentry
sudo ./target/debug/ac-sentry
```

**Verify output**:
- [ ] Message: `Onefend Sentry Starting`
- [ ] Message: `Resolving Kernel Offsets...`
- [ ] Message: `eBPF Probe Attached`
- [ ] Message: `WebSocket Server listening on 127.0.0.1:9001`

### Terminal 2: Notary

```bash
cd ac-core
source venv/bin/activate
export GROQ_API_KEY="gsk_..."
python src/server.py
```

**Verify output**:
- [ ] Message: `INFO: Started server process`
- [ ] Message: `INFO: Uvicorn running on http://127.0.0.1:8000`

### Terminal 3: Dashboard

```bash
cd ac-desktop
npm run tauri dev
```

**Verify**:
- [ ] Build successful
- [ ] Dashboard window opens
- [ ] UI visible with "Event Stream" and "Process Monitor" tabs

---

## Service Verification

### Verify Running Processes

```bash
# In a new terminal (Terminal 4)

# Verify Sentry
ps aux | grep ac-sentry | grep -v grep
```
- [ ] Process `ac-sentry` running

```bash
# Verify Notary
curl http://127.0.0.1:8000/health
```
- [ ] Response: `{"status":"healthy"}`

```bash
# Verify WebSocket
netstat -tulpn 2>/dev/null | grep 9001 || ss -tulpn 2>/dev/null | grep 9001
```
- [ ] Port 9001 listening on 127.0.0.1

### Verify Dashboard

In the dashboard window:
- [ ] Tab "Event Stream" visible
- [ ] Tab "Process Monitor" visible
- [ ] Connection indicator shows "connected" (green)

---

## Event Testing

### 1. Register a Process

```bash
# In Terminal 4
echo "$$:test-session-$(uuidgen)" > /tmp/ac.watch
cat /tmp/ac.watch
```

- [ ] File created
- [ ] Contains: `PID:session-UUID`

### 2. Generate Events

```bash
# In the SAME Terminal 4 (where you ran echo $$)
ls -la
cat /etc/hostname
rm -rf /tmp/test-onefend-$(date +%s)
```

### 3. Verify in Dashboard

In the "Event Stream" tab:
- [ ] DETECTED events appear (blue)
- [ ] ALLOWED events appear (green)
- [ ] BLOCKED events appear (red)
- [ ] Events show: command, PID, PPID, session ID
- [ ] Events with verdict show: risk level, explanation

### 4. Test Filters

- [ ] Click "All" -- Shows all events
- [ ] Click "Detected" -- Only detected events
- [ ] Click "Allowed" -- Only allowed events
- [ ] Click "Blocked" -- Only blocked events

### 5. Verify Stats

In the Event Stream footer:
- [ ] "Detected" counter updated
- [ ] "Allowed" counter updated
- [ ] "Blocked" counter updated

---

## Process Monitor Testing

### 1. Switch Tabs

- [ ] Click on "Process Monitor" tab
- [ ] Info card is displayed
- [ ] Process list is displayed

### 2. Select a Process

- [ ] List shows processes with PID, Name, Memory
- [ ] Click "Watch" on a process (e.g., bash)
- [ ] Button changes to "Watching" (green)
- [ ] Status message appears

### 3. Generate Events

- [ ] Open a terminal and run commands
- [ ] Switch back to "Event Stream" tab
- [ ] Events from the process appear

---

## Log Verification

### Sentry Logs (Terminal 1)

You should see:
- [ ] `DETECTED` messages when you run commands
- [ ] `Consulting Notary` messages
- [ ] `Verdict Received` messages
- [ ] `ALLOWING` or `BLOCKING` messages

### Notary Logs (Terminal 2)

You should see:
- [ ] POST requests to `/analyze`
- [ ] Status code 200
- [ ] No API key errors

### Dashboard Logs (Terminal 3)

You should see:
- [ ] No build errors
- [ ] No WebSocket errors
- [ ] Hot-reload messages when editing files

---

## Final Summary

If all checkboxes are checked:

**Onefend is fully functional!**

You have:
- Syscall interception with eBPF
- AI analysis with Groq/Llama-3
- Real-time dashboard with WebSocket
- Working filters
- Operational Process Monitor

---

## Troubleshooting

### WebSocket not connecting
```bash
# Check
ps aux | grep ac-sentry
netstat -tulpn | grep 9001

# Restart Sentry (Terminal 1)
# Ctrl+C, then:
sudo ./target/debug/ac-sentry
```

### No events appearing
```bash
# Check registration
cat /tmp/ac.watch

# Make sure you run commands in the correct terminal
# (where you ran echo $$)
```

### Notary not responding
```bash
# Check
curl http://127.0.0.1:8000/health
echo $GROQ_API_KEY

# Restart Notary (Terminal 2)
# Ctrl+C, then:
source venv/bin/activate
export GROQ_API_KEY="..."
python src/server.py
```

---

## Success Metrics

If Onefend is running correctly:

- **Latency**: Events appear in < 100ms
- **Accuracy**: Safe commands are ALLOWED
- **Security**: Dangerous commands are BLOCKED
- **Stability**: No crashes or errors
- **UX**: Dashboard is responsive and smooth

---

**Everything working? Congratulations!**

See `QUICKSTART.md` for more details or `docs/SPRINT_3.0_COMPLETION.md` for technical information.

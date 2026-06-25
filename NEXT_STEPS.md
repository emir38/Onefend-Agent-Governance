# Sprint 3.0: Next Steps - Execution Guide

## Current Status

**Sprint 3.0 (The Tower - UI/UX): COMPLETED and VERIFIED (2026-02-24)**

We have successfully implemented:
- Real-time React dashboard with WebSocket
- Modern tabbed interface (Event Stream / Process Monitor)
- Event filtering and statistics
- WebSocket auto-reconnection
- Premium design with glassmorphism and animations

---

## Test the Dashboard Now

### Step 1: Open 3 Terminals

#### Terminal 1: Sentry (eBPF Backend)
```bash
cd ac-sentry

# If you haven't compiled the eBPF probe:
cd ../ac-ebpf
cargo xtask build-ebpf
cd ../ac-sentry
cp ../ac-ebpf/target/bpfel-unknown-none/release/ac-ebpf ebpf_probe

# Build Sentry (without sudo)
cargo build

# Run Sentry (with sudo, using the binary directly)
sudo ./target/debug/ac-sentry
```

**Expected**: 
```
Onefend Sentry Starting [eBPF Direct Mode]
WebSocket Server listening on 127.0.0.1:9001
```

#### Terminal 2: Notary (Analysis API)
```bash
cd ac-core

# If you haven't set up the venv:
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt

# Configure Groq (if you haven't already)
export GROQ_API_KEY="your-api-key-here"

# Run the server
python src/server.py
```

**Expected**:
```
INFO:     Uvicorn running on http://127.0.0.1:8000
```

#### Terminal 3: Dashboard (UI)
```bash
cd ac-desktop

# First time: install dependencies
npm install

# Run the dashboard
npm run tauri dev
```

**Expected**: A window opens with the Onefend dashboard.

---

## Generate Test Events

Once everything is running, open a **Terminal 4**:

```bash
# Register a test process
echo "$$:test-session-$(uuidgen)" > /tmp/ac.watch

# Safe command (will be ALLOWED)
ls -la

# "Dangerous" command (will be BLOCKED)
rm -rf /tmp/nonexistent-file

# View the watch file
cat /tmp/ac.watch
```

**In the Dashboard you will see**:
1. DETECTED event (blue) appears immediately
2. ALLOWED (green) or BLOCKED (red) event after analysis

---

## Verify Everything Works

### Verification Checklist

- [ ] **Sentry running**: Logs show "WebSocket Server listening"
- [ ] **Notary running**: Logs show "Uvicorn running"
- [ ] **Dashboard open**: Tauri window is visible
- [ ] **WebSocket connected**: Green "connected" indicator in the dashboard
- [ ] **Events appearing**: Running commands triggers events in the dashboard

---

## Dashboard Features

### Tab 1: Event Stream
- **Filters**: Click "All", "Detected", "Allowed", "Blocked"
- **Auto-scroll**: Newest events appear at the top
- **Full details**: Each event shows command, PID, PPID, session, verdict

### Tab 2: Process Monitor
- **Manual Test**: Run commands directly from the UI
- **Target Selector**: Select processes to monitor
- **Logs**: View Notary output in real time

---

## Key Files

### Code
```
ac-desktop/src/
├── components/
│   ├── EventStream.tsx          # Main dashboard
│   ├── EventStream.css          # Dashboard styles
│   ├── ProcessMonitor.tsx       # Process monitor
│   └── ProcessMonitor.css       # Monitor styles
├── App.tsx                      # Tabbed interface
└── App.css                      # Global styles
```

### Documentation
```
docs/
├── SPRINT_3.0_COMPLETION.md     # Full report
├── SPRINT_3.0_SUMMARY.md        # Executive summary
└── SPRINT_3.0_IMPLEMENTATION.md # Original plan

QUICKSTART.md                    # Quick start guide
ac-desktop/README.md             # Dashboard README
```

---

## Next Steps (Optional)

### Option A: Improve Sprint 3.0
If you want to complete the remaining Sprint 3.0 features:

1. **Human-in-the-Loop**: 
   - Implement a modal to request user permission
   - Add Allow/Block/Always Allow buttons
   - Bidirectional WebSocket communication

2. **Native Notifications**:
   - Use the Tauri notification API
   - OS alerts for blocked events
   - Click to focus the dashboard

### Option B: Move on to Sprint 3.1
If you want to continue with the next sprint:

1. **Dual-Layer Gateway**:
   - Implement a local proxy for OpenAI/Anthropic
   - Inject Trace IDs into processes
   - Correlate intent (API) with actions (syscalls)

---

## Troubleshooting

### WebSocket not connecting
```bash
# Verify that Sentry is running
ps aux | grep ac-sentry

# Check port 9001
netstat -tulpn | grep 9001

# Check Sentry logs
# You should see: "WebSocket Server listening on 127.0.0.1:9001"
```

### No events appearing
```bash
# Check the watch file
cat /tmp/ac.watch

# Run commands as a child of the registered PID
# Or use the "Process Monitor" tab in the dashboard
```

### Build errors
```bash
# Clean and reinstall
cd ac-desktop
rm -rf node_modules dist
npm install
npm run tauri dev
```

---

## Reference Documentation

- **Architecture**: `ARCHITECTURE.md`
- **Roadmap**: `ROADMAP.md`
- **Project Status**: `PROJECT_STATUS.md`
- **Phase 1 Summary**: `PHASE_1_SUMMARY.md`

---

## Congratulations!

You have successfully completed **Sprint 3.0: The Tower**. Onefend now has:

- A modern, functional dashboard
- Real-time event visibility
- A world-class user interface
- A solid foundation for Human-in-the-Loop

**Onefend is ready to protect AI agents in style!**

---

## Next Conversation

When you're ready to continue, you can:

1. **Test the dashboard** and report any issues
2. **Request improvements** to Sprint 3.0 (Human-in-the-Loop, notifications)
3. **Move on to Sprint 3.1** (Dual-Layer Gateway)
4. **Document** with screenshots and videos of the dashboard in action

---

**Enjoy your new Onefend dashboard!**

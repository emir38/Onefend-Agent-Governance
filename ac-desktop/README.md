# 🛡️ Onefend Desktop - Real-Time Governance Dashboard

A modern, real-time dashboard for monitoring and controlling Onefend AI agent governance events.

---

## 🌟 Features

### 🌊 Event Stream
- **Real-time WebSocket connection** to Onefend Sentry
- **Live event display** with smooth animations
- **Event filtering** by type (All, Detected, Allowed, Blocked)
- **Auto-reconnection** on connection loss
- **Event history** (up to 1000 events)
- **Statistics dashboard** showing event counts

### 👁️ Process Monitor
- **Manual command testing** interface
- **Process selection** and monitoring
- **Notary output logs** in real-time

### 🎨 Premium UI/UX
- **Glassmorphism design** with backdrop blur
- **Gradient accents** (cyan to blue)
- **Smooth animations** (slide-in, pulse, hover effects)
- **Dark theme** optimized for long sessions
- **Responsive layout** that adapts to window size

---

## 🏗️ Tech Stack

- **Frontend**: React 19 + TypeScript
- **Desktop Framework**: Tauri 2.0
- **Build Tool**: Vite 7
- **Styling**: Vanilla CSS with modern features
- **WebSocket**: Native browser WebSocket API

---

## 📦 Installation

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

---

## 🚀 Usage

### Prerequisites

1. **Onefend Sentry** must be running on `127.0.0.1:9001` (WebSocket)
2. **Onefend Core** (Notary) must be running on `127.0.0.1:8000` (HTTP)

### Starting the Dashboard

```bash
npm run tauri dev
```

The dashboard will:
1. Automatically connect to the Sentry WebSocket
2. Display connection status (green = connected)
3. Start showing events in real-time

---

## 🎯 Event Types

| Icon | Type | Color | Description |
|------|------|-------|-------------|
| ⚡ | Detected | Blue | Command intercepted by eBPF |
| ✅ | Allowed | Green | Command approved by Notary |
| 🚫 | Blocked | Red | Command blocked and killed |
| ⏳ | Pending | Amber | Awaiting human decision |

---

## 📁 Project Structure

```
ac-desktop/
├── src/
│   ├── components/
│   │   ├── EventStream.tsx       # Main event stream component
│   │   ├── EventStream.css       # Event stream styles
│   │   ├── ProcessMonitor.tsx    # Process monitoring component
│   │   └── ProcessMonitor.css    # Process monitor styles
│   ├── App.tsx                   # Main app with tab navigation
│   ├── App.css                   # Global app styles
│   └── main.tsx                  # React entry point
├── src-tauri/
│   ├── src/
│   │   └── lib.rs                # Tauri backend (Rust)
│   ├── Cargo.toml                # Rust dependencies
│   └── tauri.conf.json           # Tauri configuration
├── package.json                  # Node dependencies
└── vite.config.ts                # Vite configuration
```

---

## 🎨 Customization

### Changing Colors

Edit `src/components/EventStream.css`:

```css
/* Event type colors */
.event-detected { border-left: 3px solid #3b82f6; }  /* Blue */
.event-allowed { border-left: 3px solid #10b981; }   /* Green */
.event-blocked { border-left: 3px solid #ef4444; }   /* Red */
.event-pending { border-left: 3px solid #f59e0b; }   /* Amber */
```

### Changing WebSocket URL

Edit `src/components/EventStream.tsx`:

```typescript
const ws = new WebSocket('ws://127.0.0.1:9001');
```

---

## 🐛 Troubleshooting

### WebSocket won't connect

**Symptom**: Status shows "disconnected" or "error"

**Solutions**:
1. Verify Sentry is running: `ps aux | grep ac-sentry`
2. Check port 9001: `netstat -tulpn | grep 9001`
3. Check browser console for errors (Ctrl+Shift+I)

### No events appearing

**Symptom**: Dashboard connected but no events show

**Solutions**:
1. Verify events are being generated (check Sentry logs)
2. Ensure `/tmp/ac.watch` file exists with valid PIDs
3. Check WebSocket messages in browser DevTools (Network tab)

### Build fails

**Symptom**: `npm run tauri build` errors

**Solutions**:
1. Update dependencies: `npm install`
2. Clear cache: `rm -rf node_modules dist && npm install`
3. Check Rust toolchain: `rustc --version`

---

## 📊 Performance

- **Event latency**: < 100ms from detection to display
- **Memory usage**: ~50MB with 1000 events
- **CPU usage**: < 1% idle, < 5% during heavy event load
- **WebSocket overhead**: ~1KB/event

---

## 🔮 Roadmap

### v0.2.0 (Sprint 3.0+)
- [ ] Human-in-the-Loop modal dialogs
- [ ] Native OS notifications
- [ ] Event persistence (SQLite)
- [ ] Export events to JSON/CSV

### v0.3.0 (Sprint 3.1)
- [ ] API traffic correlation view
- [ ] Trace ID visualization
- [ ] Intent vs Action comparison

### v1.0.0 (Production)
- [ ] Multi-session support
- [ ] Advanced filtering and search
- [ ] Event replay and analysis
- [ ] Risk trend charts

---

## 📝 License

Part of the Onefend Agent Control project. See main repository for license information.

---

## 🤝 Contributing

This is part of the Onefend Agent Control project. For contribution guidelines, see the main repository.

---

## 📚 Documentation

- [Sprint 3.0 Completion Report](../docs/SPRINT_3.0_COMPLETION.md)
- [Quick Start Guide](../QUICKSTART.md)
- [Architecture Overview](../ARCHITECTURE.md)
- [Project Roadmap](../ROADMAP.md)

---

**Built with ❤️ for the Onefend Agent Control project**

# 📋 Sprint 3.5 Plan: Command Center & Dashboard Refactor

**Goal:** Transform the MVP Dashboard into a fully-fledged "Command Center" (Onefend Agent Control v2.0) that provides real-time fleet overview, policy management, audit history, and smart agent identification.

## 🎯 Core Objectives

### 1. 🤖 Smart Agent Aliases (Sticky Names)
*   **Concept:** Agents shouldn't just be PIDs or raw commands. They need human-readable names.
*   **Implementation:** 
    *   Add `--name <alias>` to `onefend-ac run`.
    *   Create a local registry (`~/.onefend/aliases.json`) that maps a command (e.g., `python3 finance_agent.py`) to an alias ("Bot Finanzas").
    *   Auto-resolution: If launched without `--name`, Onefend checks the registry and auto-applies the known alias.
    *   Pass the `alias` down to the Sentry Registry and Audit Logs so it shows up everywhere cleanly.

### 2. 🛡️ Fleet Overview (Home Screen)
*   **Concept:** A control panel showing all currently running agents.
*   **Features:**
    *   Grid/Table view of active sessions.
    *   Shows: Alias, Policy, PID, and live status.
    *   Live Metrics: Dynamic counters for [✅ Allows] [⚠️ Warns] [🚫 Blocks].
    *   Actions: Quick buttons to "View Stream" (switch to matrix view) or "Kill Agent".

### 3. 📜 Policy Manager UI
*   **Concept:** A visual editor for YAML policies inside the React dashboard.
*   **Features:**
    *   List all available policies.
    *   In-browser code editor (like Monaco/VSCode) to edit `allow/deny` lists and `context`.
    *   "Create New Policy" button.
    *   Backend CRUD endpoints in `server.py` (`POST /policies`, `PUT /policies/{name}`).

### 4. 📊 Audit History Viewer
*   **Concept:** An interface to explore the JSONL audit trails from Sprint 3.4.
*   **Features:**
    *   List past sessions with their total command counts and violation flags.
    *   Clicking a session opens the detailed `report_xxx.json` to show exactly *why* the AI blocked a command.
    *   Ability to filter by "Clean" vs "Has Violations".

### 5. ⚙️ Settings & Configuration
*   **Concept:** A dedicated settings page.
*   **Features:**
    *   Set/Update the `GROQ_API_KEY`.
    *   Map unassigned commands to aliases directly from the UI.

## 🎨 Onefend Design System (Aesthetics & Tech)

*   **Theme & Feel:** Clean, enterprise SaaS aesthetic (Light theme default).
*   **Color Palette (From Figma):**
    *   **Background:** `#F8FAFC` (Off-white / Slate 50) to make cards stand out.
    *   **Primary/Brand:** `#6466FF` (Indigo/Purple-Blue) for primary buttons, active sidebar items, and primary charts.
    *   **Secondary/Accent:** `#06B6D4` (Cyan/Teal) for secondary visual elements and highlights.
    *   **Text/Background Dark:** `#1B1D1F` (Dark gray/black) for main text, headers, and dark mode backgrounds.
    *   **Sidebar & Cards:** Pure white (`#FFFFFF`) with subtle, soft drop shadows and clean, thin borders (`#EAECF0`).
    *   **Status Colors:**
        *   **Danger/Block (Red):** Soft red background with bright red icon/text (e.g., `#F94C66`).
        *   **Success/Allow (Green):** Soft green background with mint green icon/text (e.g., `#1DCE8E`).
*   **Typography:** `Poppins` (Google Fonts). Structured hierarchy with bold headers and muted secondary text.
*   **Components:** Flat design with slight rounded corners on cards and buttons (approx. `8px` or `rounded-lg`).

## 📐 Architecture Changes

*   **ac-cli**: Add `--name` flag and local JSON mapping logic.
*   **ac-sentry**: Add `alias` field to `SessionInfo` in the JSON registry and broadcast it via WebSocket.
*   **ac-core**: Add REST API endpoints for Policies (CRUD) and Settings.
*   **ac-desktop (React)**: Implement `react-router-dom` for navigation (Overview, Policies, Audit, Settings).

## 🚀 Execution Order
1.  **Backend Extensions:** API endpoints for Policies, Audit reading, and Aliases logic.
2.  **CLI Updates:** Sticky Alias mapping.
3.  **Frontend Routing:** Setup standard layout (Sidebar + Main Content).
4.  **Frontend Components:** Build Fleet Overview, Policy Manager, and Audit Viewer.

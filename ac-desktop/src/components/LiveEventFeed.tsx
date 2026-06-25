/**
 * LiveEventFeed — Sprint 3.5
 * Displays the real-time eBPF + WebSocket event stream from ac-sentry (ws://127.0.0.1:9001)
 * Redesigned to match the Onefend Command Center design system.
 */
import { useState, useEffect, useRef } from "react";
import { Zap, Check, Ban, AlertTriangle, RadioReceiver, Activity, Play, Pause, Trash2, ShieldAlert } from "lucide-react";
import "./LiveEventFeed.css";

type EventType = "Detected" | "Allowed" | "Blocked" | "Pending" | "Warned";

interface VerdictInfo {
    risk_level: string;
    explanation: string;
    suggested_action: string;
}

interface AcEvent {
    type: EventType;
    id: string;
    timestamp: number;
    pid: number;
    ppid?: number;
    command: string;
    session_id: string;
    alias?: string;
    verdict?: VerdictInfo;
}

type FilterOption = "all" | "allowed" | "blocked" | "warned" | "detected";

const EVENT_CONFIG: Record<EventType, { icon: React.ReactNode; badgeClass: string; label: string }> = {
    Detected: { icon: <Zap size={16} strokeWidth={2.5} />, badgeClass: "badge-info", label: "DETECTED" },
    Allowed: { icon: <Check size={16} strokeWidth={2.5} />, badgeClass: "badge-success", label: "ALLOWED" },
    Blocked: { icon: <Ban size={16} strokeWidth={2.5} />, badgeClass: "badge-danger", label: "BLOCKED" },
    Warned: { icon: <AlertTriangle size={16} strokeWidth={2.5} />, badgeClass: "badge-warn", label: "WARNED" },
    Pending: { icon: <Activity size={16} strokeWidth={2.5} />, badgeClass: "badge-info", label: "PENDING" },
};

const RISK_CLASS: Record<string, string> = {
    LOW: "risk-low",
    MEDIUM: "risk-medium",
    HIGH: "risk-high",
    CRITICAL: "risk-critical",
};

export default function LiveEventFeed() {
    const [events, setEvents] = useState<AcEvent[]>([]);
    const [connected, setConnected] = useState<"connecting" | "live" | "offline">("connecting");
    const [filter, setFilter] = useState<FilterOption>("all");
    const [paused, setPaused] = useState(false);
    const wsRef = useRef<WebSocket | null>(null);
    const bufferRef = useRef<AcEvent[]>([]);  // Buffer while paused
    const listRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        connectWs();
        return () => {
            wsRef.current?.close();
        };
    }, []);

    const connectWs = () => {
        try {
            const ws = new WebSocket("ws://127.0.0.1:9001");
            wsRef.current = ws;

            ws.onopen = () => setConnected("live");

            ws.onmessage = (e) => {
                try {
                    const data: AcEvent = JSON.parse(e.data);
                    if ((data as any).type === "CONNECTED") return;

                    if (paused) {
                        bufferRef.current = [data, ...bufferRef.current].slice(0, 200);
                    } else {
                        setEvents((prev) => {
                            if (prev.some((x) => x.id === data.id)) return prev;
                            return [data, ...prev].slice(0, 500);
                        });
                        scrollTop();
                    }
                } catch { /* bad JSON — ignore */ }
            };

            ws.onerror = () => setConnected("offline");
            ws.onclose = () => {
                setConnected("offline");
                setTimeout(connectWs, 4000);
            };
        } catch {
            setConnected("offline");
        }
    };

    const scrollTop = () => {
        setTimeout(() => {
            listRef.current?.scrollTo({ top: 0, behavior: "smooth" });
        }, 30);
    };

    const togglePause = () => {
        if (paused && bufferRef.current.length > 0) {
            // Flush buffer
            setEvents((prev) => {
                const merged = [...bufferRef.current, ...prev];
                const unique = merged.filter((v, i, a) => a.findIndex((x) => x.id === v.id) === i);
                return unique.slice(0, 500);
            });
            bufferRef.current = [];
            scrollTop();
        }
        setPaused((p) => !p);
    };

    const clearEvents = () => {
        setEvents([]);
        bufferRef.current = [];
    };

    const filteredEvents = events.filter((ev) => {
        if (filter === "all") return true;
        return ev.type.toLowerCase() === filter;
    });

    const counters = {
        allowed: events.filter((e) => e.type === "Allowed").length,
        blocked: events.filter((e) => e.type === "Blocked").length,
        warned: events.filter((e) => e.type === "Warned").length,
        detected: events.filter((e) => e.type === "Detected").length,
    };

    return (
        <div className="live-feed">
            {/* Toolbar */}
            <div className="feed-toolbar">
                <div className="flex items-center gap-8">
                    {/* Connection status */}
                    <div className={`feed-status ${connected}`}>
                        <span className={`feed-dot ${connected}`} />
                        {connected === "live" && "Sentry Connected"}
                        {connected === "connecting" && "Connecting…"}
                        {connected === "offline" && "Sentry Offline"}
                    </div>

                    {/* Mini counters */}
                    <div className="feed-counters" style={{ display: 'flex', gap: 14 }}>
                        <span style={{ color: "var(--status-success)", display: "flex", gap: 4, alignItems: "center" }}><Check size={12} strokeWidth={3} /> {counters.allowed}</span>
                        <span style={{ color: "var(--status-warn)", display: "flex", gap: 4, alignItems: "center" }}><AlertTriangle size={12} strokeWidth={3} /> {counters.warned}</span>
                        <span style={{ color: "var(--status-danger)", display: "flex", gap: 4, alignItems: "center" }}><Ban size={12} strokeWidth={3} /> {counters.blocked}</span>
                        <span style={{ color: "var(--text-muted)", display: "flex", gap: 4, alignItems: "center" }}><Zap size={12} strokeWidth={3} /> {counters.detected}</span>
                    </div>
                </div>

                <div className="flex items-center gap-8">
                    {/* Filter buttons */}
                    <div className="feed-filters">
                        {(["all", "allowed", "blocked", "warned", "detected"] as FilterOption[]).map((f) => (
                            <button
                                key={f}
                                className={`feed-filter-btn ${filter === f ? "active" : ""}`}
                                onClick={() => setFilter(f)}
                                id={`stream-filter-${f}`}
                            >
                                {f.charAt(0).toUpperCase() + f.slice(1)}
                            </button>
                        ))}
                    </div>

                    {/* Actions */}
                    <button
                        className={`btn btn-sm ${paused ? "btn-primary" : "btn-secondary"}`}
                        onClick={togglePause}
                        id="stream-pause-btn"
                    >
                        {paused ? (
                            <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                                <Play size={14} /> Resume {bufferRef.current.length > 0 ? `(+${bufferRef.current.length})` : ""}
                            </span>
                        ) : (
                            <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                                <Pause size={14} /> Pause
                            </span>
                        )}
                    </button>
                    <button className="btn btn-secondary btn-sm" onClick={clearEvents} id="stream-clear-btn" style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <Trash2 size={14} /> Clear
                    </button>
                </div>
            </div>

            {/* Events List */}
            <div className="feed-list" ref={listRef}>
                {connected === "offline" && events.length === 0 && (
                    <div className="empty-state" style={{ height: "100%" }}>
                        <ShieldAlert size={36} className="empty-state-icon" strokeWidth={1.5} />
                        <h3>Sentry not connected</h3>
                        <p>
                            Make sure <code className="inline-code">ac-sentry</code> is
                            running and broadcasting on <code className="inline-code" style={{ fontSize: 11 }}>ws://127.0.0.1:9001</code>
                        </p>
                    </div>
                )}

                {connected !== "offline" && filteredEvents.length === 0 && (
                    <div className="empty-state" style={{ paddingTop: 60 }}>
                        <RadioReceiver size={36} className="empty-state-icon" strokeWidth={1.5} />
                        <h3>Waiting for events…</h3>
                        <p>Run an agent to see governance decisions appear here in real-time.</p>
                    </div>
                )}

                {filteredEvents.map((ev, idx) => {
                    const cfg = EVENT_CONFIG[ev.type] ?? EVENT_CONFIG.Detected;
                    const ts = new Date(ev.timestamp).toLocaleTimeString([], { hour12: false, hour: "2-digit", minute: "2-digit", second: "2-digit" });
                    return (
                        <div
                            key={ev.id}
                            className={`feed-event feed-event-${ev.type.toLowerCase()}`}
                            style={{ animationDelay: `${Math.min(idx * 20, 100)}ms` }}
                        >
                            <div className="feed-event-icon" style={{ marginTop: 2, color: `var(--status-${cfg.badgeClass.replace('badge-', '')})` }}>
                                {cfg.icon}
                            </div>

                            <div className="feed-event-body">
                                <div className="feed-event-header">
                                    <span className={`badge ${cfg.badgeClass}`}>{cfg.label}</span>
                                    {ev.alias && (
                                        <span className="badge badge-primary">{ev.alias}</span>
                                    )}
                                    {ev.verdict?.risk_level && (
                                        <span className={`risk-badge ${RISK_CLASS[ev.verdict.risk_level] ?? ""}`}>
                                            {ev.verdict.risk_level}
                                        </span>
                                    )}
                                    <span className="feed-event-time">{ts}</span>
                                    <span className="text-muted text-sm" style={{ fontFamily: "monospace", letterSpacing: "0.05em" }}>PID {ev.pid}</span>
                                </div>

                                <code className="feed-event-cmd">{ev.command}</code>

                                {ev.verdict?.explanation && (
                                    <p className="feed-event-reason">{ev.verdict.explanation}</p>
                                )}
                            </div>
                        </div>
                    );
                })}
            </div>

            {paused && (
                <div className="feed-pause-banner" style={{ display: "flex", alignItems: "center", justifyContent: "center", gap: 8 }}>
                    <Pause size={14} /> Stream paused — {bufferRef.current.length} events buffered. Click Resume to flush.
                </div>
            )}
        </div>
    );
}

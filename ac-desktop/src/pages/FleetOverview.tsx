import { useState, useEffect, useCallback } from "react";
import { api, SessionSummary, PolicyMeta, AliasEntry } from "../lib/api";
import PageHeader from "../components/layout/PageHeader";
import LiveEventFeed from "../components/LiveEventFeed";
import { Zap, Radio, RefreshCcw, Bot, CheckCircle, AlertTriangle, Ban, ShieldCheck } from "lucide-react";
import "./FleetOverview.css";

type DashTab = "fleet" | "stream";

export default function FleetOverview() {
    const [activeTab, setActiveTab] = useState<DashTab>("fleet");
    const [activeSessions, setActiveSessions] = useState<SessionSummary[]>([]);
    const [recentSessions, setRecentSessions] = useState<SessionSummary[]>([]);
    const [policies, setPolicies] = useState<PolicyMeta[]>([]);
    const [aliases, setAliases] = useState<AliasEntry[]>([]);
    const [loading, setLoading] = useState(true);
    const [lastRefresh, setLastRefresh] = useState<Date>(new Date());

    const totals = {
        allow: activeSessions.reduce((s, r) => s + (r.summary.allowed || 0), 0) +
            recentSessions.reduce((s, r) => s + (r.summary.allowed || 0), 0),
        warn: activeSessions.reduce((s, r) => s + (r.summary.warned || 0), 0) +
            recentSessions.reduce((s, r) => s + (r.summary.warned || 0), 0),
        block: activeSessions.reduce((s, r) => s + (r.summary.blocked || 0), 0) +
            recentSessions.reduce((s, r) => s + (r.summary.blocked || 0), 0),
    };

    const load = useCallback(async () => {
        try {
            const [sessions, pols, alis] = await Promise.all([
                api.listSessions(),
                api.listPolicies(),
                api.listAliases(),
            ]);
            setActiveSessions(sessions.active);
            setRecentSessions(sessions.closed.slice(0, 5));
            setPolicies(pols.policies);
            setAliases(alis.aliases);
            setLastRefresh(new Date());
        } catch {
            // API offline
        } finally {
            setLoading(false);
        }
    }, []);

    useEffect(() => {
        load();
        const interval = setInterval(load, 5000);
        return () => clearInterval(interval);
    }, [load]);

    const aliasMap = Object.fromEntries(aliases.map((a) => [a.command, a.alias]));

    return (
        <div className="main-area fade-in">
            <PageHeader
                title="Fleet Overview"
                subtitle={`Refreshed at ${lastRefresh.toLocaleTimeString()}`}
            >
                <div className="view-toggle" role="group">
                    <button
                        className={`view-tab ${activeTab === "fleet" ? "active" : ""}`}
                        onClick={() => setActiveTab("fleet")}
                        style={{ display: "flex", alignItems: "center", gap: 6 }}
                    >
                        <Zap size={14} /> Fleet
                    </button>
                    <button
                        className={`view-tab ${activeTab === "stream" ? "active" : ""}`}
                        onClick={() => setActiveTab("stream")}
                        style={{ display: "flex", alignItems: "center", gap: 6 }}
                    >
                        <Radio size={14} /> Live Stream
                    </button>
                </div>
                <div className="live-indicator">
                    <span className="pulse-dot-green" />
                    Live
                </div>
                <button className="btn btn-secondary btn-sm" onClick={load}>
                    <RefreshCcw size={14} /> Refresh
                </button>
            </PageHeader>

            {activeTab === "stream" ? (
                <LiveEventFeed />
            ) : (
                <div className="page-content">
                    <div className="stat-grid">
                        <StatCard icon={<Bot size={20} />} value={activeSessions.length} label="Active Agents" variant="primary" />
                        <StatCard icon={<CheckCircle size={20} />} value={totals.allow} label="Allowed" variant="success" />
                        <StatCard icon={<AlertTriangle size={20} />} value={totals.warn} label="Warnings" variant="warn" />
                        <StatCard icon={<Ban size={20} />} value={totals.block} label="Blocked" variant="danger" />
                        <StatCard icon={<ShieldCheck size={20} />} value={policies.length} label="Policies Loaded" variant="accent" />
                    </div>

                    <section style={{ marginTop: 28 }}>
                        <div className="section-header">
                            <h2 className="section-title">Active Agent Sessions</h2>
                            {activeSessions.length > 0 && (
                                <span className="badge badge-success">
                                    <span className="pulse-dot-green" style={{ width: 6, height: 6 }} />
                                    {activeSessions.length} running
                                </span>
                            )}
                        </div>

                        {loading ? (
                            <div className="card skeleton-card">
                                <div className="spinner" style={{ margin: "0 auto" }} />
                            </div>
                        ) : activeSessions.length === 0 ? (
                            <div className="card empty-card">
                                <div className="empty-state">
                                    <Bot size={44} className="empty-state-icon" strokeWidth={1.5} />
                                    <h3>No active agents</h3>
                                    <p>
                                        Launch an agent with{" "}
                                        <code className="inline-code">onefend-ac run</code> to see it appear here in real-time.
                                    </p>
                                </div>
                            </div>
                        ) : (
                            <div className="table-wrapper">
                                <table>
                                    <thead>
                                        <tr>
                                            <th>Agent</th>
                                            <th>Session</th>
                                            <th>Policy</th>
                                            <th style={{ textAlign: "center" }}><div className="flex items-center justify-center gap-8"><CheckCircle size={14} /> Allow</div></th>
                                            <th style={{ textAlign: "center" }}><div className="flex items-center justify-center gap-8"><AlertTriangle size={14} /> Warn</div></th>
                                            <th style={{ textAlign: "center" }}><div className="flex items-center justify-center gap-8"><Ban size={14} /> Block</div></th>
                                            <th>Status</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {activeSessions.map((s) => (
                                            <tr key={s.session_id}>
                                                <td>
                                                    <div className="agent-cell">
                                                        <div className="agent-avatar">
                                                            <Bot size={16} />
                                                        </div>
                                                        <div>
                                                            <div style={{ fontWeight: 600, fontSize: 13 }}>
                                                                {aliasMap[s.session_id] ?? "Unknown Agent"}
                                                            </div>
                                                            <div className="text-sm text-muted font-mono">PID –</div>
                                                        </div>
                                                    </div>
                                                </td>
                                                <td className="font-mono text-sm" style={{ color: "var(--brand-primary)" }}>
                                                    {s.session_id.slice(0, 12)}…
                                                </td>
                                                <td>
                                                    {s.policy ? (
                                                        <span className="badge badge-primary">{s.policy}</span>
                                                    ) : (
                                                        <span className="text-muted">—</span>
                                                    )}
                                                </td>
                                                <td style={{ textAlign: "center", color: "var(--status-success)", fontWeight: 700 }}>
                                                    {s.summary.allowed}
                                                </td>
                                                <td style={{ textAlign: "center", color: "var(--status-warn)", fontWeight: 700 }}>
                                                    {s.summary.warned}
                                                </td>
                                                <td style={{ textAlign: "center", color: "var(--status-danger)", fontWeight: 700 }}>
                                                    {s.summary.blocked}
                                                </td>
                                                <td>
                                                    <span className="badge badge-success">
                                                        <span className="pulse-dot-green" style={{ width: 6, height: 6 }} />
                                                        Live
                                                    </span>
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        )}
                    </section>

                    {recentSessions.length > 0 && (
                        <section style={{ marginTop: 28 }}>
                            <div className="section-header">
                                <h2 className="section-title">Recent Sessions</h2>
                                <span className="badge badge-info">{recentSessions.length} last sessions</span>
                            </div>
                            <div className="table-wrapper">
                                <table>
                                    <thead>
                                        <tr>
                                            <th>Session</th>
                                            <th>Policy</th>
                                            <th>Commands</th>
                                            <th>Violations</th>
                                            <th>Result</th>
                                            <th>Ended</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {recentSessions.map((s) => (
                                            <tr key={s.session_id}>
                                                <td className="font-mono text-sm" style={{ color: "var(--brand-primary)" }}>{s.session_id.slice(0, 12)}…</td>
                                                <td>{s.policy ? <span className="badge badge-primary">{s.policy}</span> : <span className="text-muted">—</span>}</td>
                                                <td style={{ fontWeight: 600 }}>{s.summary.total_commands}</td>
                                                <td>
                                                    {s.violation_count > 0 ? (
                                                        <span className="badge badge-danger">{s.violation_count}</span>
                                                    ) : (
                                                        <span className="text-muted">0</span>
                                                    )}
                                                </td>
                                                <td>
                                                    {s.clean ? (
                                                        <span className="badge badge-success"><div className="flex items-center gap-8"><CheckCircle size={12} /> Clean</div></span>
                                                    ) : (
                                                        <span className="badge badge-danger"><div className="flex items-center gap-8"><AlertTriangle size={12} /> Violations</div></span>
                                                    )}
                                                </td>
                                                <td className="text-sm text-muted">
                                                    {s.ended_at ? new Date(s.ended_at).toLocaleTimeString() : "—"}
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        </section>
                    )}
                </div>
            )}
        </div>
    );
}

interface StatCardProps {
    icon: React.ReactNode;
    value: number;
    label: string;
    variant: "primary" | "success" | "warn" | "danger" | "accent";
}

function StatCard({ icon, value, label, variant }: StatCardProps) {
    return (
        <div className={`stat-card ${variant}`}>
            <span className="stat-card-icon">{icon}</span>
            <span className="stat-value">{value.toLocaleString()}</span>
            <span className="stat-label">{label}</span>
        </div>
    );
}

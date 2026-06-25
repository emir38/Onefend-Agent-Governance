import { useState, useEffect } from "react";
import PageHeader from "../components/layout/PageHeader";
import { api, SessionSummary, SessionReport } from "../lib/api";
import { Search, CheckCircle, AlertTriangle, Ban, FileText, ClipboardList } from "lucide-react";
import "./AuditHistory.css";

export default function AuditHistory() {
    const [sessions, setSessions] = useState<SessionSummary[]>([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);
    const [filter, setFilter] = useState<"all" | "clean" | "violations">("all");
    const [selectedId, setSelectedId] = useState<string | null>(null);
    const [selectedReport, setSelectedReport] = useState<SessionReport | null>(null);
    const [reportLoading, setReportLoading] = useState(false);

    useEffect(() => {
        const load = async () => {
            try {
                setLoading(true);
                const res = await api.listSessions(filter === "all" ? undefined : filter);
                setSessions(res.closed); // only show historical closed sessions in Audit
            } catch {
                setError("Audit API offline");
            } finally {
                setLoading(false);
            }
        };
        load();
    }, [filter]);

    useEffect(() => {
        if (!selectedId) {
            setSelectedReport(null);
            return;
        }
        const loadReport = async () => {
            try {
                setReportLoading(true);
                const rep = await api.getSession(selectedId);
                setSelectedReport(rep);
            } catch {
                // ignore
            } finally {
                setReportLoading(false);
            }
        };
        loadReport();
    }, [selectedId]);

    return (
        <div className="main-area fade-in audit-layout">
            <PageHeader
                title="Audit History"
                subtitle="Review historical governance decisions and agent commands"
            >
                <div className="input-with-icon" style={{ position: "relative" }}>
                    <Search size={14} style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }} />
                    <input
                        className="input"
                        type="text"
                        placeholder="Search sessions…"
                        style={{ paddingLeft: 30, width: 200 }}
                    />
                </div>
            </PageHeader>

            <div className="audit-split">
                {/* LEFT PANE — SESSION LIST */}
                <div className="audit-list-pane">
                    <div className="audit-filters">
                        <button className={`audit-filter-btn ${filter === "all" ? "active" : ""}`} onClick={() => setFilter("all")}>All</button>
                        <button className={`audit-filter-btn ${filter === "clean" ? "active" : ""}`} onClick={() => setFilter("clean")}>Clean</button>
                        <button className={`audit-filter-btn ${filter === "violations" ? "active" : ""}`} onClick={() => setFilter("violations")}>Violations</button>
                    </div>

                    <div className="audit-list">
                        {loading && <div className="spinner" style={{ margin: "40px auto", display: "block" }} />}
                        {error && <div className="text-danger" style={{ padding: 20, textAlign: "center" }}>{error}</div>}

                        {!loading && !error && sessions.length === 0 && (
                            <div className="empty-state" style={{ padding: 40 }}>
                                <ClipboardList size={32} className="empty-state-icon" strokeWidth={1.5} />
                                <h3 style={{ fontSize: 13, marginTop: 10 }}>No sessions found</h3>
                            </div>
                        )}

                        {!loading && sessions.map((s) => (
                            <button
                                key={s.session_id}
                                className={`audit-list-item ${selectedId === s.session_id ? "active" : ""}`}
                                onClick={() => setSelectedId(s.session_id)}
                            >
                                <div className="audit-item-top">
                                    <span className="audit-item-id font-mono text-sm">{s.session_id.slice(0, 12)}</span>
                                    {s.clean ? (
                                        <span className="badge badge-success"><CheckCircle size={10} /> Clean</span>
                                    ) : (
                                        <span className="badge badge-danger"><AlertTriangle size={10} /> Viols</span>
                                    )}
                                </div>
                                <div className="audit-item-meta">
                                    <span>{s.policy ?? "No Policy"}</span>
                                    <span>{s.ended_at ? new Date(s.ended_at).toLocaleTimeString() : "—"}</span>
                                </div>
                            </button>
                        ))}
                    </div>
                </div>

                {/* RIGHT PANE — SESSION DETAILS */}
                <div className="audit-detail-pane">
                    {reportLoading ? (
                        <div className="empty-state" style={{ height: "100%", justifyContent: "center" }}>
                            <div className="spinner" />
                        </div>
                    ) : selectedReport ? (
                        <div className="audit-report fade-in">
                            <h2 style={{ fontSize: 16, marginBottom: 20, display: "flex", alignItems: "center", gap: 8 }}>
                                <FileText size={18} />
                                Session Report
                                <span className="font-mono text-muted text-sm" style={{ fontWeight: 400 }}>
                                    ({selectedReport.session_id})
                                </span>
                            </h2>

                            <div className="audit-detail-stats">
                                <div className="metric">
                                    <div className="metric-label">Commands</div>
                                    <div className="metric-value">{selectedReport.summary.total_commands}</div>
                                </div>
                                <div className="metric">
                                    <div className="metric-label" style={{ color: "var(--status-success)" }}>Allowed</div>
                                    <div className="metric-value">{selectedReport.summary.allowed}</div>
                                </div>
                                <div className="metric">
                                    <div className="metric-label" style={{ color: "var(--status-warn)" }}>Warned</div>
                                    <div className="metric-value">{selectedReport.summary.warned}</div>
                                </div>
                                <div className="metric">
                                    <div className="metric-label" style={{ color: "var(--status-danger)" }}>Blocked</div>
                                    <div className="metric-value">{selectedReport.summary.blocked}</div>
                                </div>
                            </div>

                            <div style={{ marginTop: 24 }}>
                                <h3 style={{ fontSize: 13, marginBottom: 12, color: "var(--text-secondary)", textTransform: "uppercase", letterSpacing: "0.05em" }}>Violations</h3>
                                {selectedReport.violations.length === 0 ? (
                                    <div className="card" style={{ padding: 16 }}>
                                        <div className="text-muted text-sm" style={{ display: "flex", alignItems: "center", gap: 6 }}><CheckCircle size={14} style={{ color: "var(--status-success)" }} /> No violations detected. Clean session.</div>
                                    </div>
                                ) : (
                                    <div className="audit-timeline">
                                        {selectedReport.violations.map((v, i) => (
                                            <div key={i} className={`timeline-event ${v.action.toLowerCase()}`}>
                                                <div className="timeline-header flex items-center justify-between">
                                                    <span className="timeline-type">
                                                        {v.action === "Blocked" ? <Ban size={12} style={{ color: "var(--status-danger)" }} /> : <AlertTriangle size={12} style={{ color: "var(--status-warn)" }} />}
                                                        <span style={{ marginLeft: 6 }}>{v.action.toUpperCase()}</span>
                                                    </span>
                                                    <span className={`risk-badge risk-${v.risk.toLowerCase()}`}>
                                                        {v.risk} Risk
                                                    </span>
                                                </div>
                                                <code className="timeline-cmd">{v.cmd}</code>
                                                {v.reason && (
                                                    <div className="timeline-reason">{v.reason}</div>
                                                )}
                                            </div>
                                        ))}
                                    </div>
                                )}
                            </div>
                        </div>
                    ) : (
                        <div className="empty-state" style={{ height: "100%", justifyContent: "center" }}>
                            <FileText size={48} className="empty-state-icon" strokeWidth={1} style={{ opacity: 0.5 }} />
                            <h3>Select a session</h3>
                            <p>Click on a session in the list to view its detailed governance report.</p>
                        </div>
                    )}
                </div>
            </div>
        </div>
    );
}

import { useState, useEffect } from "react";
import PageHeader from "../components/layout/PageHeader";
import { api, Settings, AliasEntry } from "../lib/api";
import { Save, KeyRound, Eye, EyeOff, Archive, Bot, Plus, Trash2 } from "lucide-react";

export default function SettingsPage() {
    const [loading, setLoading] = useState(true);
    const [saving, setSaving] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const [providerKey, setProviderKey] = useState("");
    const [defaultPol, setDefaultPol] = useState("");
    const [retention, setRetention] = useState("");
    const [showKey, setShowKey] = useState(false);

    const [aliases, setAliases] = useState<AliasEntry[]>([]);
    const [newCmd, setNewCmd] = useState("");
    const [newAlias, setNewAlias] = useState("");
    const [newAp, setNewAp] = useState("");

    useEffect(() => {
        load();
    }, []);

    const load = async () => {
        try {
            setLoading(true);
            setError(null);
            const [sets, alis] = await Promise.all([
                api.getSettings(),
                api.listAliases()
            ]);
            setProviderKey(sets.settings.groq_api_key ?? "");
            setDefaultPol(sets.settings.default_policy ?? "");
            setRetention(sets.settings.audit_retention_days ? sets.settings.audit_retention_days.toString() : "");
            setAliases(alis.aliases);
        } catch {
            setError("Failed to fetch settings.");
        } finally {
            setLoading(false);
        }
    };

    const saveSettings = async () => {
        try {
            setSaving(true);
            setError(null);
            const payload: Partial<Settings> = {
                groq_api_key: providerKey || undefined,
                default_policy: defaultPol || undefined,
                audit_retention_days: retention ? parseInt(retention, 10) : undefined,
            };
            await api.updateSettings(payload);
        } catch {
            setError("Failed to save settings.");
        } finally {
            setSaving(false);
            setTimeout(() => setSaving(false), 500); // Visual cue
        }
    };

    const addAlias = async () => {
        if (!newCmd || (!newAlias && !newAp)) return;
        try {
            await api.createAlias({ command: newCmd, alias: newAlias || newCmd, policy: newAp || undefined });
            setNewCmd("");
            setNewAlias("");
            setNewAp("");
            load(); // refresh
        } catch {
            setError("Failed to add alias");
        }
    };

    const removeAlias = async (cmd: string) => {
        try {
            // API expects id or command
            const encoded = encodeURIComponent(cmd);
            await api.deleteAlias(encoded);
            load();
        } catch {
            setError("Failed to remove alias");
        }
    };

    if (loading) {
        return <div className="main-area"><div className="spinner" style={{ margin: "40px auto", display: "block" }} /></div>;
    }

    return (
        <div className="main-area fade-in">
            <PageHeader title="Settings" subtitle="Configure Onefend Agent Control">
                <button className="btn btn-primary" onClick={saveSettings} disabled={saving}>
                    <Save size={16} /> {saving ? "Saving…" : "Save Settings"}
                </button>
            </PageHeader>

            <div className="page-content" style={{ display: "flex", flexDirection: "column", gap: 24, maxWidth: 800 }}>
                {error && <div className="card" style={{ background: "var(--status-danger-bg)", color: "var(--status-danger)", border: "1px solid rgba(239, 68, 68, 0.3)" }}>{error}</div>}

                <div style={{ display: "flex", gap: 24, flexWrap: "wrap", alignItems: "flex-start" }}>
                    <div className="card flex-1" style={{ minWidth: 300 }}>
                        <div className="card-header">
                            <h3 className="card-title"><KeyRound size={18} /> AI Provider</h3>
                        </div>
                        <div className="form-group">
                            <label>Groq API Key</label>
                            <div style={{ display: "flex", gap: 8 }}>
                                <input
                                    type={showKey ? "text" : "password"}
                                    className="input font-mono"
                                    placeholder="gsk_..."
                                    value={providerKey}
                                    onChange={(e) => setProviderKey(e.target.value)}
                                />
                                <button
                                    className="btn btn-secondary btn-icon"
                                    title="Toggle visibility"
                                    onClick={() => setShowKey(!showKey)}
                                >
                                    {showKey ? <EyeOff size={16} /> : <Eye size={16} />}
                                </button>
                            </div>
                            <p className="text-muted" style={{ fontSize: 11, marginTop: 6 }}>
                                Used by ac-core's SemanticNotary to analyze agent commands. Get yours at console.groq.com
                            </p>
                        </div>
                        <div className="form-group mb-0">
                            <label>Default Policy</label>
                            <input
                                type="text"
                                className="input"
                                placeholder="e.g. developer"
                                value={defaultPol}
                                onChange={(e) => setDefaultPol(e.target.value)}
                            />
                            <p className="text-muted" style={{ fontSize: 11, marginTop: 6 }}>
                                Applied when no policy is specified in <code className="font-mono" style={{ background: 'var(--bg-app)', padding: '0 4px', borderRadius: '4px' }}>onefend-ac run</code>.
                            </p>
                        </div>
                    </div>

                    <div className="card flex-1" style={{ minWidth: 300 }}>
                        <div className="card-header">
                            <h3 className="card-title"><Archive size={18} /> Audit Retention</h3>
                        </div>
                        <div className="form-group">
                            <label>Retain Audit Logs (days)</label>
                            <input
                                type="number"
                                className="input"
                                placeholder="30"
                                value={retention}
                                onChange={(e) => setRetention(e.target.value)}
                            />
                            <p className="text-muted" style={{ fontSize: 11, marginTop: 6 }}>
                                Reports older than this will be eligible for cleanup. Leave blank to keep forever.
                            </p>
                        </div>
                    </div>
                </div>

                <div className="card">
                    <div className="card-header">
                        <h3 className="card-title"><Bot size={18} /> Agent Aliases</h3>
                        <span className="badge badge-primary">{aliases.length} registered</span>
                    </div>

                    <div style={{ background: "var(--bg-app)", padding: 16, borderRadius: 6, marginBottom: 20 }}>
                        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 140px 100px", gap: 12, alignItems: "end" }}>
                            <div className="form-group mb-0">
                                <label>Command (exact match)</label>
                                <input className="input font-mono text-sm" placeholder="python3 main.py" value={newCmd} onChange={e => setNewCmd(e.target.value)} />
                            </div>
                            <div className="form-group mb-0">
                                <label>Alias Name</label>
                                <input className="input" placeholder="My Bot" value={newAlias} onChange={e => setNewAlias(e.target.value)} />
                            </div>
                            <div className="form-group mb-0">
                                <label>Policy</label>
                                <input className="input" placeholder="developer" value={newAp} onChange={e => setNewAp(e.target.value)} />
                            </div>
                            <button className="btn btn-primary" onClick={addAlias} style={{ height: 36 }}>
                                <Plus size={14} /> Add
                            </button>
                        </div>
                    </div>

                    <div className="table-wrapper">
                        {aliases.length === 0 ? (
                            <div className="empty-state" style={{ padding: 30 }}>
                                <Bot size={32} strokeWidth={1.5} className="empty-state-icon" />
                                <h3 style={{ fontSize: 14 }}>No aliases yet</h3>
                                <p>Add aliases above or use <code className="font-mono text-sm" style={{ background: 'var(--bg-app)' }}>onefend-ac aliases add</code></p>
                            </div>
                        ) : (
                            <table>
                                <thead>
                                    <tr>
                                        <th>Command</th>
                                        <th>Alias</th>
                                        <th>Auto-Policy</th>
                                        <th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {aliases.map(a => (
                                        <tr key={a.command}>
                                            <td className="font-mono text-sm text-muted">{a.command}</td>
                                            <td style={{ fontWeight: 500 }}>{a.alias}</td>
                                            <td>{a.policy ? <span className="badge badge-info">{a.policy}</span> : <span className="text-muted">—</span>}</td>
                                            <td style={{ textAlign: "right" }}>
                                                <button className="btn btn-secondary btn-icon" onClick={() => removeAlias(a.command)}>
                                                    <Trash2 size={14} style={{ color: "var(--status-danger)" }} />
                                                </button>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        )}
                    </div>
                </div>
            </div>
        </div>
    );
}

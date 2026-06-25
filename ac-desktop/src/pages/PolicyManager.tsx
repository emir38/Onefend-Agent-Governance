import { useState, useEffect } from "react";
import PageHeader from "../components/layout/PageHeader";
import { api, PolicyMeta, PolicyDetail } from "../lib/api";
import { Plus, ChevronLeft, Pencil, Save, Trash2, FileText, Shield } from "lucide-react";
import "./PolicyManager.css";

export default function PolicyManager() {
    const [policies, setPolicies] = useState<PolicyMeta[]>([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);

    const [editingId, setEditingId] = useState<string | null>(null);
    const [editingDetail, setEditingDetail] = useState<PolicyDetail | null>(null);

    useEffect(() => {
        if (!editingId) {
            loadPolicies();
        }
    }, [editingId]);

    const loadPolicies = async () => {
        try {
            setLoading(true);
            setError(null);
            const res = await api.listPolicies();
            setPolicies(res.policies);
        } catch (err: any) {
            setError("Failed to fetch policies. Is the backend running?");
        } finally {
            setLoading(false);
        }
    };

    const editPolicy = async (id: string) => {
        try {
            const detail = await api.getPolicy(id);
            setEditingDetail(detail);
            setEditingId(id);
        } catch {
            setError("Failed to load policy details.");
        }
    };

    const renderList = () => {
        if (loading) return <div className="spinner" style={{ margin: "40px auto", display: "block" }} />;
        if (error) return <div className="card" style={{ background: "var(--status-danger-bg)", color: "var(--status-danger)", border: "1px solid rgba(239, 68, 68, 0.3)" }}>{error}</div>;

        if (policies.length === 0) {
            return (
                <div className="card empty-card">
                    <div className="empty-state">
                        <Shield size={44} className="empty-state-icon" strokeWidth={1.5} />
                        <h3>No policies found</h3>
                        <p>Create a governance policy to control your AI agents.</p>
                    </div>
                </div>
            );
        }

        return (
            <div className="policy-grid">
                {policies.map((p) => (
                    <div key={p.name} className="card policy-card">
                        <div className="policy-card-header">
                            <h3 className="policy-title">{p.display_name}</h3>
                            <span className="badge badge-primary">Built-In</span>
                        </div>
                        <div className="policy-role">{p.role}</div>
                        <p className="policy-desc">{p.description}</p>
                        <div className="policy-actions">
                            <button className="btn btn-secondary btn-sm" onClick={() => editPolicy(p.name)}>
                                <Pencil size={14} /> Edit
                            </button>
                        </div>
                    </div>
                ))}
            </div>
        );
    };

    const renderEditor = () => {
        if (!editingDetail) return <div className="spinner" />;
        return (
            <div className="card editor-card fade-in">
                <div className="editor-header">
                    <button className="btn btn-secondary btn-sm" onClick={() => setEditingId(null)}>
                        <ChevronLeft size={16} /> Back
                    </button>
                    <div className="flex gap-8">
                        <button className="btn btn-danger btn-sm">
                            <Trash2 size={16} /> Delete
                        </button>
                        <button className="btn btn-primary btn-sm">
                            <Save size={16} /> Save Changes
                        </button>
                    </div>
                </div>

                <div className="form-group mt-24">
                    <label>Display Name</label>
                    <input
                        className="input"
                        value={editingDetail.display_name}
                        onChange={(e) => setEditingDetail({ ...editingDetail, display_name: e.target.value })}
                    />
                </div>

                <div className="form-group">
                    <label>Role</label>
                    <input
                        className="input"
                        value={editingDetail.role}
                        onChange={(e) => setEditingDetail({ ...editingDetail, role: e.target.value })}
                    />
                </div>

                <div className="form-group">
                    <label>Description</label>
                    <textarea
                        className="input"
                        style={{ fontFamily: 'inherit', minHeight: 80 }}
                        value={editingDetail.description}
                        onChange={(e) => setEditingDetail({ ...editingDetail, description: e.target.value })}
                    />
                </div>

                <div className="form-group">
                    <label><FileText size={14} style={{ marginBottom: -2, marginRight: 4 }} /> AI Context</label>
                    <textarea
                        className="input font-mono"
                        style={{ minHeight: 200 }}
                        value={editingDetail.context}
                        onChange={(e) => setEditingDetail({ ...editingDetail, context: e.target.value })}
                    />
                </div>
            </div>
        );
    };

    return (
        <div className="main-area fade-in">
            <PageHeader
                title={editingId ? `Editing Policy: ${editingId}` : "Policy Manager"}
                subtitle="Create and edit agent governance policies"
            >
                {!editingId && (
                    <button className="btn btn-primary btn-sm">
                        <Plus size={16} /> New Policy
                    </button>
                )}
            </PageHeader>

            <div className="page-content">
                {editingId ? renderEditor() : renderList()}
            </div>
        </div>
    );
}

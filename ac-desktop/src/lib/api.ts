/**
 * Onefend Agent Control — Shared API Client
 * All calls target http://127.0.0.1:8000 (ac-core)
 */

const BASE = "http://127.0.0.1:8000";

async function apiFetch<T>(path: string, options?: RequestInit): Promise<T> {
    const res = await fetch(`${BASE}${path}`, {
        headers: { "Content-Type": "application/json", ...options?.headers },
        ...options,
    });
    if (!res.ok) {
        const err = await res.json().catch(() => ({ detail: res.statusText }));
        throw new Error(err.detail || `HTTP ${res.status}`);
    }
    return res.json() as Promise<T>;
}

// ── Types ──────────────────────────────────────────────────

export interface PolicyMeta {
    name: string;
    display_name: string;
    role: string;
    description: string;
}

export interface PolicyDetail extends PolicyMeta {
    context: string;
    rules: { allow?: string[]; deny?: string[] };
    raw_yaml: string;
}

export interface SessionSummary {
    session_id: string;
    policy: string | null;
    started_at: string | null;
    ended_at: string | null;
    summary: { total_commands: number; allowed: number; warned: number; blocked: number };
    clean: boolean;
    violation_count: number;
    status?: "active" | "closed";
    file?: string | null;
}

export interface AuditSessions {
    active: SessionSummary[];
    closed: SessionSummary[];
    total: number;
}

export interface SessionReport extends SessionSummary {
    violations: Array<{ cmd: string; action: string; risk: string; reason: string }>;
}

export interface AliasEntry {
    id: string;
    command: string;
    alias: string;
    policy: string | null;
    created_at: string;
}

export interface Settings {
    groq_api_key?: string;
    default_policy?: string;
    audit_retention_days?: number;
    theme?: string;
}

export interface HealthResponse {
    status: string;
    model: string;
    version?: string;
}

// ── Endpoints ──────────────────────────────────────────────

export const api = {
    health: () => apiFetch<HealthResponse>("/health"),

    // Policies
    listPolicies: () => apiFetch<{ policies: PolicyMeta[] }>("/policies"),
    getPolicy: (name: string) => apiFetch<PolicyDetail>(`/policies/${name}`),
    createPolicy: (data: Omit<PolicyDetail, "raw_yaml"> & { name: string }) =>
        apiFetch<{ status: string; name: string }>("/policies", { method: "POST", body: JSON.stringify(data) }),
    updatePolicy: (name: string, data: Partial<PolicyDetail>) =>
        apiFetch<{ status: string }>(`/policies/${name}`, { method: "PUT", body: JSON.stringify(data) }),
    deletePolicy: (name: string) =>
        apiFetch<{ status: string }>(`/policies/${name}`, { method: "DELETE" }),

    // Audit
    listSessions: (filter?: "clean" | "violations") =>
        apiFetch<AuditSessions>(`/audit/sessions${filter ? `?filter=${filter}` : ""}`),
    getSession: (id: string) => apiFetch<SessionReport>(`/audit/sessions/${id}`),

    // Aliases
    listAliases: () => apiFetch<{ aliases: AliasEntry[]; total: number }>("/aliases"),
    createAlias: (data: { command: string; alias: string; policy?: string }) =>
        apiFetch<{ status: string; id: string }>("/aliases", { method: "POST", body: JSON.stringify(data) }),
    deleteAlias: (id: string) =>
        apiFetch<{ status: string }>(`/aliases/${id}`, { method: "DELETE" }),

    // Settings
    getSettings: () => apiFetch<{ settings: Settings }>("/settings"),
    updateSettings: (data: Partial<Settings>) =>
        apiFetch<{ status: string; updated_keys: string[] }>("/settings", {
            method: "PUT", body: JSON.stringify(data),
        }),
};

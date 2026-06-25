import { NavLink } from "react-router-dom";
import { useState, useEffect } from "react";
import { api } from "../../lib/api";
import { Shield, LayoutGrid, ClipboardList, Settings } from "lucide-react";

interface NavItem {
    path: string;
    icon: React.ReactNode;
    label: string;
    badge?: number;
}

const NAV_ITEMS: NavItem[] = [
    { path: "/", icon: <LayoutGrid size={18} />, label: "Fleet Overview" },
    { path: "/policies", icon: <Shield size={18} />, label: "Policy Manager" },
    { path: "/audit", icon: <ClipboardList size={18} />, label: "Audit History" },
    { path: "/settings", icon: <Settings size={18} />, label: "Settings" },
];

export default function Sidebar() {
    const [apiOnline, setApiOnline] = useState<boolean | null>(null);
    const [version, setVersion] = useState<string>("");

    useEffect(() => {
        const check = async () => {
            try {
                const h = await api.health();
                setApiOnline(true);
                setVersion(h.version ?? "");
            } catch {
                setApiOnline(false);
            }
        };
        check();
        const interval = setInterval(check, 8000);
        return () => clearInterval(interval);
    }, []);

    return (
        <aside className="sidebar">
            {/* Logo */}
            <div className="sidebar-logo">
                <img
                    src="/onefend-logo.png"
                    alt="Onefend Agent Control"
                    style={{ height: 26, width: "auto" }}
                />
            </div>

            {/* Navigation */}
            <nav className="sidebar-nav" role="navigation" aria-label="Main navigation">
                <span className="nav-section-label">Navigation</span>

                {NAV_ITEMS.map((item) => (
                    <NavLink
                        key={item.path}
                        to={item.path}
                        end={item.path === "/"}
                        className={({ isActive }) => `nav-item${isActive ? " active" : ""}`}
                        id={`nav-${item.label.toLowerCase().replace(/\s+/g, "-")}`}
                    >
                        <span className="nav-icon" aria-hidden="true">{item.icon}</span>
                        <span>{item.label}</span>
                        {item.badge ? (
                            <span className="nav-badge" aria-label={`${item.badge} items`}>{item.badge}</span>
                        ) : null}
                    </NavLink>
                ))}
            </nav>

            {/* Footer: API status */}
            <div className="sidebar-footer">
                <div
                    className="sidebar-status"
                    style={
                        apiOnline === false
                            ? { background: "var(--status-danger-bg)", color: "var(--status-danger)" }
                            : {}
                    }
                >
                    <span
                        className={`status-dot ${apiOnline === false ? "offline" : apiOnline === null ? "warn" : ""}`}
                        aria-hidden="true"
                    />
                    {apiOnline === null && "Connecting…"}
                    {apiOnline === true && `Core Online${version ? ` · v${version}` : ""}`}
                    {apiOnline === false && "Core Offline"}
                </div>
            </div>
        </aside>
    );
}

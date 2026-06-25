import { Routes, Route } from "react-router-dom";
import Sidebar from "./components/layout/Sidebar";
import FleetOverview from "./pages/FleetOverview";
import PolicyManager from "./pages/PolicyManager";
import AuditHistory from "./pages/AuditHistory";
import SettingsPage from "./pages/SettingsPage";

export default function App() {
    return (
        <div className="app-shell">
            <Sidebar />
            <Routes>
                <Route path="/" element={<FleetOverview />} />
                <Route path="/policies" element={<PolicyManager />} />
                <Route path="/audit" element={<AuditHistory />} />
                <Route path="/settings" element={<SettingsPage />} />
            </Routes>
        </div>
    );
}

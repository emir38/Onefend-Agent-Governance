import { useState } from 'react';
import './ProcessMonitor.css';

export default function ProcessMonitor() {
    const [pid, setPid] = useState('');
    const [registeredPids, setRegisteredPids] = useState<number[]>([]);

    const handleRegister = () => {
        if (!pid) return;
        setRegisteredPids([...registeredPids, parseInt(pid)]);
        setPid('');
        // Here we would call the Rust command to register the PID
        // invoke('register_process', { pid: parseInt(pid) });
    };

    return (
        <div className="process-monitor">
            <h2>Process Monitor</h2>
            <div className="input-group">
                <input
                    type="number"
                    placeholder="Enter PID to monitor"
                    value={pid}
                    onChange={(e) => setPid(e.target.value)}
                />
                <button onClick={handleRegister}>Register PID</button>
            </div>

            <div className="process-list">
                <h3>Monitored Processes</h3>
                {registeredPids.length === 0 ? (
                    <p>No processes currently monitored.</p>
                ) : (
                    <ul>
                        {registeredPids.map((p) => (
                            <li key={p}>PID: {p} <span className="status">Active</span></li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}

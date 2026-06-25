import { useState, useEffect, useRef } from 'react';
import './EventStream.css';

// Event types matching Rust backend
type AegisEvent =
    | {
        type: 'Detected';
        id: string;
        timestamp: number;
        pid: number;
        ppid: number;
        command: string;
        session_id: string;
    }
    | {
        type: 'Allowed';
        id: string;
        timestamp: number;
        pid: number;
        command: string;
        session_id: string;
        verdict: VerdictInfo;
    }
    | {
        type: 'Blocked';
        id: string;
        timestamp: number;
        pid: number;
        command: string;
        session_id: string;
        verdict: VerdictInfo;
    }
    | {
        type: 'Pending';
        id: string;
        timestamp: number;
        pid: number;
        command: string;
        session_id: string;
        verdict: VerdictInfo; // Optional in Pending? Usually not, but following previous pattern
    };

type VerdictInfo = {
    risk_level: string;
    explanation: string;
    suggested_action: string;
};

type ConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'error';

export default function EventStream() {
    const [events, setEvents] = useState<AegisEvent[]>([]);
    const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('connecting');
    const [filter, setFilter] = useState<string>('all');
    const wsRef = useRef<WebSocket | null>(null);
    const reconnectTimeoutRef = useRef<number | null>(null);

    // WebSocket connection management
    useEffect(() => {
        connectWebSocket();

        return () => {
            if (wsRef.current) {
                wsRef.current.close();
            }
            if (reconnectTimeoutRef.current) {
                clearTimeout(reconnectTimeoutRef.current);
            }
        };
    }, []);

    const connectWebSocket = () => {
        try {
            const ws = new WebSocket('ws://127.0.0.1:9001');
            wsRef.current = ws;

            ws.onopen = () => {
                console.log('✅ WebSocket connected');
                setConnectionStatus('connected');
            };

            ws.onmessage = (event) => {
                try {
                    const data = JSON.parse(event.data);

                    // Skip connection message
                    if (data.type === 'CONNECTED') {
                        console.log('Onefend Sentry connected:', data.message);
                        return;
                    }

                    // Add new event to the list (with deduplication)
                    setEvents((prev) => {
                        // Check if event with this ID already exists
                        const exists = prev.some(e => e.id === data.id);
                        if (exists) {
                            console.log('⚠️ Duplicate event ignored:', data.id);
                            return prev; // Don't add duplicate
                        }
                        return [data, ...prev].slice(0, 1000); // Keep last 1000 events
                    });
                } catch (err) {
                    console.error('Failed to parse event:', err);
                }
            };

            ws.onerror = (error) => {
                console.error('❌ WebSocket error:', error);
                setConnectionStatus('error');
            };

            ws.onclose = () => {
                console.log('🔌 WebSocket disconnected');
                setConnectionStatus('disconnected');

                // Attempt reconnection after 3 seconds
                reconnectTimeoutRef.current = setTimeout(() => {
                    console.log('🔄 Attempting to reconnect...');
                    setConnectionStatus('connecting');
                    connectWebSocket();
                }, 3000);
            };
        } catch (err) {
            console.error('Failed to create WebSocket:', err);
            setConnectionStatus('error');
        }
    };

    // Filter events
    const filteredEvents = events.filter((event) => {
        if (filter === 'all') return true;
        return event.type.toLowerCase() === filter;
    });

    const formatTime = (ts: number) => {
        return new Date(ts).toLocaleTimeString();
    };

    return (
        <div className="event-stream">
            <div className="toolbar">
                <div className={`status-badge ${connectionStatus}`}>
                    {connectionStatus.toUpperCase()}
                </div>
                <div className="filters">
                    {['all', 'detected', 'allowed', 'blocked'].map((f) => (
                        <button
                            key={f}
                            className={`filter-btn ${filter === f ? 'active' : ''}`}
                            onClick={() => setFilter(f)}
                        >
                            {f.toUpperCase()}
                        </button>
                    ))}
                </div>
                <div className="stats">
                    Total: {events.length}
                </div>
            </div>

            <div className="events-list">
                {filteredEvents.length === 0 ? (
                    <div className="empty-state">No events waiting...</div>
                ) : (
                    filteredEvents.map((ev) => (
                        <div key={ev.id} className={`event-card ${ev.type.toLowerCase()}`}>
                            <div className="event-icon">
                                {ev.type === 'Detected' && '⚡'}
                                {ev.type === 'Allowed' && '✅'}
                                {ev.type === 'Blocked' && '⛔'}
                            </div>
                            <div className="event-details">
                                <div className="event-header">
                                    <span className="event-type">{ev.type.toUpperCase()}</span>
                                    <span className="event-time">{formatTime(ev.timestamp)}</span>
                                </div>
                                <div className="event-command">{ev.command}</div>
                                <div className="event-meta">
                                    PID: <span className="mono">{ev.pid}</span>
                                    {'verdict' in ev && (
                                        <>
                                            <span className="divider">|</span>
                                            Risk: <span className={`risk ${ev.verdict.risk_level.toLowerCase()}`}>
                                                {ev.verdict.risk_level}
                                            </span>
                                        </>
                                    )}
                                </div>
                                {'verdict' in ev && (
                                    <div className="event-explanation">
                                        {ev.verdict.explanation}
                                    </div>
                                )}
                            </div>
                        </div>
                    ))
                )}
            </div>
        </div>
    );
}

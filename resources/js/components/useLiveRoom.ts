import { useEffect, useState } from 'react';

interface Frame {
    event: string;
    payload: { count?: number; message?: string };
}

export function useLiveRoom(incidentId: string, onUpdate?: () => void) {
    const [frame, setFrame] = useState<Frame | null>(null);
    const [connected, setConnected] = useState(false);
    const [presence, setPresence] = useState<number | null>(null);

    useEffect(() => {
        const url = new URL(`/live/${incidentId}`, window.location.href);
        url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
        const socket = new WebSocket(url);
        socket.addEventListener('open', () => setConnected(true));
        socket.addEventListener('close', () => setConnected(false));
        socket.addEventListener('message', (message) => {
            if (typeof message.data !== 'string') {
                return;
            }
            const value: unknown = JSON.parse(message.data);
            if (!isFrame(value)) {
                return;
            }
            if (value.event === 'launch.presence' && typeof value.payload.count === 'number') {
                setPresence(value.payload.count);
            }
            if (value.event === 'launch.updated') {
                setFrame(value);
                onUpdate?.();
            }
        });

        return () => socket.close();
    }, [incidentId, onUpdate]);

    return { connected, frame, presence };
}

function isFrame(value: unknown): value is Frame {
    return (
        typeof value === 'object' &&
        value !== null &&
        'event' in value &&
        typeof value.event === 'string' &&
        'payload' in value &&
        typeof value.payload === 'object' &&
        value.payload !== null
    );
}

import { DurableObject } from 'cloudflare:workers';
import Worker, { IncidentTimeline as RustIncidentTimeline } from './build/worker/shim.mjs';
import { workflowEntrypoint } from './.workflow.mjs';

export const IncidentTimeline = RustIncidentTimeline.exposeClass(RustIncidentTimeline);
export default class LaunchWorker extends Worker {
    async fetch(request) {
        const url = new URL(request.url);
        const live = /^\/live\/([0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})$/.exec(
            url.pathname,
        );
        if (!live) {
            return super.fetch(request);
        }
        if (
            request.headers.get('Upgrade')?.toLowerCase() !== 'websocket' ||
            request.headers.get('Origin') !== url.origin
        ) {
            return new Response('Expected a same-origin WebSocket request.', { status: 403 });
        }
        return this.env.LIVE.getByName(live[1]).fetch(request);
    }
}

export class FeatureLive extends DurableObject {
    async fetch(request) {
        const url = new URL(request.url);
        if (url.pathname === '/broadcast' && request.method === 'POST') {
            const frame = JSON.stringify(await request.json());
            this.publish(frame);
            return new Response(null, { status: 204 });
        }
        const sockets = new WebSocketPair();
        this.ctx.acceptWebSocket(sockets[1]);
        this.publishPresence();
        return new Response(null, { status: 101, webSocket: sockets[0] });
    }

    webSocketClose(socket, code, reason) {
        this.publishPresence(socket);
        if (code >= 1000 && ![1004, 1005, 1006, 1015].includes(code) && code < 5000) {
            socket.close(code, reason);
        }
    }

    publishPresence(except) {
        const sockets = this.ctx
            .getWebSockets()
            .filter((socket) => socket !== except && socket.readyState === WebSocket.OPEN);
        this.publish(JSON.stringify({ event: 'launch.presence', payload: { count: sockets.length } }));
    }

    publish(frame) {
        for (const socket of this.ctx.getWebSockets()) {
            if (socket.readyState !== WebSocket.OPEN) {
                continue;
            }
            try {
                socket.send(frame);
            } catch {
                // A socket can close after its state has been read.
            }
        }
    }
}

export const IncidentFollowup = workflowEntrypoint(Worker, {
    workflow: 'incidents.acknowledgement',
    runId: (payload) => payload.id,
});

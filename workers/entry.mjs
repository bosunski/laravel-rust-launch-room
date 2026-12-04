import { DurableObject, WorkflowEntrypoint } from 'cloudflare:workers';
import Worker, { IncidentTimeline as RustIncidentTimeline } from './build/worker/shim.mjs';
export { LaunchRoom } from './build/worker/shim.mjs';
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

export class IncidentTimeline extends DurableObject {
    #timeline;

    constructor(ctx, env) {
        super(ctx, env);
        this.#timeline = new RustIncidentTimeline(ctx, env);
    }

    fetch(request) {
        return this.#timeline.fetch(request);
    }

    recordOpened() {
        return this.#timeline.recordOpened();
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

export class ReleaseApproval extends WorkflowEntrypoint {
    async run(event, step) {
        const runStep = async (name, options, work) => {
            return await step.do(name, options, (context) => work(context.attempt));
        };
        const wait = async (type, timeout) => {
            const signal = await step.waitForEvent(type, { type, timeout });
            return JSON.stringify(signal.payload);
        };
        const worker = new Worker(this.ctx, { ...this.env, __runReleaseStep: runStep, __waitReleaseEvent: wait });
        const response = await worker.fetch(
            new Request('https://workflow.internal/', {
                method: 'POST',
                body: JSON.stringify({
                    id: event.payload.id,
                    kind: event.payload.kind,
                    timestamp: event.timestamp.valueOf(),
                }),
            }),
        );
        if (!response.ok) {
            throw new Error(await response.text());
        }
    }
}

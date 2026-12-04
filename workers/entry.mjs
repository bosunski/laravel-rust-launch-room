import Worker, { IncidentTimeline as RustIncidentTimeline } from './build/worker/shim.mjs';
import { broadcastReceiver } from './.broadcast.mjs';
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

export const FeatureLive = broadcastReceiver({ presenceEvent: 'launch.presence' });

export const IncidentFollowup = workflowEntrypoint(Worker, {
    workflow: 'incidents.acknowledgement',
    runId: (payload) => payload.id,
});

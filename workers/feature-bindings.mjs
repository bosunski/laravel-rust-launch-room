export function beginRelease(env, id) {
    return begin(env, id, 'release');
}

export function beginIncident(env, id) {
    return begin(env, id, 'incident');
}

async function begin(env, id, kind) {
    try {
        await env.RELEASE_FLOW.create({ id, params: { id, kind } });
    } catch (error) {
        try {
            await (await env.RELEASE_FLOW.get(id)).status();
        } catch {
            throw error;
        }
    }
}

export async function approveRelease(env, id) {
    const run = await env.RELEASE_FLOW.get(id);
    await run.sendEvent({ type: 'release-approved', payload: true });
}

export async function acknowledgeIncident(env, id) {
    const run = await env.RELEASE_FLOW.get(id);
    await run.sendEvent({ type: 'incident-acknowledged', payload: true });
}

export async function recordIncidentOpened(env, id) {
    await env.INCIDENT_TIMELINES.getByName(id).recordOpened();
}

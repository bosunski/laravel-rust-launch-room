export async function beginIncident(env, id) {
    try {
        await env.INCIDENT_FOLLOWUP.create({ id, params: { id } });
    } catch (error) {
        try {
            await (await env.INCIDENT_FOLLOWUP.get(id)).status();
        } catch {
            throw error;
        }
    }
}

export async function acknowledgeIncident(env, id) {
    const run = await env.INCIDENT_FOLLOWUP.get(id);
    await run.sendEvent({ type: 'incident-acknowledged', payload: true });
}

export async function recordIncidentOpened(env, id) {
    await env.INCIDENT_TIMELINES.getByName(id).recordOpened();
}

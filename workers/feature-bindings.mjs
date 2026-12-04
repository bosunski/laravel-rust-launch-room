export async function beginRelease(env, id) {
    try {
        await env.RELEASE_FLOW.create({ id, params: { id } });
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

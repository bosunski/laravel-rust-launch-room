# Incident Desk

An incident response workspace built from the official Laravel Rust starter and deployed natively on Cloudflare Workers. Open a sample incident, share it with a teammate, add evidence, and publish updates to a public status page.

## Run locally

Install Node.js 24 and Rust 1.99 with rustup. Then run these commands from the repo root.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.99.0
cargo +1.99.0 install worker-build --version '=0.9.0' --locked
npm ci
npm run dev:workers
```

Open the URL printed by Wrangler. To trigger the scheduler locally, start the app with `npm run dev:workers -- --test-scheduled` and open `/cdn-cgi/handler/scheduled?cron=*+*+*+*+*`. For this demo, incidents are due for follow-up after one minute.

## Deploy to Cloudflare

```sh
npm exec -- wrangler login
npm run deploy:workers
```

Wrangler provisions the Worker and its D1, KV, R2, Queue, Workflow, and Durable Object bindings. Enable R2 on the account if prompted. Laravel applies the D1 and Durable Object migrations on first use. Choose another Worker name with `npm run deploy:workers -- --name my-incident-desk`.

The dev and deploy commands generate separate application keys on first use in `workers/.dev.vars` and `workers/.deploy.vars`. Keep your deployment key for future deploys to preserve sessions.

The D1 and per-incident SQLite migration sets live under `database/migrations/`. Laravel runs each set against its own connection.

## Try an incident

1. Open a sample incident or report one. Create a workspace account to regain access from another browser.
2. Share the team invite link to collaborate on the private timeline. Anyone with the link can add notes, attach evidence, and acknowledge that incident.
3. Acknowledge the incident, or let the workflow escalate it. Open incidents also receive a scheduled follow-up.
4. Publish customer updates to the public status page. Resolve the incident and export the private report.

Use sample data in the public deployment. The app keeps incident-response notes and evidence separate from customer-facing updates. Evidence uploads use Laravel validation and R2 storage with a 64 KB file limit and a bounded JSON payload because the pinned framework’s multipart parser requires a filesystem.

| Feature | Source |
| --- | --- |
| Models, relationships, and typed queries | [Models](src/models/) and [incident handlers](src/http/handlers/incidents.rs) |
| Laravel migrations | [D1](database/migrations/d1/) and [Durable Object SQLite](database/migrations/incident-timeline/) |
| Durable Object HTTP and RPC | [Rust object](src/worker/incident_timeline.rs) and [Worker exports](workers/entry.mjs) |
| Laravel queue and workflow | [Jobs](src/jobs/) and [workflows](src/workflows/) |
| Inertia pages | [Incident pages](resources/js/pages/Incidents/) |
| Minimal starter port | [Laravel Rust Workers starter](https://github.com/bosunski/laravel-rust-workers-starter) |

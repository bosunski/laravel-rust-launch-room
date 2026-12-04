# Laravel Rust on Cloudflare Workers

A public catalog of runnable integrations and a release workspace built from the official Laravel Rust starter. Use the catalog to try one feature, or open Launch Room to see how the integrations work together.

## Run locally

Install Node.js 24 and Rust 1.99 with rustup. Then run these commands from the repo root.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.99.0
cargo +1.99.0 install worker-build --version '=0.9.0' --locked
npm ci
npm run dev:workers
```

Open the URL printed by Wrangler. Local development uses workerd and local bindings. To exercise the scheduled handler locally, run `npm run dev:workers -- --test-scheduled` and open `/cdn-cgi/handler/scheduled?cron=*+*+*+*+*`. The scheduler demo shows the resulting timestamp.

## Deploy to Cloudflare

After installing the same tools and running `npm ci`, run

```sh
npm exec -- wrangler login
npm run deploy:workers
```

Wrangler provisions the Worker and its D1, KV, R2, Queue, Workflow, and Durable Object bindings. Enable R2 on the account if Wrangler requests it. Laravel applies the D1 schema on startup. To choose another Worker name, run `npm run deploy:workers -- --name my-launch-room`.

The dev and deploy commands generate separate application keys on first use in `workers/.dev.vars` and `workers/.deploy.vars`. Keep your deployment key for future deploys to preserve existing sessions. Both files and the deployment-specific Wrangler config are ignored by Git.

## Try a release

1. Open Launch Room and create a room. Share its edit link with a teammate.
2. Complete the checklist, then add release evidence. Another tab with the same room link will see updates through a WebSocket.
3. Request approval. Cloudflare Queues delivers the Laravel job that prepares the release, then a Laravel workflow waits for approval.
4. Approve and download the manifest that the workflow saves to R2.

Use sample data in the public demo. Anyone with a room link can edit that room.

| What | Where |
| --- | --- |
| Feature catalog and actions | [Inertia pages](resources/js/pages/) and [Laravel feature handlers](src/http/handlers/features.rs) |
| DB and bindings | [Worker services](src/worker/lab.rs), [D1 migrations](workers/lab-migrations/), [room migration](workers/room-migrations/) |
| Release lifecycle | [Room handlers](src/http/handlers/launch_room.rs) and [approval workflow](src/worker/release_workflow.rs) |
| Basic Workers port | [Laravel Rust Workers starter](https://github.com/bosunski/laravel-rust-workers-starter) |

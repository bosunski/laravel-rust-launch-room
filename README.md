# Launch Room

A shareable release checklist built on the official Laravel Rust starter. Create a room, add checks, and mark items complete as your team gets ready to ship. Anyone with the room link can edit it.

Laravel handles the routes, input validation, and session cookies. Inertia renders the React UI inside the Worker. Each room uses its own SQLite Durable Object with a Laravel migration and Laravel models. Wrangler creates the Durable Object binding on deploy.

## Run locally

Install Node.js 24 and Rust 1.99 with rustup. Then run these commands from the repo root.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.99.0
cargo +1.99.0 install worker-build --version '=0.9.0' --locked
npm ci
npm run dev:workers
```

Open the URL printed by Wrangler, usually `http://localhost:8787`. Local rooms are stored by Wrangler on your machine, and no Cloudflare login is needed for local development.

## Deploy to Cloudflare

After installing the same tools and running `npm ci`, run

```sh
npm exec -- wrangler login
npm run deploy:workers
```

Wrangler prints the public URL. To choose another Worker name, run `npm run deploy:workers -- --name my-launch-room`.

The dev and deploy commands generate separate application keys on first use in `workers/.dev.vars` and `workers/.deploy.vars`. Keep your deployment key for future deploys to preserve existing sessions. Both files are ignored by Git.

## Read the code

| What | Where |
| --- | --- |
| Start Laravel and route each room to its Durable Object | [Worker entry point](src/worker.rs) |
| Initialize the room and run its migration | [Durable Object](src/worker/room.rs), [migration](workers/room-migrations/2026_12_04_000000_create_launch_room.rs) |
| Validate forms and read or update checklist items | [Laravel handlers](src/http/handlers/launch_room.rs) |
| Render the pages | [Inertia pages](resources/js/pages/) |
| Learn the base Workers port | [Laravel Rust Workers starter](https://github.com/bosunski/laravel-rust-workers-starter) |

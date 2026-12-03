# Run the official starter on Cloudflare Workers

Build from the starter root with Node.js 24, Rust 1.99, `worker-build` 0.9.0, and Wrangler 4.170.0.

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build --version '=0.9.0' --locked
npm ci
npm run build:workers
(cd workers && worker-build --release -- --locked)
bash workers/smoke-local.sh
```

The Worker uses Laravel's encrypted cookie sessions. Create a local key once and keep it out of version control.

```sh
(umask 077; set -o noclobber; printf 'APP_KEY=base64:%s\n' "$(openssl rand -base64 32)" > workers/.dev.vars)
npx --yes --package=wrangler@4.170.0 -- wrangler dev --config workers/wrangler.jsonc
node workers/smoke.mjs http://127.0.0.1:8787
```

On Cloudflare, choose a Worker name in `workers/wrangler.jsonc`, set `APP_URL` to its deployment
URL, and supply `APP_KEY` as a Worker secret using `wrangler deploy --secrets-file` or the Cloudflare dashboard.
Keep the same key across releases. `INERTIA_SSR` controls the Worker gateway and defaults to `true`.

Rust runs the existing Laravel route and passes the Inertia page to React through a Wasm import. Vite builds the renderer from the starter's existing client entry. Wrangler serves the built browser assets, and the Rust build embeds the root view and its Vite asset tags. Both Rust and React run inside one Worker request.

The Worker uses the public [`laravel-workers` adapter](https://github.com/bosunski/laravel-workers-adapter)
with the `inertia-ssr` feature. The Worker manifest pins the adapter and the matching Laravel framework
fork revision. Update the two together so both use the same Laravel types.

## Changes on top of the starter

- `src/worker.rs` configures the app from Worker bindings, embeds the Laravel view, and passes requests to the adapter.
- `src/app.rs` and the Wasm module guards keep native database, authentication, and channel setup on the native target.
- `vite.config.ts`, the Inertia middleware, and `workers/build.rs` build and load the SSR renderer and asset manifest.
- `workers/Cargo.toml` and `workers/wrangler.jsonc` build the existing app as WebAssembly and serve its static assets.

The example uses cookie sessions and serves the official Welcome page with its existing routes and components.

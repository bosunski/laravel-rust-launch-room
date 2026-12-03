import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig(({ mode }) => ({
    ...(mode === 'workers-ssr' && {
        ssr: { noExternal: true, resolve: { conditions: ['workerd', 'worker', 'module', 'browser', 'production'] } },
        build: {
            outDir: 'workers/.ssr',
            ssrManifest: false,
            rollupOptions: { output: { entryFileNames: 'render.mjs', codeSplitting: false } },
        },
    }),
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(
            mode === 'workers-ssr'
                ? {
                      frameworks: {
                          package: '@inertiajs/react',
                          extensions: ['.tsx', '.jsx'],
                          extractDefault: true,
                          // The Rust Worker calls the renderer directly through Wasm bindings.
                          ssr: (configure) => `
                    import { renderToString } from 'react-dom/server';
                    const renderer = ${configure};
                    export async function renderPage(page) {
                        const render = await renderer;
                        return render(page, renderToString);
                    }
                `,
                      },
                  }
                : undefined,
        ),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));

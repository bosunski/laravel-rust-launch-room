import { spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const [command, ...args] = process.argv.slice(2);
if (command !== 'dev' && command !== 'deploy') {
    throw new Error('Use npm run dev:workers or npm run deploy:workers.');
}

const root = fileURLToPath(new URL('../', import.meta.url));
const workers = fileURLToPath(new URL('./', import.meta.url));
const secrets = fileURLToPath(new URL(command === 'dev' ? '.dev.vars' : '.deploy.vars', import.meta.url));

run('npm', ['run', 'build:workers'], root);
run('worker-build', ['--release', '--', '--locked'], workers);

try {
    writeFileSync(secrets, `APP_KEY=base64:${randomBytes(32).toString('base64')}\n`, { flag: 'wx', mode: 0o600 });
} catch (error) {
    if (error?.code !== 'EEXIST') {
        throw error;
    }
}

const options = command === 'dev' ? ['--local'] : ['--secrets-file', secrets];
run('wrangler', [command, '--config', 'workers/wrangler.jsonc', ...options, ...args], root);

function run(program, argv, cwd) {
    const result = spawnSync(program, argv, { cwd, stdio: 'inherit' });

    if (result.error) {
        throw result.error;
    }
    if (result.status !== 0) {
        process.exit(result.status ?? 1);
    }
}

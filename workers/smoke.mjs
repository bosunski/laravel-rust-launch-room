import assert from 'node:assert/strict';

const origin = process.argv[2];
const root = new URL('/', origin);
const response = await fetch(root);
const html = await response.text();
assert.equal(response.status, 200);
assert.match(response.headers.get('content-type'), /text\/html/);
assert.match(html, /<div(?=[^>]*\bid="app")(?=[^>]*\bdata-server-rendered="true")[^>]*>/);
assert.match(html, /<canvas[^>]*aria-hidden="true"/);
assert.match(html, /<a[^>]*>Documentation<\/a>/);
assert.match(html, /<img[^>]*alt="Laravel"/);
const app = html.match(/<script[^>]*src="(\/build\/assets\/app-[^"]+\.js)"/);
const style = html.match(/<link[^>]*href="(\/build\/assets\/app-[^"]+\.css)"/);
assert.ok(app);
assert.ok(style);
const [js, css] = await Promise.all([fetch(new URL(app[1], root)), fetch(new URL(style[1], root))]);
assert.equal(js.status, 200);
assert.match(js.headers.get('content-type'), /javascript/);
assert.equal(css.status, 200);
assert.match(css.headers.get('content-type'), /text\/css/);
const initialPage = html.match(/<script data-page="app" type="application\/json">([^<]+)<\/script>/);
assert.ok(initialPage);
const { version: assetVersion } = JSON.parse(initialPage[1]);
assert.ok(assetVersion);
const inertia = await fetch(root, {
    headers: {
        'X-Inertia': 'true',
        'X-Inertia-Version': assetVersion,
        'X-Requested-With': 'XMLHttpRequest',
    },
});
assert.equal(inertia.status, 200);
assert.equal(inertia.headers.get('x-inertia'), 'true');
const page = await inertia.json();
assert.equal(page.component, 'Welcome');
assert.match(page.props.laravelVersion, /^\d+\.\d+\.\d+/);
assert.equal(page.version, assetVersion);
const expired = await fetch(root, {
    headers: { 'X-Inertia': 'true', 'X-Inertia-Version': 'old', 'X-Requested-With': 'XMLHttpRequest' },
});
assert.equal(expired.status, 409);
assert.equal(new URL(expired.headers.get('x-inertia-location'), root).pathname, '/');
const health = await fetch(new URL('/up', root));
assert.equal(health.status, 200);
const version = await fetch(new URL('/api/version', root));
assert.equal(version.status, 200);
assert.equal((await version.json()).laravel, page.props.laravelVersion);
const notFound = await fetch(new URL('/missing', root));
assert.equal(notFound.status, 404);
assert.match(await notFound.text(), /data-server-rendered/);
console.log('SSR welcome HTML, JS/CSS assets, Inertia JSON, and routing passed');

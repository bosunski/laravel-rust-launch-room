export const features = [
    {
        id: 'routing',
        title: 'Routing and validation',
        service: 'Workers',
        description: 'Submit a value through a typed Laravel route.',
        input: 'Sample value',
        button: 'Validate request',
    },
    {
        id: 'inertia',
        title: 'Inertia SSR',
        service: 'Workers + Static Assets',
        description: 'See the React page rendered by Laravel, then submit an Inertia request.',
        button: 'Submit Inertia request',
    },
    {
        id: 'd1',
        title: 'Database and models',
        service: 'D1',
        description: 'Save a row through a Laravel model and load it with the query builder.',
        input: 'Record title',
        button: 'Create record',
    },
    {
        id: 'migrations',
        title: 'Schema and migrations',
        service: 'D1',
        description: 'Inspect the Laravel migrator’s execution ledger.',
        button: 'Read migration ledger',
    },
    {
        id: 'durable',
        title: 'Durable Object SQLite',
        service: 'Durable Objects',
        description: 'Create a room with its own SQLite database, migrations, and models.',
        href: '/launch-room',
    },
    {
        id: 'sessions',
        title: 'Sessions and CSRF',
        service: 'D1',
        description: 'Increment a value in your Laravel database session and reload the page.',
        button: 'Increment session counter',
    },
    {
        id: 'auth',
        title: 'Authentication',
        service: 'Workers + D1',
        description: 'Use a throwaway password to create and sign in to a demo account through Laravel.',
        input: 'Sample password',
        button: 'Sign in to demo account',
    },
    {
        id: 'cache',
        title: 'Cache reads across requests',
        service: 'Workers KV',
        description: 'Write a short-lived value and read it back in a separate request.',
        input: 'Cache value',
        button: 'Save cache value',
    },
    {
        id: 'storage',
        title: 'Storage and downloads',
        service: 'R2',
        description: 'Save a text file through Laravel’s R2 disk and download the result.',
        input: 'File contents',
        button: 'Write to R2',
    },
    {
        id: 'queues',
        title: 'Queue jobs and retries',
        service: 'Queues',
        description: 'Dispatch a Laravel job and see which delivery attempt completed it.',
        button: 'Dispatch Laravel job',
    },
    {
        id: 'workflows',
        title: 'Durable workflows',
        service: 'Workflows + R2',
        description: 'Start a Laravel workflow, send approval, and download the manifest.',
        button: 'Start approval workflow',
    },
    {
        id: 'scheduler',
        title: 'Task scheduling',
        service: 'Cron Triggers',
        description: 'See the latest real Cloudflare Cron invocation of Laravel’s scheduler.',
    },
    {
        id: 'broadcast',
        title: 'Broadcasting and WebSockets',
        service: 'Durable Objects',
        description: 'Send a Laravel broadcast and see the frame arrive over a WebSocket.',
        input: 'Message',
        button: 'Broadcast message',
    },
    {
        id: 'http',
        title: 'Outbound HTTP',
        service: 'Workers Fetch',
        description: 'Send a Laravel HTTP request to a fixed HTTPS endpoint.',
        button: 'Send HTTP request',
    },
    {
        id: 'observability',
        title: 'Logs and request IDs',
        service: 'Workers Logs',
        description: 'Write a structured log and see the ID that identifies it.',
        button: 'Write a log',
    },
];

export interface Receipt {
    id: string;
    label: string;
    status: string;
    detail: string;
}

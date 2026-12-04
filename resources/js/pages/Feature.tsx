import { Form, Head, Link, router } from '@inertiajs/react';
import LaunchHeader from '../components/LaunchHeader';
import { useLiveRoom } from '../components/useLiveRoom';
import { features, type Receipt } from '../features';

interface Props {
    feature: string;
    receipt: Receipt | null;
    channel: string | null;
    cachedValue: string | null;
    visits: number;
    account: string | null;
}

export default function Feature({ feature, receipt, channel, cachedValue, visits, account }: Props) {
    const entry = features.find(({ id }) => id === feature);
    const { connected, frame, presence } = useLiveRoom(channel);
    if (!entry) {
        return null;
    }

    return (
        <div className="launch-app">
            <Head title={entry.title} />
            <LaunchHeader />
            <main className="feature-main">
                <Link className="launch-source" href="/">
                    ← All features
                </Link>
                <section className="feature-intro">
                    <div>
                        <span className="feature-service">{entry.service}</span>
                        <h1>{entry.title}</h1>
                        <p>{entry.description}</p>
                    </div>
                </section>
                <div className="feature-detail">
                    <div className="feature-panel">
                        {entry.button && (
                            <Form action={`/features/${feature}`} method="post" className="launch-form">
                                {({ errors, processing }) => (
                                    <>
                                        {entry.input && (
                                            <>
                                                <label htmlFor="feature-value">{entry.input}</label>
                                                <input
                                                    id="feature-value"
                                                    name="value"
                                                    type={feature === 'auth' ? 'password' : 'text'}
                                                    autoComplete={feature === 'auth' ? 'new-password' : undefined}
                                                    required
                                                />
                                                {errors.value && (
                                                    <p className="launch-error" role="alert">
                                                        {errors.value}
                                                    </p>
                                                )}
                                            </>
                                        )}
                                        <div className="feature-actions">
                                            <button
                                                className="launch-primary"
                                                disabled={processing || (feature === 'broadcast' && !connected)}
                                            >
                                                {entry.button}
                                            </button>
                                            {feature === 'sessions' && (
                                                <button
                                                    className="launch-secondary"
                                                    name="action"
                                                    value="reset"
                                                    disabled={processing}
                                                >
                                                    Reset counter
                                                </button>
                                            )}
                                            {feature === 'queues' && (
                                                <button
                                                    className="launch-secondary"
                                                    name="action"
                                                    value="retry"
                                                    disabled={processing}
                                                >
                                                    Retry after a failure
                                                </button>
                                            )}
                                            {feature === 'workflows' && receipt?.status === 'waiting' && (
                                                <button
                                                    className="launch-secondary"
                                                    name="action"
                                                    value="approve"
                                                    disabled={processing}
                                                >
                                                    Approve release
                                                </button>
                                            )}
                                        </div>
                                    </>
                                )}
                            </Form>
                        )}
                        {feature === 'auth' && account && (
                            <Form action="/features/auth" method="post">
                                <input name="action" value="logout" type="hidden" />
                                <button className="launch-secondary">Sign out</button>
                            </Form>
                        )}
                        {['scheduler', 'queues', 'workflows'].includes(feature) && (
                            <button className="launch-secondary" type="button" onClick={() => router.reload()}>
                                Refresh status
                            </button>
                        )}
                    </div>
                    <section className="feature-panel" aria-live="polite">
                        <h2>Result</h2>
                        {feature === 'sessions' && (
                            <p>
                                Session counter: <strong>{visits}</strong>
                            </p>
                        )}
                        {feature === 'auth' && <p>{account ? `Signed in as ${account}` : 'Signed out'}</p>}
                        {feature === 'cache' && cachedValue !== null && (
                            <p>
                                KV returned: <strong>{cachedValue}</strong>
                            </p>
                        )}
                        {feature === 'broadcast' && (
                            <>
                                <p>{connected ? `Connected · ${presence ?? 1} socket(s)` : 'Connecting…'}</p>
                                {frame && (
                                    <p>
                                        Frame received: <strong>{frame.payload.message}</strong>
                                    </p>
                                )}
                            </>
                        )}
                        {receipt ? (
                            <>
                                <span className="feature-service">{receipt.status}</span>
                                <h3>{receipt.label}</h3>
                                <p>{receipt.detail}</p>
                                {(feature === 'storage' ||
                                    (feature === 'workflows' && receipt.status === 'published')) && (
                                    <a className="launch-secondary" href={`/features/${feature}/download`}>
                                        Download file
                                    </a>
                                )}
                            </>
                        ) : feature === 'scheduler' ? (
                            <p>Waiting for the first scheduled tick.</p>
                        ) : (
                            <p>Run this feature to see its receipt.</p>
                        )}
                    </section>
                </div>
                <Link className="launch-source" href="/launch-room">
                    Try the full release flow ↗
                </Link>
            </main>
        </div>
    );
}

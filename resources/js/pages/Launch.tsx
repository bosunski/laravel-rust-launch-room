import { Form, Head } from '@inertiajs/react';
import LaunchHeader from '../components/LaunchHeader';

export default function Launch() {
    return (
        <div className="launch-app">
            <Head title="Launch Room" />
            <LaunchHeader />
            <main className="launch-hero">
                <div className="launch-intro">
                    <h1>
                        Give your launch
                        <br />
                        <em>a room.</em>
                    </h1>
                    <p>Start a release checklist. Share one link with your team and see what’s ready to ship.</p>
                    <Form action="/rooms" method="post" className="launch-form">
                        {({ errors, processing }) => (
                            <>
                                <label htmlFor="launch-title">Release name</label>
                                <div className="launch-form-line">
                                    <input
                                        id="launch-title"
                                        name="title"
                                        placeholder="e.g. Summer release"
                                        required
                                        maxLength={72}
                                        aria-invalid={Boolean(errors.title)}
                                        aria-describedby={errors.title ? 'title-error' : undefined}
                                    />
                                    <button className="launch-primary" disabled={processing}>
                                        {processing ? 'Creating…' : 'Create room'} <span aria-hidden="true">↗</span>
                                    </button>
                                </div>
                                {errors.title && (
                                    <p className="launch-error" id="title-error" role="alert">
                                        {errors.title}
                                    </p>
                                )}
                            </>
                        )}
                    </Form>
                </div>
                <aside className="launch-preview" aria-label="Example release checklist">
                    <div className="launch-preview-content">
                        <span className="launch-kicker">Example room</span>
                        <h2>Summer release</h2>
                        <p>1 of 3 ready</p>
                        <progress value={1} max={3} aria-label="Example release readiness" />
                        <ul>
                            <li>
                                <span className="launch-mark is-complete" aria-hidden="true">
                                    ✓
                                </span>{' '}
                                Freeze the release scope
                            </li>
                            <li>
                                <span className="launch-mark" aria-hidden="true" /> Run the critical user journeys
                            </li>
                            <li>
                                <span className="launch-mark" aria-hidden="true" /> Confirm production health
                            </li>
                        </ul>
                    </div>
                </aside>
            </main>
            <footer className="launch-footer">
                Laravel for Rust <span>·</span> Cloudflare Workers
            </footer>
        </div>
    );
}

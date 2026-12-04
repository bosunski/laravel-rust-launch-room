import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';
import LaunchHeader from '../components/LaunchHeader';

const stages = [
    { id: 'build', name: 'Build' },
    { id: 'verify', name: 'Verify' },
    { id: 'release', name: 'Release' },
] as const;

interface Check {
    id: string;
    title: string;
    complete: number;
    stage: string;
}

interface Props {
    id: string;
    title: string;
    checks: Check[];
}

export default function Room({ id, title, checks }: Props) {
    const [shareStatus, setShareStatus] = useState('');
    const completed = checks.filter((check) => check.complete === 1).length;
    const ready = completed === checks.length;
    const roomUrl = `/rooms/${id}`;

    async function share() {
        try {
            await navigator.clipboard.writeText(window.location.href);
            setShareStatus('Room link copied.');
        } catch {
            setShareStatus('Copy the room link from your address bar.');
        }
    }

    return (
        <div className="launch-app">
            <Head title={title} />
            <LaunchHeader />
            <main className="room-main">
                <section className="room-heading">
                    <div>
                        <h1>{title}</h1>
                        <p>Release checklist</p>
                    </div>
                    <div className="room-share">
                        <button className="launch-secondary" type="button" onClick={share}>
                            Copy room link <span aria-hidden="true">↗</span>
                        </button>
                        <p role="status">{shareStatus || 'Anyone with the link can edit this room.'}</p>
                    </div>
                </section>
                <div className="room-grid">
                    <div className="room-checklist">
                        {stages.map((stage) => {
                            const items = checks.filter((check) => check.stage === stage.id);
                            return (
                                <section className="room-stage" key={stage.id}>
                                    <header>
                                        <h2>{stage.name}</h2>
                                        <span>
                                            {items.filter((item) => item.complete === 1).length}/{items.length}
                                        </span>
                                    </header>
                                    <ul>
                                        {items.map((item) => {
                                            const done = item.complete === 1;
                                            return (
                                                <li key={item.id}>
                                                    <Link
                                                        className="room-check"
                                                        as="button"
                                                        method="post"
                                                        href={`${roomUrl}/checks/${item.id}/${done ? 'reopen' : 'complete'}`}
                                                        preserveScroll
                                                        aria-pressed={done}
                                                    >
                                                        <span
                                                            className={`launch-mark${done ? ' is-complete' : ''}`}
                                                            aria-hidden="true"
                                                        >
                                                            {done && '✓'}
                                                        </span>
                                                        <span>{item.title}</span>
                                                    </Link>
                                                </li>
                                            );
                                        })}
                                    </ul>
                                </section>
                            );
                        })}
                    </div>
                    <aside className="room-sidebar">
                        <section className="room-readiness">
                            <h2>{ready ? 'Ready to ship' : 'Launch readiness'}</h2>
                            <p>
                                <strong>{completed}</strong>
                                <span> / {checks.length} complete</span>
                            </p>
                            <progress value={completed} max={checks.length} aria-label="Completed checklist items" />
                        </section>
                        <Form
                            action={`${roomUrl}/checks`}
                            method="post"
                            className="launch-form room-add"
                            resetOnSuccess={['title']}
                            options={{ preserveScroll: true }}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <h2>Add a check</h2>
                                    <label htmlFor="check-title">Checklist item</label>
                                    <input
                                        id="check-title"
                                        name="title"
                                        placeholder="e.g. Verify DNS records"
                                        maxLength={120}
                                        required
                                        aria-invalid={Boolean(errors.title)}
                                        aria-describedby={errors.title ? 'check-error' : undefined}
                                    />
                                    {errors.title && (
                                        <p className="launch-error" id="check-error" role="alert">
                                            {errors.title}
                                        </p>
                                    )}
                                    <label htmlFor="check-stage">Stage</label>
                                    <select
                                        id="check-stage"
                                        name="stage"
                                        defaultValue="verify"
                                        aria-invalid={Boolean(errors.stage)}
                                        aria-describedby={errors.stage ? 'stage-error' : undefined}
                                    >
                                        {stages.map((stage) => (
                                            <option value={stage.id} key={stage.id}>
                                                {stage.name}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.stage && (
                                        <p className="launch-error" id="stage-error" role="alert">
                                            {errors.stage}
                                        </p>
                                    )}
                                    <button className="launch-primary" disabled={processing}>
                                        {processing ? 'Adding…' : 'Add check'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </aside>
                </div>
            </main>
        </div>
    );
}

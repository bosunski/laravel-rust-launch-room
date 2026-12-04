import { Form, Link, router } from '@inertiajs/react';
import { useCallback } from 'react';
import EvidenceUpload from '../../components/EvidenceUpload';
import IncidentLayout, { State, Timestamp, type Incident } from '../../components/IncidentLayout';
import { useLiveRoom } from '../../components/useLiveRoom';

interface Props {
    incident: Incident;
    channel: string;
    shareUrl: string | null;
    statusUrl: string;
    timeline: { id: string; text: string; recorded_at: number }[];
    evidence: { id: string; name: string }[];
    report: boolean;
}

const attentionLabels: Record<string, string> = {
    queued: 'Follow-up queued',
    watching: 'Waiting for acknowledgement',
    escalated: 'Escalated',
    acknowledged: 'Acknowledged',
};

export default function Show({ incident, channel, shareUrl, statusUrl, timeline, evidence, report }: Props) {
    const route = `/incidents/${incident.id}`;
    const refresh = useCallback(() => router.reload({ only: ['incident', 'timeline', 'evidence', 'report'] }), []);
    const { connected, presence } = useLiveRoom(channel, refresh);
    const resolved = incident.state === 'resolved';

    return (
        <IncidentLayout title={incident.title} statusUrl={statusUrl}>
            <Link href="/" className="incident-back">
                ← Incidents
            </Link>
            <div className="incident-heading incident-detail-heading">
                <div>
                    <div className="incident-meta">
                        <span className="incident-severity" data-severity={incident.severity}>
                            {incident.severity}
                        </span>
                        <State value={incident.state} />
                        <span>{incident.service.name}</span>
                    </div>
                    <h1>{incident.title}</h1>
                    <p>
                        Opened <Timestamp value={incident.opened_at} />
                    </p>
                </div>
                {!resolved && incident.attention !== 'acknowledged' && (
                    <Form action={`${route}/acknowledgements`} method="post">
                        {({ processing }) => (
                            <button className="incident-button" disabled={processing}>
                                Acknowledge incident
                            </button>
                        )}
                    </Form>
                )}
            </div>

            <div className="incident-detail-grid">
                <section aria-labelledby="timeline-heading">
                    <header className="incident-section-header">
                        <h2 id="timeline-heading">Private timeline</h2>
                        <span className="incident-live" aria-live="polite">
                            {connected ? `${presence ?? 1} online` : 'Connecting…'}
                        </span>
                    </header>
                    <Form action={`${route}/timeline`} method="post" resetOnSuccess className="incident-form">
                        {({ errors, processing }) => (
                            <>
                                <label htmlFor="timeline-text">Response note</label>
                                <textarea
                                    id="timeline-text"
                                    name="text"
                                    rows={3}
                                    maxLength={1000}
                                    required
                                    placeholder="What changed?"
                                />
                                {errors.text && <p role="alert">{errors.text}</p>}
                                <button className="incident-button incident-secondary" disabled={processing}>
                                    Add note
                                </button>
                            </>
                        )}
                    </Form>
                    <ol className="incident-notes">
                        {timeline.map((entry) => (
                            <li key={entry.id}>
                                <Timestamp value={entry.recorded_at} />
                                <p>{entry.text}</p>
                            </li>
                        ))}
                    </ol>
                    {timeline.length === 0 && <p className="incident-muted">No response notes yet.</p>}
                </section>

                <aside className="incident-side">
                    <section>
                        <h2>Response</h2>
                        <p aria-live="polite">{attentionLabels[incident.attention] ?? incident.attention}</p>
                        {incident.reminded_at && (
                            <p className="incident-muted">
                                Follow-up due · <Timestamp value={incident.reminded_at} />
                            </p>
                        )}
                        {shareUrl && <a href={shareUrl}>Team invite link ↗</a>}
                    </section>
                    <section>
                        <h2>Evidence</h2>
                        <ul className="incident-files">
                            {evidence.map(({ id, name }) => (
                                <li key={id}>
                                    <a href={`${route}/evidence/${id}`}>{name} ↓</a>
                                </li>
                            ))}
                        </ul>
                        <EvidenceUpload action={`${route}/evidence`} />
                    </section>
                    {shareUrl && !resolved && (
                        <section>
                            <h2>Public update</h2>
                            <Form
                                action={`${route}/status-updates`}
                                method="post"
                                resetOnSuccess
                                className="incident-form"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <label htmlFor="state">Status</label>
                                        <select id="state" name="state" defaultValue={incident.state}>
                                            <option value="investigating">Investigating</option>
                                            <option value="monitoring">Monitoring</option>
                                            <option value="resolved">Resolved</option>
                                        </select>
                                        {errors.state && <p role="alert">{errors.state}</p>}
                                        <label htmlFor="public-message">Customer message</label>
                                        <textarea
                                            id="public-message"
                                            name="message"
                                            rows={3}
                                            maxLength={700}
                                            required
                                        />
                                        {errors.message && <p role="alert">{errors.message}</p>}
                                        <button className="incident-button incident-secondary" disabled={processing}>
                                            Publish update
                                        </button>
                                    </>
                                )}
                            </Form>
                        </section>
                    )}
                    {resolved && (
                        <section>
                            <h2>Incident report</h2>
                            {report ? (
                                <a href={`${route}/report`}>Download report ↓</a>
                            ) : (
                                <Form action={`${route}/report`} method="post">
                                    {({ processing }) => (
                                        <button className="incident-button incident-secondary" disabled={processing}>
                                            Export report
                                        </button>
                                    )}
                                </Form>
                            )}
                        </section>
                    )}
                </aside>
            </div>
        </IncidentLayout>
    );
}

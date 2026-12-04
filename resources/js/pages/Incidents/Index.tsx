import { Form, Link } from '@inertiajs/react';
import IncidentLayout, { State, Timestamp, type Incident } from '../../components/IncidentLayout';

interface Props {
    incidents: {
        data: Incident[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    filter: string;
    account: string | null;
    statusUrl: string;
}

const filters = [
    { label: 'Active', state: 'active', href: '/' },
    { label: 'Resolved', state: 'resolved', href: '/?state=resolved' },
    { label: 'All incidents', state: 'all', href: '/?state=all' },
];

export default function Index({ incidents, filter, statusUrl, account }: Props) {
    return (
        <IncidentLayout title="Incidents" statusUrl={statusUrl}>
            <div className="incident-account">
                {account ? (
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <>
                                <span>{account}</span>
                                <button disabled={processing}>Sign out</button>
                            </>
                        )}
                    </Form>
                ) : (
                    <Link href="/login">Sign in</Link>
                )}
            </div>
            <div className="incident-heading">
                <div>
                    <h1>Incidents</h1>
                    <p>Coordinate response and keep customers informed.</p>
                </div>
                <Link className="incident-button" href="/incidents/create">
                    Report incident
                </Link>
            </div>

            <nav className="incident-tabs" aria-label="Filter incidents">
                {filters.map(({ label, state, href }) => (
                    <Link key={state} href={href} aria-current={filter === state ? 'page' : undefined}>
                        {label}
                    </Link>
                ))}
            </nav>

            {incidents.data.length > 0 ? (
                <ul className="incident-list">
                    {incidents.data.map((incident) => (
                        <li key={incident.id}>
                            <Link href={`/incidents/${incident.id}`}>
                                <span className="incident-severity" data-severity={incident.severity}>
                                    {incident.severity}
                                </span>
                                <span className="incident-list-title">
                                    <strong>{incident.title}</strong>
                                    <small>
                                        {incident.service.name} · <Timestamp value={incident.opened_at} />
                                    </small>
                                </span>
                                <State value={incident.state} />
                                <span className="incident-row-arrow" aria-hidden="true">
                                    →
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            ) : (
                <div className="incident-empty">
                    <h2>{filter === 'resolved' ? 'No resolved incidents' : 'No incidents to show'}</h2>
                    {filter === 'active' && (
                        <>
                            <p>Open a sample checkout incident to try the response workflow.</p>
                            <Form action="/incidents" method="post">
                                {({ processing }) => (
                                    <>
                                        <input type="hidden" name="title" value="Checkout returns errors" />
                                        <input type="hidden" name="service_id" value="checkout" />
                                        <input type="hidden" name="severity" value="P1" />
                                        <button className="incident-button incident-secondary" disabled={processing}>
                                            Try sample incident
                                        </button>
                                    </>
                                )}
                            </Form>
                        </>
                    )}
                </div>
            )}

            {(incidents.prev_page_url || incidents.next_page_url) && (
                <nav aria-label="Incident pages" className="incident-pagination">
                    {incidents.prev_page_url && <Link href={incidents.prev_page_url}>← Previous</Link>}
                    {incidents.next_page_url && <Link href={incidents.next_page_url}>Next →</Link>}
                </nav>
            )}
        </IncidentLayout>
    );
}

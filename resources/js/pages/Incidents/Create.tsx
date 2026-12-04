import { Form, Link } from '@inertiajs/react';
import IncidentLayout from '../../components/IncidentLayout';

interface Props {
    services: [string, string][];
}

export default function Create({ services }: Props) {
    return (
        <IncidentLayout title="Report incident">
            <Link href="/" className="incident-back">
                ← Incidents
            </Link>
            <div className="incident-heading">
                <div>
                    <h1>Report incident</h1>
                    <p>Open a private response workspace for an affected service.</p>
                </div>
            </div>
            <Form action="/incidents" method="post" className="incident-form incident-form-narrow">
                {({ errors, processing }) => (
                    <>
                        <label htmlFor="title">Incident title</label>
                        <input id="title" name="title" autoComplete="off" maxLength={120} required />
                        {errors.title && <p role="alert">{errors.title}</p>}
                        <label htmlFor="service">Affected service</label>
                        <select id="service" name="service_id" required>
                            {services.map(([value, name]) => (
                                <option key={value} value={value}>
                                    {name}
                                </option>
                            ))}
                        </select>
                        {errors.service_id && <p role="alert">{errors.service_id}</p>}
                        <label htmlFor="severity">Severity</label>
                        <select id="severity" name="severity" defaultValue="P2">
                            <option value="P1">P1 · Major outage</option>
                            <option value="P2">P2 · Degraded service</option>
                            <option value="P3">P3 · Minor issue</option>
                        </select>
                        {errors.severity && <p role="alert">{errors.severity}</p>}
                        <button className="incident-button" disabled={processing}>
                            Open incident
                        </button>
                    </>
                )}
            </Form>
        </IncidentLayout>
    );
}

import IncidentLayout, { State, Timestamp } from '../../components/IncidentLayout';

interface Props {
    updates: { service_name: string; message: string; state: string; published_at: number }[];
}

export default function Status({ updates }: Props) {
    return (
        <IncidentLayout title="Service status">
            <div className="incident-heading">
                <div>
                    <h1>Service status</h1>
                    <p>Published updates for this workspace.</p>
                </div>
            </div>
            {updates.length === 0 ? (
                <p className="incident-empty">No public updates have been posted.</p>
            ) : (
                <ol className="incident-notes incident-public-notes">
                    {updates.map((update, index) => (
                        <li key={`${update.published_at}-${index}`}>
                            <div className="incident-meta">
                                <strong>{update.service_name}</strong>
                                <State value={update.state} />
                            </div>
                            <Timestamp value={update.published_at} />
                            <p>{update.message}</p>
                        </li>
                    ))}
                </ol>
            )}
        </IncidentLayout>
    );
}

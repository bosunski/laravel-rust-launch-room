import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface LayoutProps {
    title: string;
    statusUrl?: string;
    children: ReactNode;
}

export default function IncidentLayout({ title, statusUrl, children }: LayoutProps) {
    return (
        <div className="incident-app">
            <Head title={title} />
            <header className="incident-bar">
                <div className="incident-wrap">
                    <Link href="/" className="incident-brand">
                        <span className="incident-mark" aria-hidden="true">
                            !
                        </span>
                        Incident Desk
                    </Link>
                    <nav aria-label="Main navigation">
                        {statusUrl && <a href={statusUrl}>Public status ↗</a>}
                        <a href="https://github.com/bosunski/laravel-rust-launch-room">Source ↗</a>
                    </nav>
                </div>
            </header>
            <main className="incident-wrap incident-main">{children}</main>
        </div>
    );
}

export interface Incident {
    id: string;
    title: string;
    severity: string;
    state: string;
    opened_at: number;
    attention: string;
    reminded_at: number | null;
    service: { name: string };
}

export function Timestamp({ value }: { value: number }) {
    const date = new Date(value);
    const formatted = new Intl.DateTimeFormat('en-GB', {
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
        timeZone: 'UTC',
        hourCycle: 'h23',
    }).format(date);
    return <time dateTime={date.toISOString()}>{formatted} UTC</time>;
}

export function State({ value }: { value: string }) {
    return (
        <span className="incident-state" data-state={value}>
            {value}
        </span>
    );
}

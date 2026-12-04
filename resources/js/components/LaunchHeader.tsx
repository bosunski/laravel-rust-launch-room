import { Link } from '@inertiajs/react';

export default function LaunchHeader() {
    return (
        <header className="launch-header">
            <Link href="/" className="launch-brand">
                <span className="launch-logo" aria-hidden="true">
                    ↗
                </span>
                Launch Room
            </Link>
            <a
                className="launch-source"
                href="https://github.com/bosunski/laravel-rust-launch-room"
                target="_blank"
                rel="noreferrer"
            >
                Source <span aria-hidden="true">↗</span>
            </a>
        </header>
    );
}

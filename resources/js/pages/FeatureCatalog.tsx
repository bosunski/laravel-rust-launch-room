import { Head, Link } from '@inertiajs/react';
import LaunchHeader from '../components/LaunchHeader';
import { features } from '../features';

export default function FeatureCatalog() {
    return (
        <div className="launch-app">
            <Head title="Laravel on Cloudflare Workers" />
            <LaunchHeader />
            <main className="feature-main">
                <section className="feature-intro">
                    <div>
                        <h1>
                            Laravel on <em>Workers.</em>
                        </h1>
                        <p>Run a feature on its own, or put them together in a release room.</p>
                    </div>
                    <Link className="launch-primary" href="/launch-room">
                        Open Launch Room <span aria-hidden="true">↗</span>
                    </Link>
                </section>
                <div className="feature-grid">
                    {features.map((feature) => (
                        <Link
                            className="feature-card"
                            href={feature.href ?? `/features/${feature.id}`}
                            key={feature.id}
                        >
                            <span className="feature-service">{feature.service}</span>
                            <h2>
                                {feature.title} <span aria-hidden="true">↗</span>
                            </h2>
                            <p>{feature.description}</p>
                        </Link>
                    ))}
                </div>
            </main>
        </div>
    );
}

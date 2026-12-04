import { Form, Link } from '@inertiajs/react';
import IncidentLayout from '../../components/IncidentLayout';

export default function Account({ registering }: { registering: boolean }) {
    const title = registering ? 'Create workspace account' : 'Sign in';
    return (
        <IncidentLayout title={title}>
            <Link href="/" className="incident-back">
                ← Incidents
            </Link>
            <div className="incident-heading">
                <h1>{title}</h1>
            </div>
            <Form
                action={registering ? '/register' : '/login'}
                method="post"
                className="incident-form incident-form-narrow"
            >
                {({ errors, processing }) => (
                    <>
                        {registering && (
                            <>
                                <label htmlFor="account-name">Display name</label>
                                <input id="account-name" name="name" autoComplete="nickname" maxLength={80} required />
                                {errors.name && <p role="alert">{errors.name}</p>}
                            </>
                        )}
                        <label htmlFor="account-email">Email</label>
                        <input
                            id="account-email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            maxLength={254}
                            required
                        />
                        {errors.email && <p role="alert">{errors.email}</p>}
                        <label htmlFor="account-password">Password</label>
                        <input
                            id="account-password"
                            name="password"
                            type="password"
                            autoComplete={registering ? 'new-password' : 'current-password'}
                            minLength={registering ? 12 : undefined}
                            required
                        />
                        {errors.password && <p role="alert">{errors.password}</p>}
                        <button className="incident-button" disabled={processing}>
                            {title}
                        </button>
                        {registering ? (
                            <Link className="incident-back" href="/login">
                                Already have an account? Sign in
                            </Link>
                        ) : (
                            <Link className="incident-back" href="/register">
                                Create a workspace account
                            </Link>
                        )}
                    </>
                )}
            </Form>
        </IncidentLayout>
    );
}

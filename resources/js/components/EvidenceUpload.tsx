import { useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

// The Workers build sends bounded JSON because Laravel's multipart parser requires a filesystem.
export default function EvidenceUpload({ action }: { action: string }) {
    const form = useForm({ name: '', content: '' });
    const [encoding, setEncoding] = useState(false);

    async function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const element = event.currentTarget;
        const file = new FormData(element).get('file');
        if (!(file instanceof File) || file.size === 0 || file.size > 64 * 1024) {
            form.setError('content', 'Choose a file up to 64 KB.');
            return;
        }

        form.clearErrors();
        setEncoding(true);
        try {
            const bytes = new Uint8Array(await file.arrayBuffer());
            const chunks: string[] = [];
            for (let offset = 0; offset < bytes.length; offset += 4096) {
                chunks.push(String.fromCharCode(...bytes.subarray(offset, offset + 4096)));
            }
            const content = btoa(chunks.join(''));
            form.transform(() => ({ name: file.name, content }));
            form.post(action, { preserveScroll: true, onSuccess: () => element.reset() });
        } catch {
            form.setError('content', 'The file could not be read. Choose it again.');
        } finally {
            setEncoding(false);
        }
    }

    return (
        <form onSubmit={submit} className="incident-form">
            <label htmlFor="evidence">Attach PNG, JPEG or PDF · 64 KB max</label>
            <input id="evidence" name="file" type="file" accept=".png,.jpg,.jpeg,.pdf" required />
            {(form.errors.content || form.errors.name) && <p role="alert">{form.errors.content || form.errors.name}</p>}
            <button className="incident-button incident-secondary" disabled={encoding || form.processing}>
                Attach file
            </button>
        </form>
    );
}

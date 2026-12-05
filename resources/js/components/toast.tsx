import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

const TOAST_DURATION_MS = 4000;

/** Shows the `toast` value a handler flashes with `toast(...)` from `src/http.rs`. */
export function Toast() {
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined;

        const stop = router.on('flash', (event) => {
            const { toast } = event.detail.flash;
            if (!toast) return;

            clearTimeout(timer);
            setMessage(toast);
            timer = setTimeout(() => setMessage(null), TOAST_DURATION_MS);
        });

        return () => {
            stop();
            clearTimeout(timer);
        };
    }, []);

    if (!message) return null;

    return (
        <div
            role="status"
            className="fixed right-6 bottom-6 animate-in rounded-lg bg-primary px-4 py-3 text-sm text-primary-foreground shadow-lg fade-in slide-in-from-bottom-2"
        >
            {message}
        </div>
    );
}

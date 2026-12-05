import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import AppLayout from '@/layouts/app-layout';

/** Pages rendered without the app chrome. */
const BARE_PAGES = new Set(['error']);
const PROGRESS_COLOR = '#e8481c';

void createInertiaApp({
    serverHead: true,
    layout: (name) => (BARE_PAGES.has(name) ? null : AppLayout),
    progress: {
        color: PROGRESS_COLOR,
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

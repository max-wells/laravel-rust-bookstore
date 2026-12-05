import { Link } from '@inertiajs/react';

import { routes } from '@/lib/routes';

type Props = {
    error: {
        status: number;
        message: string;
    };
};

export default function Error({ error }: Props) {
    return (
        <main className="flex min-h-screen flex-col items-center justify-center gap-6 px-6 text-center">
            <p className="font-serif text-8xl text-brand">{error.status}</p>
            <p className="text-muted-foreground">{error.message}</p>
            <Link href={routes.home} className="text-sm underline underline-offset-4 hover:text-brand">
                Back home
            </Link>
        </main>
    );
}

import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowRight, Lock } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { routes } from '@/lib/routes';

export default function Home() {
    const { auth } = usePage().props;

    return (
        <>
            <Head title="Home" />

            <section className="mx-auto max-w-2xl space-y-6 py-20 text-center">
                <h1 className="font-serif text-6xl tracking-tight">
                    Good books, honest reviews<span className="text-brand">.</span>
                </h1>
                <p className="text-lg text-muted-foreground">
                    A small shelf of classics, from Middle-earth to the far edge of the Foundation, each one rated by
                    the people who read it.
                </p>

                {auth.user ? (
                    <Button asChild size="lg">
                        <Link href={routes.books.index}>
                            Browse the catalog <ArrowRight />
                        </Link>
                    </Button>
                ) : (
                    <div className="space-y-4">
                        <p className="flex items-center justify-center gap-2 text-sm text-muted-foreground">
                            <Lock className="size-4" /> Sign in to see the books.
                        </p>
                        <Button asChild size="lg">
                            <Link href={routes.login}>Log in</Link>
                        </Button>
                    </div>
                )}
            </section>
        </>
    );
}

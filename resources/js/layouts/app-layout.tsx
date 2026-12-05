import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Toast } from '@/components/toast';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ROLE_LABELS } from '@/lib/roles';
import { routes } from '@/lib/routes';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, auth } = usePage().props;

    return (
        <div className="flex min-h-screen flex-col">
            <header className="border-b">
                <nav className="mx-auto flex h-16 max-w-6xl items-center gap-6 px-6">
                    <Link href={routes.home} className="font-serif text-2xl tracking-tight">
                        {name}
                        <span className="text-brand">.</span>
                    </Link>

                    <div className="flex items-center gap-1 text-sm">
                        {auth.user && <NavLink href={routes.books.index}>Catalog</NavLink>}
                        {auth.can.manage_books && <NavLink href={routes.books.create}>Add a book</NavLink>}
                        {auth.can.manage_users && <NavLink href={routes.users.index}>Users</NavLink>}
                    </div>

                    <div className="ml-auto flex items-center gap-3 text-sm">
                        {auth.user ? (
                            <>
                                <span className="hidden sm:inline">{auth.user.name}</span>
                                <Badge variant="secondary">{ROLE_LABELS[auth.user.role]}</Badge>
                                <Form action={routes.logout} method="post">
                                    <Button type="submit" variant="ghost" size="sm">
                                        Log out
                                    </Button>
                                </Form>
                            </>
                        ) : (
                            <Button asChild size="sm">
                                <Link href={routes.login}>Log in</Link>
                            </Button>
                        )}
                    </div>
                </nav>
            </header>

            <main className="mx-auto w-full max-w-6xl flex-1 px-6 py-10">{children}</main>

            <footer className="border-t py-6 text-center text-xs text-muted-foreground">
                Built with Laravel for Rust, Inertia and React.
            </footer>

            <Toast />
        </div>
    );
}

function NavLink({ href, children }: { href: string; children: ReactNode }) {
    const { url } = usePage();
    const active = url === href;

    return (
        <Link
            href={href}
            className={`rounded-md px-3 py-1.5 transition-colors hover:bg-accent ${active ? 'font-medium text-foreground' : 'text-muted-foreground'}`}
        >
            {children}
        </Link>
    );
}

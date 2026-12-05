import type { ReactNode } from 'react';

export function AuthCard({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="mx-auto max-w-sm py-8">
            <h1 className="mb-8 text-center font-serif text-4xl tracking-tight">{title}</h1>
            <div className="rounded-lg border bg-card p-6 shadow-sm">{children}</div>
        </div>
    );
}

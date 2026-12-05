import { Link } from '@inertiajs/react';

import type { PaginatorLink } from '@/types';

/** Laravel labels its arrows as HTML entities (`&laquo; Previous`). */
function decode(label: string) {
    return label.replace('&laquo;', '←').replace('&raquo;', '→');
}

export function Pagination({ links }: { links: PaginatorLink[] }) {
    if (links.length <= 3) return null;

    return (
        <nav className="flex flex-wrap items-center justify-center gap-1 text-sm">
            {links.map((link, index) =>
                link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        preserveScroll
                        className={`rounded-md px-3 py-1.5 transition-colors ${link.active ? 'bg-primary text-primary-foreground' : 'hover:bg-accent'}`}
                    >
                        {decode(link.label)}
                    </Link>
                ) : (
                    <span key={index} className="px-3 py-1.5 text-muted-foreground">
                        {decode(link.label)}
                    </span>
                ),
            )}
        </nav>
    );
}

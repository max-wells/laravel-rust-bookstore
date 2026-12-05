import { Form, Head, Link } from '@inertiajs/react';
import { cn } from 'cn';
import { Search } from 'lucide-react';

import { BookCard } from '@/components/book-card';
import { Pagination } from '@/components/pagination';
import { Input } from '@/components/ui/input';
import { routes } from '@/lib/routes';
import type { Author, Book, Paginator } from '@/types';

type Props = {
    books: Paginator<Book>;
    authors: Author[];
    filters: {
        author: string | null;
        q: string | null;
    };
};

export default function Index({ books, authors, filters }: Props) {
    return (
        <>
            <Head title="Catalog" />

            <section className="mb-10 space-y-3">
                <h1 className="font-serif text-5xl tracking-tight">The catalog</h1>
                <p className="text-muted-foreground">
                    {books.total} books, from Middle-earth to the far edge of the Foundation.
                </p>
            </section>

            <Form action={routes.books.index} method="get" className="mb-6 max-w-md">
                {filters.author && <input type="hidden" name="author" value={filters.author} />}
                <div className="relative">
                    <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
                    <Input
                        name="q"
                        defaultValue={filters.q ?? ''}
                        placeholder="Search by title"
                        className="h-10 pl-9"
                    />
                </div>
            </Form>

            <div className="mb-10 flex flex-wrap gap-2">
                <AuthorChip href={routes.books.index} active={!filters.author}>
                    All authors
                </AuthorChip>
                {authors.map((author) => (
                    <AuthorChip
                        key={author.id}
                        href={`${routes.books.index}?author=${author.slug}`}
                        active={filters.author === author.slug}
                    >
                        {author.name}
                    </AuthorChip>
                ))}
            </div>

            {books.data.length === 0 ? (
                <p className="py-20 text-center text-muted-foreground">No book matches this search.</p>
            ) : (
                <div className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3 lg:grid-cols-4">
                    {books.data.map((book) => (
                        <BookCard key={book.id} book={book} />
                    ))}
                </div>
            )}

            <div className="mt-12">
                <Pagination links={books.links} />
            </div>
        </>
    );
}

function AuthorChip({ href, active, children }: { href: string; active: boolean; children: string }) {
    return (
        <Link
            href={href}
            preserveScroll
            className={cn(
                'rounded-full border px-3 py-1 text-sm transition-colors',
                active ? 'border-primary bg-primary text-primary-foreground' : 'hover:bg-accent',
            )}
        >
            {children}
        </Link>
    );
}

import { Head, Link } from '@inertiajs/react';
import { Pencil } from 'lucide-react';

import { BookCard } from '@/components/book-card';
import { Button } from '@/components/ui/button';
import { routes } from '@/lib/routes';
import type { Author, Book } from '@/types';

type Props = {
    author: Author;
    books: Book[];
    can_edit: boolean;
};

export default function Show({ author, books, can_edit }: Props) {
    return (
        <>
            <Head title={author.name} />

            <section className="mb-12 max-w-2xl space-y-3">
                <p className="text-sm tracking-widest text-muted-foreground uppercase">Author</p>
                <h1 className="font-serif text-5xl tracking-tight">{author.name}</h1>
                {author.bio && <p className="text-lg leading-relaxed text-muted-foreground">{author.bio}</p>}
                {can_edit && (
                    <Button asChild variant="outline">
                        <Link href={routes.authors.edit(author.slug)}>
                            <Pencil /> Edit author
                        </Link>
                    </Button>
                )}
            </section>

            <div className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3 lg:grid-cols-4">
                {books.map((book) => (
                    <BookCard key={book.id} book={{ ...book, author }} />
                ))}
            </div>
        </>
    );
}

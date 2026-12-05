import { Link } from '@inertiajs/react';

import { BookCover } from '@/components/book-cover';
import { Stars } from '@/components/rating';
import { routes } from '@/lib/routes';
import type { Book } from '@/types';

export function BookCard({ book }: { book: Book }) {
    return (
        <Link href={routes.books.show(book.id)} className="group flex flex-col gap-3">
            <BookCover book={book} className="transition-transform group-hover:-translate-y-1" />
            <div className="space-y-1">
                <p className="leading-snug font-medium group-hover:text-brand">{book.title}</p>
                <p className="text-sm text-muted-foreground">
                    {book.author?.name}
                    {book.published_year && <span> · {book.published_year}</span>}
                </p>
                {book.reviews_avg_rating != null && (
                    <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
                        <Stars rating={book.reviews_avg_rating} />
                        {book.reviews_count}
                    </p>
                )}
            </div>
        </Link>
    );
}

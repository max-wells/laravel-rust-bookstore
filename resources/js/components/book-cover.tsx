import { cn } from 'cn';

import type { Book } from '@/types';

/** Cloth-bound colors for books without a cover image. A book always gets the same one, picked from its id. */
const COVER_COLORS = [
    'bg-[oklch(0.42_0.09_25)]',
    'bg-[oklch(0.38_0.06_250)]',
    'bg-[oklch(0.45_0.07_160)]',
    'bg-[oklch(0.35_0.03_60)]',
    'bg-[oklch(0.55_0.11_70)]',
    'bg-[oklch(0.4_0.08_300)]',
] as const;

const FRAME = 'aspect-[2/3] overflow-hidden rounded-r-md rounded-l-sm shadow-md';

type Props = {
    book: Book;
    className?: string;
};

export function BookCover({ book, className }: Props) {
    if (book.cover_url) {
        return (
            <img
                src={book.cover_url}
                alt={`Cover of ${book.title}`}
                loading="lazy"
                className={cn(FRAME, 'w-full bg-muted object-cover', className)}
            />
        );
    }

    return (
        <div
            className={cn(
                FRAME,
                'relative flex flex-col justify-between p-4 text-white',
                COVER_COLORS[book.id % COVER_COLORS.length],
                className,
            )}
        >
            <span className="absolute inset-y-0 left-2 w-px bg-white/20" />
            <p className="line-clamp-4 font-serif text-xl leading-tight">{book.title}</p>
            {book.author && <p className="text-[0.65rem] tracking-widest uppercase opacity-80">{book.author.name}</p>}
        </div>
    );
}

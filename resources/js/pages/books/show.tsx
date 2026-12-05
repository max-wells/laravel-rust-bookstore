import { Form, Head, Link, router } from '@inertiajs/react';
import { Pencil, Trash2 } from 'lucide-react';

import { BookCover } from '@/components/book-cover';
import { InputError } from '@/components/input-error';
import { Stars, StarsInput } from '@/components/rating';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { formatDate } from '@/lib/format';
import { routes } from '@/lib/routes';
import type { Book, ReviewItem } from '@/types';

type Props = {
    book: Book;
    reviews: ReviewItem[];
    can_review: boolean;
    can_edit: boolean;
    can_delete: boolean;
};

export default function Show({ book, reviews, can_review, can_edit, can_delete }: Props) {
    return (
        <>
            <Head title={book.title} />

            <article className="grid gap-10 md:grid-cols-[240px_1fr]">
                <BookCover book={book} className="w-60" />

                <div className="space-y-5">
                    <div className="space-y-2">
                        <h1 className="font-serif text-5xl leading-tight tracking-tight">{book.title}</h1>
                        <p className="text-muted-foreground">
                            by{' '}
                            {book.author && (
                                <Link
                                    href={routes.authors.show(book.author.slug)}
                                    className="text-foreground underline underline-offset-4 hover:text-brand"
                                >
                                    {book.author.name}
                                </Link>
                            )}
                            {book.published_year && <span> · {book.published_year}</span>}
                        </p>
                    </div>

                    {book.reviews_avg_rating != null && (
                        <p className="flex items-center gap-2 text-sm text-muted-foreground">
                            <Stars rating={book.reviews_avg_rating} />
                            {book.reviews_avg_rating.toFixed(1)} from {book.reviews_count}{' '}
                            {book.reviews_count === 1 ? 'review' : 'reviews'}
                        </p>
                    )}

                    {book.summary && <p className="max-w-prose text-lg leading-relaxed">{book.summary}</p>}

                    {(can_edit || can_delete) && (
                        <div className="flex gap-2">
                            {can_edit && (
                                <Button asChild variant="outline">
                                    <Link href={routes.books.edit(book.id)}>
                                        <Pencil /> Edit book
                                    </Link>
                                </Button>
                            )}
                            {can_delete && <DeleteBook book={book} />}
                        </div>
                    )}
                </div>
            </article>

            <section className="mt-16 max-w-2xl space-y-8">
                <h2 className="font-serif text-3xl">Reviews</h2>

                {can_review && <ReviewForm bookId={book.id} />}

                {reviews.length === 0 ? (
                    <p className="text-muted-foreground">No review yet.</p>
                ) : (
                    <ul className="divide-y">
                        {reviews.map((review) => (
                            <li key={review.id} className="space-y-2 py-5">
                                <div className="flex items-center gap-3 text-sm">
                                    <Stars rating={review.rating} />
                                    <span className="font-medium">{review.reviewer}</span>
                                    <span className="text-muted-foreground">{formatDate(review.created_at)}</span>
                                    {review.can_delete && (
                                        <Form
                                            action={routes.reviews.destroy(review.id)}
                                            method="delete"
                                            options={{ preserveScroll: true }}
                                            className="ml-auto"
                                        >
                                            <Button
                                                type="submit"
                                                variant="ghost"
                                                size="icon-sm"
                                                aria-label="Delete review"
                                            >
                                                <Trash2 />
                                            </Button>
                                        </Form>
                                    )}
                                </div>
                                <p className="leading-relaxed">{review.body}</p>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </>
    );
}

function ReviewForm({ bookId }: { bookId: number }) {
    return (
        <Form
            action={routes.books.reviews(bookId)}
            method="post"
            options={{ preserveScroll: true }}
            resetOnSuccess
            className="space-y-4 rounded-lg border bg-card p-5"
        >
            {({ errors, processing }) => (
                <>
                    <div className="space-y-2">
                        <Label>Your rating</Label>
                        <StarsInput name="rating" />
                        <InputError message={errors.rating} />
                    </div>
                    <div className="space-y-2">
                        <Label htmlFor="body">Your review</Label>
                        <Textarea id="body" name="body" rows={4} placeholder="What stayed with you?" />
                        <InputError message={errors.body} />
                    </div>
                    <Button type="submit" disabled={processing}>
                        Publish review
                    </Button>
                </>
            )}
        </Form>
    );
}

function DeleteBook({ book }: { book: Book }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline">
                    <Trash2 /> Delete book
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete {book.title}?</AlertDialogTitle>
                    <AlertDialogDescription>Its reviews go with it. This cannot be undone.</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => router.delete(routes.books.destroy(book.id))}
                    >
                        Delete
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

import { Form, Head, Link } from '@inertiajs/react';

import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import { routes } from '@/lib/routes';
import type { Author, Book } from '@/types';

type Props = {
    book: Book | null;
    authors: Author[];
};

/** Create and edit share this page, as they share `BookForm` in Rust. */
export default function BookForm({ book, authors }: Props) {
    const title = book ? `Edit ${book.title}` : 'Add a book';

    return (
        <>
            <Head title={title} />

            <div className="mx-auto max-w-xl">
                <h1 className="mb-8 font-serif text-4xl tracking-tight">{title}</h1>

                <Form
                    action={book ? routes.books.update(book.id) : routes.books.store}
                    method={book ? 'put' : 'post'}
                    className="space-y-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="space-y-2">
                                <Label htmlFor="author_id">Author</Label>
                                <Select name="author_id" defaultValue={book ? String(book.author_id) : undefined}>
                                    <SelectTrigger id="author_id" className="w-full">
                                        <SelectValue placeholder="Choose an author" />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {authors.map((author) => (
                                            <SelectItem key={author.id} value={String(author.id)}>
                                                {author.name}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                <p className="text-sm text-muted-foreground">
                                    Not listed?{' '}
                                    <Link href={routes.authors.create} className="underline underline-offset-4">
                                        Add an author
                                    </Link>
                                </p>
                                <InputError message={errors.author_id} />
                            </div>

                            <div className="space-y-2">
                                <Label htmlFor="title">Title</Label>
                                <Input id="title" name="title" defaultValue={book?.title} />
                                <InputError message={errors.title} />
                            </div>

                            <div className="space-y-2">
                                <Label htmlFor="published_year">Published in</Label>
                                <Input
                                    id="published_year"
                                    name="published_year"
                                    type="number"
                                    inputMode="numeric"
                                    defaultValue={book?.published_year ?? ''}
                                    className="w-32"
                                />
                                <InputError message={errors.published_year} />
                            </div>

                            <div className="space-y-2">
                                <Label htmlFor="summary">Summary</Label>
                                <Textarea id="summary" name="summary" rows={5} defaultValue={book?.summary ?? ''} />
                                <InputError message={errors.summary} />
                            </div>

                            <div className="flex gap-3">
                                <Button type="submit" disabled={processing}>
                                    {book ? 'Save changes' : 'Add book'}
                                </Button>
                                <Button asChild variant="ghost">
                                    <Link href={book ? routes.books.show(book.id) : routes.home}>Cancel</Link>
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </>
    );
}

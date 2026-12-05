import { Form, Head, Link } from '@inertiajs/react';

import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { routes } from '@/lib/routes';
import type { Author } from '@/types';

type Props = {
    author: Author | null;
};

/** Create and edit share this page. In Rust they are two forms, `StoreAuthor` and `UpdateAuthor`. */
export default function AuthorForm({ author }: Props) {
    const title = author ? `Edit ${author.name}` : 'Add an author';

    return (
        <>
            <Head title={title} />

            <div className="mx-auto max-w-xl">
                <h1 className="mb-8 font-serif text-4xl tracking-tight">{title}</h1>

                <Form
                    action={author ? routes.authors.update(author.slug) : routes.authors.store}
                    method={author ? 'put' : 'post'}
                    className="space-y-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="space-y-2">
                                <Label htmlFor="name">Name</Label>
                                <Input id="name" name="name" defaultValue={author?.name} />
                                <InputError message={errors.name} />
                            </div>

                            <div className="space-y-2">
                                <Label htmlFor="bio">Bio</Label>
                                <Textarea id="bio" name="bio" rows={5} defaultValue={author?.bio ?? ''} />
                                <InputError message={errors.bio} />
                            </div>

                            <div className="flex gap-3">
                                <Button type="submit" disabled={processing}>
                                    {author ? 'Save changes' : 'Add author'}
                                </Button>
                                <Button asChild variant="ghost">
                                    <Link href={author ? routes.authors.show(author.slug) : routes.books.create}>
                                        Cancel
                                    </Link>
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </>
    );
}

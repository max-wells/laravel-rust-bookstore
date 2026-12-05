import { Form, Head } from '@inertiajs/react';

import { AuthCard } from '@/components/auth-card';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { routes } from '@/lib/routes';

/** Seeded by `database/seeders.rs`, all with the password `password`. */
const DEMO_ACCOUNTS = ['user', 'admin'].map((role) => `${role}@example.com`);

export default function Login() {
    return (
        <>
            <Head title="Log in" />

            <AuthCard title="Welcome back">
                <Form action={routes.login} method="post" resetOnError={['password']} className="space-y-5">
                    {({ errors, processing }) => (
                        <>
                            <div className="space-y-2">
                                <Label htmlFor="email">Email</Label>
                                <Input id="email" name="email" type="email" autoComplete="email" autoFocus />
                                <InputError message={errors.email} />
                            </div>
                            <div className="space-y-2">
                                <Label htmlFor="password">Password</Label>
                                <Input id="password" name="password" type="password" autoComplete="current-password" />
                                <InputError message={errors.password} />
                            </div>
                            <label className="flex items-center gap-2 text-sm">
                                <input type="checkbox" name="remember" className="size-4 accent-primary" />
                                Remember me
                            </label>
                            <Button type="submit" disabled={processing} className="w-full">
                                Log in
                            </Button>
                        </>
                    )}
                </Form>
            </AuthCard>

            <div className="mx-auto max-w-sm rounded-lg border border-dashed p-4 text-sm text-muted-foreground">
                <p className="mb-2 font-medium text-foreground">Demo accounts</p>
                <ul className="space-y-1 font-mono text-xs">
                    {DEMO_ACCOUNTS.map((email) => (
                        <li key={email}>{email}</li>
                    ))}
                </ul>
                <p className="mt-2">
                    Password: <code className="font-mono text-xs">password</code>
                </p>
            </div>
        </>
    );
}

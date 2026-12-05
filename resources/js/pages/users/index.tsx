import { Head, router, usePage } from '@inertiajs/react';

import { Pagination } from '@/components/pagination';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { formatDate } from '@/lib/format';
import { ROLE_LABELS } from '@/lib/roles';
import { routes } from '@/lib/routes';
import type { Paginator, Role, User } from '@/types';

type Props = {
    users: Paginator<User>;
    roles: Role[];
};

export default function Index({ users, roles }: Props) {
    const { auth } = usePage().props;

    const changeRole = (user: User, role: string) => {
        router.patch(routes.users.update(user.id), { role }, { preserveScroll: true });
    };

    return (
        <>
            <Head title="Users" />

            <div className="mb-8 flex items-end justify-between">
                <h1 className="font-serif text-5xl tracking-tight">Users</h1>
                <p className="text-sm text-muted-foreground">{users.total} accounts</p>
            </div>

            <div className="overflow-hidden rounded-lg border bg-card">
                <table className="w-full text-sm">
                    <thead className="border-b bg-muted/50 text-left text-muted-foreground">
                        <tr>
                            <th className="px-4 py-3 font-medium">Name</th>
                            <th className="px-4 py-3 font-medium">Email</th>
                            <th className="px-4 py-3 font-medium">Joined</th>
                            <th className="px-4 py-3 font-medium">Role</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y">
                        {users.data.map((user) => {
                            const isSelf = user.id === auth.user?.id;

                            return (
                                <tr key={user.id}>
                                    <td className="px-4 py-3 font-medium">
                                        {user.name}
                                        {isSelf && <span className="ml-2 text-xs text-muted-foreground">(you)</span>}
                                    </td>
                                    <td className="px-4 py-3 text-muted-foreground">{user.email}</td>
                                    <td className="px-4 py-3 text-muted-foreground">{formatDate(user.created_at)}</td>
                                    <td className="px-4 py-2">
                                        <Select
                                            value={user.role}
                                            disabled={isSelf}
                                            onValueChange={(role) => changeRole(user, role)}
                                        >
                                            <SelectTrigger size="sm" className="w-36" aria-label="Role">
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {roles.map((role) => (
                                                    <SelectItem key={role} value={role}>
                                                        {ROLE_LABELS[role]}
                                                    </SelectItem>
                                                ))}
                                            </SelectContent>
                                        </Select>
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>

            <div className="mt-8">
                <Pagination links={users.links} />
            </div>
        </>
    );
}

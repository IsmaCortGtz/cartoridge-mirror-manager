import { createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { PasswordConfirmModal } from '../../components/PasswordConfirmModal';
import { ApiError, apiRequest, type AuthUser } from '../../lib/api';

export const UsersPage: Component = () => {
    const [users, setUsers] = createSignal<AuthUser[]>([]);
    const [error, setError] = createSignal<string | null>(null);
    const [notice, setNotice] = createSignal<string | null>(null);

    const [username, setUsername] = createSignal('');
    const [displayName, setDisplayName] = createSignal('');
    const [role, setRole] = createSignal<'admin' | 'maintainer'>('maintainer');
    const [password, setPassword] = createSignal('');

    const [pendingAction, setPendingAction] = createSignal<(() => Promise<void>) | null>(null);

    const loadUsers = async () => {
        try {
            const res = await apiRequest<{ users: AuthUser[] }>('/api/admin/users');
            setUsers(res.users);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    onMount(() => {
        void loadUsers();
    });

    const runWithConfirm = async (action: () => Promise<void>) => {
        setError(null);
        setNotice(null);
        try {
            await action();
        } catch (err) {
            if (err instanceof ApiError && err.status === 423) {
                setPendingAction(() => action);
                return;
            }
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleCreate = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setNotice(null);
        try {
            await apiRequest('/api/admin/users', {
                method: 'POST',
                body: JSON.stringify({
                    username: username().trim().toLowerCase(),
                    display_name: displayName().trim(),
                    role: role(),
                    password: password(),
                }),
            });
            setUsername('');
            setDisplayName('');
            setPassword('');
            setNotice('User created. They must change their password and enroll 2FA on first sign in.');
            await loadUsers();
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleToggleActive = async (target: AuthUser) => {
        const endpoint = target.disabled_at ? 'enable' : 'disable';
        try {
            await apiRequest(`/api/admin/users/${target.id}/${endpoint}`, { method: 'POST' });
            await loadUsers();
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleResetTwoFactor = (userId: number) => {
        void runWithConfirm(async () => {
            await apiRequest(`/api/admin/users/${userId}/reset-two-factor`, { method: 'POST' });
            setNotice('2FA reset. The user will be prompted to enroll again on next sign in.');
            await loadUsers();
        });
    };

    const handleDelete = (userId: number) => {
        void runWithConfirm(async () => {
            await apiRequest(`/api/admin/users/${userId}`, { method: 'DELETE' });
            setNotice('User deleted.');
            await loadUsers();
        });
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-5xl flex-col gap-6">
                <div>
                    <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Users</h1>
                    <p class="text-sm text-slate-400">
                        Manage administrator and maintainer accounts using username-only authentication and mandatory
                        TOTP 2FA.
                    </p>
                </div>

                <Show when={error()}>
                    <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-3 text-sm text-rose-300">
                        {error()}
                    </p>
                </Show>
                <Show when={notice()}>
                    <p class="rounded-lg border border-teal-500/30 bg-teal-500/10 px-4 py-3 text-sm text-teal-300">
                        {notice()}
                    </p>
                </Show>

                <form
                    onSubmit={handleCreate}
                    class="grid gap-3 rounded-xl border border-slate-800 bg-slate-900/70 p-5 sm:grid-cols-2 lg:grid-cols-5"
                >
                    <input
                        type="text"
                        required
                        placeholder="Username"
                        value={username()}
                        onInput={(e) => setUsername(e.currentTarget.value)}
                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                    />
                    <input
                        type="text"
                        required
                        placeholder="Display name"
                        value={displayName()}
                        onInput={(e) => setDisplayName(e.currentTarget.value)}
                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                    />
                    <select
                        value={role()}
                        onChange={(e) => setRole(e.currentTarget.value as 'admin' | 'maintainer')}
                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100"
                    >
                        <option value="maintainer">Maintainer</option>
                        <option value="admin">Admin</option>
                    </select>
                    <input
                        type="password"
                        required
                        minLength={12}
                        placeholder="Initial password (12+ chars, Aa1!)"
                        value={password()}
                        onInput={(e) => setPassword(e.currentTarget.value)}
                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                    />
                    <button
                        type="submit"
                        class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-teal-400"
                    >
                        Create user
                    </button>
                </form>

                <section class="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/70">
                    <table class="w-full text-left text-sm">
                        <thead>
                            <tr class="border-b border-slate-800 text-xs uppercase text-slate-400">
                                <th class="px-4 py-3">User</th>
                                <th class="px-4 py-3">Role</th>
                                <th class="px-4 py-3">2FA</th>
                                <th class="px-4 py-3">Status</th>
                                <th class="px-4 py-3 text-right">Actions</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-800/70">
                            <For each={users()}>
                                {(target) => (
                                    <tr>
                                        <td class="px-4 py-3">
                                            <div class="font-medium text-slate-100">{target.display_name}</div>
                                            <div class="font-mono text-xs text-slate-400">@{target.username}</div>
                                        </td>
                                        <td class="px-4 py-3">
                                            <span class="rounded bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold uppercase text-amber-300">
                                                {target.role}
                                            </span>
                                        </td>
                                        <td class="px-4 py-3 text-xs">
                                            {target.has_two_factor ? (
                                                <span class="text-teal-300">Enrolled</span>
                                            ) : (
                                                <span class="text-amber-300">Pending</span>
                                            )}
                                        </td>
                                        <td class="px-4 py-3 text-xs">
                                            {target.disabled_at ? (
                                                <span class="text-rose-300">Disabled</span>
                                            ) : (
                                                <span class="text-emerald-300">Active</span>
                                            )}
                                        </td>
                                        <td class="px-4 py-3 text-right">
                                            <div class="inline-flex flex-wrap justify-end gap-1.5">
                                                <button
                                                    type="button"
                                                    onClick={() => void handleToggleActive(target)}
                                                    class="rounded border border-slate-700 px-2.5 py-1 text-xs text-slate-300 hover:bg-slate-800"
                                                >
                                                    {target.disabled_at ? 'Enable' : 'Disable'}
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => handleResetTwoFactor(target.id)}
                                                    class="rounded border border-amber-500/40 px-2.5 py-1 text-xs text-amber-300 hover:bg-amber-500/10"
                                                >
                                                    Reset 2FA
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => handleDelete(target.id)}
                                                    class="rounded border border-rose-500/40 px-2.5 py-1 text-xs text-rose-300 hover:bg-rose-500/10"
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                )}
                            </For>
                        </tbody>
                    </table>
                </section>
            </div>

            <PasswordConfirmModal
                open={pendingAction() !== null}
                onCancel={() => setPendingAction(null)}
                onConfirmed={() => {
                    const action = pendingAction();
                    setPendingAction(null);
                    if (action) void action();
                }}
            />
        </AdminLayout>
    );
};

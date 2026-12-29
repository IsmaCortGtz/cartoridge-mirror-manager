import { useNavigate } from '@solidjs/router';
import { createEffect, createMemo, createSignal, Show, type Component } from 'solid-js';
import { ApiError, apiRequest } from '../lib/api';
import { useAuth } from '../lib/auth';

export const ChangePasswordPage: Component = () => {
    const { user, loading, refresh, logout } = useAuth();
    const navigate = useNavigate();

    const [currentPassword, setCurrentPassword] = createSignal('');
    const [newPassword, setNewPassword] = createSignal('');
    const [confirmation, setConfirmation] = createSignal('');
    const [error, setError] = createSignal<string | null>(null);
    const [submitting, setSubmitting] = createSignal(false);

    createEffect(() => {
        if (loading()) return;
        const current = user();
        if (!current) {
            navigate('/login', { replace: true });
            return;
        }
        if (!current.must_change_password) {
            navigate(current.requires_two_factor_setup ? '/setup-2fa' : '/admin', { replace: true });
        }
    });

    const checks = createMemo(() => {
        const value = newPassword();
        return [
            { label: 'At least 12 characters', ok: value.length >= 12 },
            { label: 'One lowercase letter (a-z)', ok: /[a-z]/.test(value) },
            { label: 'One uppercase letter (A-Z)', ok: /[A-Z]/.test(value) },
            { label: 'One number (0-9)', ok: /[0-9]/.test(value) },
            { label: 'One special character (!@#$...)', ok: /[^A-Za-z0-9\s]/.test(value) },
            { label: 'Matches confirmation', ok: value.length > 0 && value === confirmation() },
        ];
    });

    const allValid = createMemo(() => checks().every((item) => item.ok) && currentPassword().length > 0);

    const handleSubmit = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            await apiRequest('/api/auth/password', {
                method: 'POST',
                body: JSON.stringify({
                    current_password: currentPassword(),
                    password: newPassword(),
                    password_confirmation: confirmation(),
                }),
            });
            const updated = await refresh();
            if (updated?.requires_two_factor_setup) {
                navigate('/setup-2fa', { replace: true });
            } else {
                navigate('/admin', { replace: true });
            }
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError('password'));
            } else {
                setError('Unable to update password.');
            }
        } finally {
            setSubmitting(false);
        }
    };

    const handleSignOut = async () => {
        await logout();
        navigate('/login', { replace: true });
    };

    return (
        <main class="mx-auto flex min-h-screen max-w-md flex-col justify-center px-6 py-12">
            <div class="rounded-2xl border border-slate-800 bg-slate-900/75 p-7 shadow-xl">
                <div class="mb-6 flex items-start justify-between gap-4">
                    <div class="flex flex-col gap-2">
                        <span class="inline-flex w-fit items-center gap-2 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 text-xs font-medium text-amber-300">
                            Password Update Required
                        </span>
                        <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Change password</h1>
                        <p class="text-sm text-slate-400">
                            Set a new strong password before continuing to 2FA setup or the admin console.
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={handleSignOut}
                        class="shrink-0 rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-300 hover:bg-slate-800"
                    >
                        Sign out
                    </button>
                </div>

                <form onSubmit={handleSubmit} class="flex flex-col gap-4">
                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>Current password</span>
                        <input
                            type="password"
                            required
                            autocomplete="current-password"
                            value={currentPassword()}
                            onInput={(e) => setCurrentPassword(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder="Enter current password"
                        />
                    </label>

                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>New password</span>
                        <input
                            type="password"
                            required
                            minLength={12}
                            autocomplete="new-password"
                            value={newPassword()}
                            onInput={(e) => setNewPassword(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder="12+ chars, Aa1!"
                        />
                    </label>

                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>Confirm new password</span>
                        <input
                            type="password"
                            required
                            minLength={12}
                            autocomplete="new-password"
                            value={confirmation()}
                            onInput={(e) => setConfirmation(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder="Re-enter new password"
                        />
                    </label>

                    <ul class="flex flex-col gap-1 rounded-xl border border-slate-800 bg-slate-950/70 p-3 text-xs">
                        {checks().map((check) => (
                            <li class={check.ok ? 'text-teal-300' : 'text-slate-400'}>
                                {check.ok ? '✓' : '○'} {check.label}
                            </li>
                        ))}
                    </ul>

                    <Show when={error()}>
                        <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-sm text-rose-300">
                            {error()}
                        </p>
                    </Show>

                    <button
                        type="submit"
                        disabled={submitting() || !allValid()}
                        class="rounded-lg bg-teal-500 px-4 py-2.5 text-sm font-semibold text-slate-950 transition hover:bg-teal-400 disabled:opacity-60"
                    >
                        {submitting() ? 'Updating...' : 'Update password & continue'}
                    </button>
                </form>
            </div>
        </main>
    );
};

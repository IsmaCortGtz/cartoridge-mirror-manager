import { A, useNavigate } from '@solidjs/router';
import { createEffect, createSignal, Show, type Component } from 'solid-js';
import { ApiError, apiRequest, type AuthUser } from '../lib/api';
import { useAuth } from '../lib/auth';

interface LoginResponse {
    two_factor: boolean;
    user?: AuthUser;
}

export const LoginPage: Component = () => {
    const { user, loading, setUser } = useAuth();
    const navigate = useNavigate();

    const [username, setUsername] = createSignal('');
    const [password, setPassword] = createSignal('');
    const [remember, setRemember] = createSignal(false);
    const [error, setError] = createSignal<string | null>(null);
    const [submitting, setSubmitting] = createSignal(false);

    createEffect(() => {
        if (loading()) return;
        const current = user();
        if (!current) return;
        if (current.must_change_password) {
            navigate('/change-password', { replace: true });
        } else if (current.requires_two_factor_setup) {
            navigate('/setup-2fa', { replace: true });
        } else {
            navigate('/admin', { replace: true });
        }
    });

    const handleSubmit = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            const res = await apiRequest<LoginResponse>('/api/auth/login', {
                method: 'POST',
                body: JSON.stringify({
                    username: username().trim(),
                    password: password(),
                    remember: remember(),
                }),
            });

            if (res.two_factor) {
                navigate('/two-factor-challenge', { replace: true });
                return;
            }

            if (res.user) {
                setUser(res.user);
                if (res.user.must_change_password) {
                    navigate('/change-password', { replace: true });
                } else if (res.user.requires_two_factor_setup) {
                    navigate('/setup-2fa', { replace: true });
                } else {
                    navigate('/admin', { replace: true });
                }
            }
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Unable to sign in. Please try again.');
            }
        } finally {
            setSubmitting(false);
        }
    };

    return (
        <main class="mx-auto flex min-h-screen max-w-md flex-col justify-center px-6 py-12">
            <div class="rounded-2xl border border-slate-800 bg-slate-900/75 p-7 shadow-xl">
                <div class="mb-6 flex flex-col gap-2">
                    <span class="inline-flex w-fit items-center gap-2 rounded-full border border-teal-500/30 bg-teal-500/10 px-2.5 py-0.5 text-xs font-medium text-teal-300">
                        Admin Console
                    </span>
                    <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Sign in</h1>
                    <p class="text-sm text-slate-400">
                        Use your username and password. Mandatory Google Authenticator 2FA is enforced on every account.
                    </p>
                </div>

                <form onSubmit={handleSubmit} class="flex flex-col gap-4">
                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>Username</span>
                        <input
                            type="text"
                            required
                            autocomplete="username"
                            value={username()}
                            onInput={(e) => setUsername(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder="admin"
                        />
                    </label>

                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>Password</span>
                        <input
                            type="password"
                            required
                            autocomplete="current-password"
                            value={password()}
                            onInput={(e) => setPassword(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder="Enter your password"
                        />
                    </label>

                    <label class="flex items-center gap-2 text-sm text-slate-400">
                        <input
                            type="checkbox"
                            checked={remember()}
                            onChange={(e) => setRemember(e.currentTarget.checked)}
                            class="h-4 w-4 rounded border-slate-700 bg-slate-950 text-teal-500"
                        />
                        <span>Keep me signed in on this device</span>
                    </label>

                    <Show when={error()}>
                        <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-sm text-rose-300">
                            {error()}
                        </p>
                    </Show>

                    <button
                        type="submit"
                        disabled={submitting()}
                        class="mt-1 rounded-lg bg-teal-500 px-4 py-2.5 text-sm font-semibold text-slate-950 transition hover:bg-teal-400 disabled:opacity-60"
                    >
                        {submitting() ? 'Signing in...' : 'Sign in'}
                    </button>
                </form>

                <div class="mt-6 flex items-center justify-between border-t border-slate-800 pt-4 text-xs text-slate-400">
                    <A href="/" class="hover:text-slate-200">
                        Back to home
                    </A>
                    <A href="/docs" class="hover:text-sky-300">
                        Documentation
                    </A>
                </div>
            </div>
        </main>
    );
};

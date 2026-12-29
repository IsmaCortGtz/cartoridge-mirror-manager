import { A, useNavigate } from '@solidjs/router';
import { createSignal, Show, type Component } from 'solid-js';
import { ApiError, apiRequest, type AuthUser } from '../lib/api';
import { useAuth } from '../lib/auth';

export const TwoFactorChallengePage: Component = () => {
    const { setUser } = useAuth();
    const navigate = useNavigate();

    const [code, setCode] = createSignal('');
    const [useRecovery, setUseRecovery] = createSignal(false);
    const [error, setError] = createSignal<string | null>(null);
    const [submitting, setSubmitting] = createSignal(false);

    const handleSubmit = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            const res = await apiRequest<{ user: AuthUser }>('/api/auth/two-factor-challenge', {
                method: 'POST',
                body: JSON.stringify({ code: code().trim() }),
            });
            setUser(res.user);
            navigate('/admin', { replace: true });
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError('code'));
            } else {
                setError('Verification failed. Please check your code.');
            }
        } finally {
            setSubmitting(false);
        }
    };

    return (
        <main class="mx-auto flex min-h-screen max-w-md flex-col justify-center px-6 py-12">
            <div class="rounded-2xl border border-slate-800 bg-slate-900/75 p-7 shadow-xl">
                <div class="mb-6 flex flex-col gap-2">
                    <span class="inline-flex w-fit items-center gap-2 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 text-xs font-medium text-amber-300">
                        2FA Verification
                    </span>
                    <h1 class="text-2xl font-semibold tracking-tight text-slate-50">
                        {useRecovery() ? 'Enter recovery code' : 'Authenticator code'}
                    </h1>
                    <p class="text-sm text-slate-400">
                        {useRecovery()
                            ? 'Enter one of your unused single-use recovery codes to complete sign in.'
                            : 'Open Google Authenticator and enter the 6-digit verification code for your account.'}
                    </p>
                </div>

                <form onSubmit={handleSubmit} class="flex flex-col gap-4">
                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                        <span>{useRecovery() ? 'Recovery code' : '6-digit TOTP code'}</span>
                        <input
                            type="text"
                            required
                            autofocus
                            autocomplete="one-time-code"
                            value={code()}
                            onInput={(e) => setCode(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-slate-100 outline-none transition focus:border-teal-400"
                            placeholder={useRecovery() ? 'abcd-efgh-ijkl' : '123456'}
                        />
                    </label>

                    <Show when={error()}>
                        <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-sm text-rose-300">
                            {error()}
                        </p>
                    </Show>

                    <button
                        type="submit"
                        disabled={submitting()}
                        class="rounded-lg bg-teal-500 px-4 py-2.5 text-sm font-semibold text-slate-950 transition hover:bg-teal-400 disabled:opacity-60"
                    >
                        {submitting() ? 'Verifying...' : 'Verify'}
                    </button>
                </form>

                <div class="mt-6 flex items-center justify-between border-t border-slate-800 pt-4 text-xs text-slate-400">
                    <button
                        type="button"
                        onClick={() => {
                            setUseRecovery((prev) => !prev);
                            setCode('');
                            setError(null);
                        }}
                        class="text-sky-300 hover:text-sky-200"
                    >
                        {useRecovery() ? 'Use authenticator app instead' : 'Use a recovery code'}
                    </button>
                    <A href="/login" class="hover:text-slate-200">
                        Back to sign in
                    </A>
                </div>
            </div>
        </main>
    );
};

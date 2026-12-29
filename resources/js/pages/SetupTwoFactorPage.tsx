import { useNavigate } from '@solidjs/router';
import { createEffect, createSignal, For, onMount, Show, type Component } from 'solid-js';
import { ApiError, apiRequest } from '../lib/api';
import { useAuth } from '../lib/auth';

interface SetupResponse {
    qrCode: string;
    key: string;
}

interface ConfirmResponse {
    enabled: boolean;
    recoveryCodes: string[];
}

export const SetupTwoFactorPage: Component = () => {
    const { user, loading, refresh, logout } = useAuth();
    const navigate = useNavigate();

    const [qrCode, setQrCode] = createSignal<string | null>(null);
    const [secretKey, setSecretKey] = createSignal<string | null>(null);
    const [code, setCode] = createSignal('');
    const [recoveryCodes, setRecoveryCodes] = createSignal<string[] | null>(null);
    const [copied, setCopied] = createSignal(false);
    const [error, setError] = createSignal<string | null>(null);
    const [setupLoading, setSetupLoading] = createSignal(true);
    const [submitting, setSubmitting] = createSignal(false);

    createEffect(() => {
        if (loading()) return;
        const current = user();
        if (!current) {
            navigate('/login', { replace: true });
            return;
        }
        if (current.must_change_password) {
            navigate('/change-password', { replace: true });
            return;
        }
        if (!current.requires_two_factor_setup && !recoveryCodes()) {
            navigate('/admin', { replace: true });
        }
    });

    onMount(async () => {
        try {
            const res = await apiRequest<SetupResponse>('/api/auth/two-factor/setup', { method: 'POST' });
            setQrCode(res.qrCode);
            setSecretKey(res.key);
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to initialize 2FA setup.');
            }
        } finally {
            setSetupLoading(false);
        }
    });

    const handleConfirm = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            const res = await apiRequest<ConfirmResponse>('/api/auth/two-factor/confirm', {
                method: 'POST',
                body: JSON.stringify({ code: code().trim() }),
            });
            setRecoveryCodes(res.recoveryCodes);
            await refresh();
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError('code'));
            } else {
                setError('Invalid verification code.');
            }
        } finally {
            setSubmitting(false);
        }
    };

    const handleCopyCodes = async () => {
        const codes = recoveryCodes();
        if (!codes) return;
        await navigator.clipboard.writeText(codes.join('\n'));
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    };

    const handleSignOut = async () => {
        await logout();
        navigate('/login', { replace: true });
    };

    return (
        <main class="mx-auto flex min-h-screen max-w-xl flex-col justify-center px-6 py-12">
            <div class="rounded-2xl border border-slate-800 bg-slate-900/75 p-7 shadow-xl">
                <div class="mb-6 flex items-start justify-between gap-4">
                    <div class="flex flex-col gap-2">
                        <span class="inline-flex w-fit items-center gap-2 rounded-full border border-teal-500/30 bg-teal-500/10 px-2.5 py-0.5 text-xs font-medium text-teal-300">
                            Mandatory 2FA Setup
                        </span>
                        <h1 class="text-2xl font-semibold tracking-tight text-slate-50">
                            {recoveryCodes() ? 'Save your recovery codes' : 'Set up Google Authenticator'}
                        </h1>
                        <p class="text-sm text-slate-400">
                            {recoveryCodes()
                                ? 'Store these one-time recovery codes in a safe place. They will not be shown again.'
                                : 'Scan the QR code below with Google Authenticator (or any TOTP app) and confirm with a 6-digit code.'}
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

                <Show
                    when={recoveryCodes()}
                    fallback={
                        <Show
                            when={!setupLoading()}
                            fallback={<p class="text-sm text-slate-400">Generating TOTP secret...</p>}
                        >
                            <div class="flex flex-col gap-5">
                                <Show when={qrCode()}>
                                    <div
                                        class="mx-auto flex items-center justify-center rounded-xl bg-white p-3"
                                        innerHTML={qrCode() ?? ''}
                                    />
                                </Show>

                                <Show when={secretKey()}>
                                    <div class="rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                                        <p class="text-xs font-medium uppercase tracking-wide text-slate-400">
                                            Manual setup key
                                        </p>
                                        <p class="mt-1 break-all font-mono text-sm text-amber-300">{secretKey()}</p>
                                    </div>
                                </Show>

                                <form onSubmit={handleConfirm} class="flex flex-col gap-4">
                                    <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                                        <span>6-digit verification code</span>
                                        <input
                                            type="text"
                                            required
                                            autocomplete="one-time-code"
                                            value={code()}
                                            onInput={(e) => setCode(e.currentTarget.value)}
                                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-slate-100 outline-none transition focus:border-teal-400"
                                            placeholder="123456"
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
                                        {submitting() ? 'Confirming...' : 'Enable 2FA & continue'}
                                    </button>
                                </form>
                            </div>
                        </Show>
                    }
                >
                    <div class="flex flex-col gap-5">
                        <div class="grid grid-cols-2 gap-2 rounded-xl border border-slate-800 bg-slate-950 p-4 font-mono text-sm text-teal-300">
                            <For each={recoveryCodes() ?? []}>{(item) => <div>{item}</div>}</For>
                        </div>

                        <div class="flex flex-wrap items-center justify-end gap-2">
                            <button
                                type="button"
                                onClick={handleCopyCodes}
                                class="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-800"
                            >
                                {copied() ? 'Copied!' : 'Copy all codes'}
                            </button>
                            <button
                                type="button"
                                onClick={() => navigate('/admin', { replace: true })}
                                class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-teal-400"
                            >
                                Go to Admin Console
                            </button>
                        </div>
                    </div>
                </Show>
            </div>
        </main>
    );
};

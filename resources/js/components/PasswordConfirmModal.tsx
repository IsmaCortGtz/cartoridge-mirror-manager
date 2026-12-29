import { createSignal, Show, type Component } from 'solid-js';
import { ApiError, apiRequest } from '../lib/api';

interface PasswordConfirmModalProps {
    open: boolean;
    title?: string;
    description?: string;
    onCancel: () => void;
    onConfirmed: () => void;
}

export const PasswordConfirmModal: Component<PasswordConfirmModalProps> = (props) => {
    const [password, setPassword] = createSignal('');
    const [error, setError] = createSignal<string | null>(null);
    const [submitting, setSubmitting] = createSignal(false);

    const handleSubmit = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            await apiRequest('/api/auth/confirm-password', {
                method: 'POST',
                body: JSON.stringify({ password: password() }),
            });
            setPassword('');
            props.onConfirmed();
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError('password'));
            } else {
                setError('Unable to confirm password.');
            }
        } finally {
            setSubmitting(false);
        }
    };

    const handleCancel = () => {
        setPassword('');
        setError(null);
        props.onCancel();
    };

    return (
        <Show when={props.open}>
            <div class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/75 p-4 backdrop-blur-sm">
                <div
                    role="dialog"
                    aria-modal="true"
                    class="w-full max-w-md rounded-2xl border border-slate-700/80 bg-slate-900 p-6 shadow-2xl"
                >
                    <h2 class="text-lg font-semibold text-slate-100">{props.title ?? 'Confirm your password'}</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        {props.description ?? 'This sensitive action requires re-entering your current password.'}
                    </p>

                    <form onSubmit={handleSubmit} class="mt-5 flex flex-col gap-4">
                        <label class="flex flex-col gap-1.5 text-sm text-slate-300">
                            <span>Password</span>
                            <input
                                type="password"
                                required
                                autofocus
                                value={password()}
                                onInput={(e) => setPassword(e.currentTarget.value)}
                                class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none transition focus:border-teal-400"
                                placeholder="Enter your password"
                            />
                        </label>

                        <Show when={error()}>
                            <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-sm text-rose-300">
                                {error()}
                            </p>
                        </Show>

                        <div class="flex items-center justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={handleCancel}
                                class="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-300 transition hover:bg-slate-800"
                            >
                                Cancel
                            </button>
                            <button
                                type="submit"
                                disabled={submitting()}
                                class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-teal-400 disabled:opacity-60"
                            >
                                {submitting() ? 'Confirming...' : 'Confirm'}
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    );
};

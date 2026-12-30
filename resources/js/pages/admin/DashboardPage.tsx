import { A } from '@solidjs/router';
import { createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { ApiError, apiRequest, type DashboardData, type Mirror } from '../../lib/api';
import { useAuth } from '../../lib/auth';
import { copyToClipboard } from '../../lib/clipboard';

export const DashboardPage: Component = () => {
    const { user } = useAuth();
    const [data, setData] = createSignal<DashboardData | null>(null);
    const [error, setError] = createSignal<string | null>(null);
    const [copiedSlug, setCopiedSlug] = createSignal<string | null>(null);

    onMount(async () => {
        try {
            const res = await apiRequest<DashboardData>('/api/admin/dashboard');
            setData(res);
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to load dashboard summary.');
            }
        }
    });

    const mirrorUrl = (mirror: Mirror) => {
        const origin = mirror.public_url?.replace(/\/+$/, '') || window.location.origin;
        return `${origin}/mirror/${mirror.slug}/repository.json`;
    };

    const copyUrl = async (mirror: Mirror) => {
        const ok = await copyToClipboard(mirrorUrl(mirror));
        if (ok) {
            setCopiedSlug(mirror.slug);
            setTimeout(() => setCopiedSlug(null), 1800);
        }
    };

    const kpis = () => {
        const counts = data()?.counts;
        return [
            { label: 'Mirrors', value: counts?.mirrors ?? 0, accent: 'text-teal-300' },
            { label: 'Extensions', value: counts?.extensions ?? 0, accent: 'text-sky-300' },
            { label: 'Releases', value: counts?.releases ?? 0, accent: 'text-amber-300' },
            { label: 'Downloads', value: counts?.downloads ?? 0, accent: 'text-cyan-300' },
            { label: 'Signing Keys', value: counts?.signing_keys ?? 0, accent: 'text-emerald-300' },
            { label: 'Users', value: counts?.users ?? 0, accent: 'text-slate-100' },
        ];
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Dashboard</h1>
                        <p class="text-sm text-slate-400">
                            Overview of configured mirrors, extensions, signing keys, and recent activity.
                        </p>
                    </div>
                    <A
                        href="/admin/mirrors"
                        class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-teal-400"
                    >
                        Manage Mirrors
                    </A>
                </div>

                <Show when={error()}>
                    <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-3 text-sm text-rose-300">
                        {error()}
                    </p>
                </Show>

                <Show when={data()} fallback={<p class="text-sm text-slate-400">Loading metrics...</p>}>
                    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <For each={kpis()}>
                            {(kpi) => (
                                <div class="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
                                    <p class="text-xs font-medium uppercase tracking-wide text-slate-400">
                                        {kpi.label}
                                    </p>
                                    <p class={`mt-2 text-3xl font-semibold ${kpi.accent}`}>{kpi.value}</p>
                                </div>
                            )}
                        </For>
                    </div>

                    <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                        <h2 class="text-base font-semibold text-slate-100">Mirror Repository URLs</h2>
                        <p class="mt-1 text-xs text-slate-400">
                            Add any <code class="text-slate-200">repository.json</code> URL below to your{' '}
                            <a
                                href="https://github.com/IsmaCortGtz/react-native-extended"
                                target="_blank"
                                rel="noreferrer"
                                class="text-teal-300 underline"
                            >
                                react-native-extended
                            </a>{' '}
                            client to subscribe to its extensions.
                        </p>

                        <Show
                            when={(data()?.mirrors.length ?? 0) > 0}
                            fallback={
                                <p class="mt-4 text-sm text-slate-400">
                                    No mirrors configured yet.{' '}
                                    <A href="/admin/mirrors" class="text-teal-300 underline">
                                        Create your first mirror
                                    </A>
                                    .
                                </p>
                            }
                        >
                            <div class="mt-4 flex flex-col gap-2">
                                <For each={data()?.mirrors ?? []}>
                                    {(mirror) => (
                                        <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-slate-800 bg-slate-950/70 px-4 py-3">
                                            <div class="min-w-0">
                                                <div class="flex items-center gap-2">
                                                    <span class="font-medium text-slate-100">{mirror.name}</span>
                                                    <Show when={mirror.is_default}>
                                                        <span class="rounded bg-teal-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-teal-300">
                                                            Default
                                                        </span>
                                                    </Show>
                                                    <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-slate-300">
                                                        {mirror.access_mode}
                                                    </span>
                                                </div>
                                                <code class="mt-1 block truncate text-xs text-sky-300">
                                                    {mirrorUrl(mirror)}
                                                </code>
                                            </div>
                                            <button
                                                type="button"
                                                onClick={() => void copyUrl(mirror)}
                                                class={`rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
                                                    copiedSlug() === mirror.slug
                                                        ? 'border-teal-500/60 bg-teal-500/15 text-teal-300'
                                                        : 'border-slate-700 text-slate-200 hover:bg-slate-800'
                                                }`}
                                            >
                                                {copiedSlug() === mirror.slug ? 'Copied!' : 'Copy URL'}
                                            </button>
                                        </div>
                                    )}
                                </For>
                            </div>
                        </Show>
                    </section>

                    <Show when={user()?.role === 'admin'}>
                        <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                            <div class="flex items-center justify-between gap-4">
                                <h2 class="text-base font-semibold text-slate-100">Recent Audit Events</h2>
                                <A href="/admin/audit" class="text-xs font-medium text-sky-300 hover:text-sky-200">
                                    View all
                                </A>
                            </div>

                            <Show
                                when={(data()?.recent_audit_events.length ?? 0) > 0}
                                fallback={<p class="mt-3 text-sm text-slate-400">No audit events recorded yet.</p>}
                            >
                                <div class="mt-4 overflow-x-auto">
                                    <table class="w-full text-left text-sm">
                                        <thead>
                                            <tr class="border-b border-slate-800 text-xs uppercase text-slate-400">
                                                <th class="pb-2 pr-4">Action</th>
                                                <th class="pb-2 pr-4">Target</th>
                                                <th class="pb-2 pr-4">IP</th>
                                                <th class="pb-2">Time</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-slate-800/70">
                                            <For each={data()?.recent_audit_events ?? []}>
                                                {(event) => (
                                                    <tr>
                                                        <td class="py-2.5 pr-4 font-mono text-xs text-teal-300">
                                                            {event.action}
                                                        </td>
                                                        <td class="py-2.5 pr-4 text-xs text-slate-300">
                                                            {event.target_type ?? '-'}
                                                            {event.target_id ? ` #${event.target_id}` : ''}
                                                        </td>
                                                        <td class="py-2.5 pr-4 font-mono text-xs text-slate-400">
                                                            {event.ip_address ?? '-'}
                                                        </td>
                                                        <td class="py-2.5 text-xs text-slate-400">
                                                            {event.created_at}
                                                        </td>
                                                    </tr>
                                                )}
                                            </For>
                                        </tbody>
                                    </table>
                                </div>
                            </Show>
                        </section>
                    </Show>
                </Show>
            </div>
        </AdminLayout>
    );
};

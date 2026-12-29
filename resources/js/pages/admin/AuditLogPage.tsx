import { createMemo, createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { ApiError, apiRequest, type AuditEvent } from '../../lib/api';

export const AuditLogPage: Component = () => {
    const [events, setEvents] = createSignal<AuditEvent[]>([]);
    const [query, setQuery] = createSignal('');
    const [error, setError] = createSignal<string | null>(null);

    onMount(async () => {
        try {
            const res = await apiRequest<{ audit_events: AuditEvent[] }>('/api/admin/audit-events');
            setEvents(res.audit_events);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    });

    const filteredEvents = createMemo(() => {
        const q = query().trim().toLowerCase();
        if (!q) return events();
        return events().filter(
            (event) =>
                event.action.toLowerCase().includes(q) ||
                (event.target_type ?? '').toLowerCase().includes(q) ||
                (event.target_id ?? '').toLowerCase().includes(q) ||
                (event.ip_address ?? '').toLowerCase().includes(q),
        );
    });

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Audit Log</h1>
                        <p class="text-sm text-slate-400">Latest 100 security and administration events.</p>
                    </div>
                    <input
                        type="search"
                        placeholder="Filter by action, target, or IP..."
                        value={query()}
                        onInput={(e) => setQuery(e.currentTarget.value)}
                        class="w-full max-w-xs rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                    />
                </div>

                <Show when={error()}>
                    <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-3 text-sm text-rose-300">
                        {error()}
                    </p>
                </Show>

                <section class="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/70">
                    <table class="w-full text-left text-sm">
                        <thead>
                            <tr class="border-b border-slate-800 text-xs uppercase text-slate-400">
                                <th class="px-4 py-3">Action</th>
                                <th class="px-4 py-3">Target</th>
                                <th class="px-4 py-3">IP Address</th>
                                <th class="px-4 py-3">Metadata</th>
                                <th class="px-4 py-3">Timestamp</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-800/70">
                            <For each={filteredEvents()}>
                                {(event) => (
                                    <tr>
                                        <td class="px-4 py-2.5 font-mono text-xs text-teal-300">{event.action}</td>
                                        <td class="px-4 py-2.5 text-xs text-slate-300">
                                            {event.target_type ?? '-'}
                                            {event.target_id ? ` #${event.target_id}` : ''}
                                        </td>
                                        <td class="px-4 py-2.5 font-mono text-xs text-slate-400">
                                            {event.ip_address ?? '-'}
                                        </td>
                                        <td class="px-4 py-2.5 font-mono text-[11px] text-slate-400">
                                            {JSON.stringify(event.metadata)}
                                        </td>
                                        <td class="px-4 py-2.5 text-xs text-slate-400">{event.created_at}</td>
                                    </tr>
                                )}
                            </For>
                        </tbody>
                    </table>
                    <Show when={filteredEvents().length === 0}>
                        <p class="p-6 text-center text-sm text-slate-400">No matching audit events.</p>
                    </Show>
                </section>
            </div>
        </AdminLayout>
    );
};

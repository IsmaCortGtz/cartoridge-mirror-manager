import { A, useNavigate, useSearchParams } from '@solidjs/router';
import { createMemo, createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { ApiError, apiRequest, apiUploadWithProgress, type Extension, type Mirror } from '../../lib/api';

export const PackagesPage: Component = () => {
    const navigate = useNavigate();
    const [searchParams, setSearchParams] = useSearchParams<{ mirror?: string }>();

    const [mirrors, setMirrors] = createSignal<Mirror[]>([]);
    const [extensions, setExtensions] = createSignal<Extension[]>([]);
    const [loading, setLoading] = createSignal(true);
    const [query, setQuery] = createSignal('');
    const [error, setError] = createSignal<string | null>(null);

    // Upload panel state
    const [showUpload, setShowUpload] = createSignal(false);
    const [uploadMirrorId, setUploadMirrorId] = createSignal<number | null>(null);
    const [uploadFile, setUploadFile] = createSignal<File | null>(null);
    const [uploadChangelog, setUploadChangelog] = createSignal('');
    const [uploadSignIfUnsigned, setUploadSignIfUnsigned] = createSignal(true);
    const [uploading, setUploading] = createSignal(false);
    const [uploadProgress, setUploadProgress] = createSignal<number | null>(null);

    const selectedMirrorFilter = () => searchParams.mirror ?? '';

    const mirrorById = createMemo(() => {
        const map = new Map<number, Mirror>();
        for (const mirror of mirrors()) {
            map.set(mirror.id, mirror);
        }
        return map;
    });

    const loadData = async () => {
        setLoading(true);
        setError(null);
        try {
            const mirrorRes = await apiRequest<{ mirrors: Mirror[] }>('/api/admin/mirrors');
            setMirrors(mirrorRes.mirrors);

            if (mirrorRes.mirrors.length > 0 && !uploadMirrorId()) {
                const defaultMirror = mirrorRes.mirrors.find((m) => m.is_default) ?? mirrorRes.mirrors[0];
                const paramId = Number(searchParams.mirror);
                if (Number.isFinite(paramId) && mirrorRes.mirrors.some((m) => m.id === paramId)) {
                    setUploadMirrorId(paramId);
                } else {
                    setUploadMirrorId(defaultMirror.id);
                }
            }

            const filterId = selectedMirrorFilter() ? Number(selectedMirrorFilter()) : null;
            const targetMirrors =
                filterId && Number.isFinite(filterId)
                    ? mirrorRes.mirrors.filter((m) => m.id === filterId)
                    : mirrorRes.mirrors;

            const lists = await Promise.all(
                targetMirrors.map(async (mirror) => {
                    const extRes = await apiRequest<{ extensions: Extension[] }>(
                        `/api/admin/mirrors/${mirror.id}/extensions`,
                    );
                    return extRes.extensions;
                }),
            );

            setExtensions(lists.flat());
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to load packages.');
            }
        } finally {
            setLoading(false);
        }
    };

    onMount(() => {
        void loadData();
    });

    const handleMirrorFilterChange = (value: string) => {
        setSearchParams({ mirror: value || undefined });
        if (value) {
            const num = Number(value);
            if (Number.isFinite(num)) setUploadMirrorId(num);
        }
        void loadData();
    };

    const filteredExtensions = createMemo(() => {
        const q = query().trim().toLowerCase();
        if (!q) return extensions();
        return extensions().filter(
            (ext) =>
                ext.name.toLowerCase().includes(q) ||
                ext.extension_id.toLowerCase().includes(q) ||
                (ext.author ?? '').toLowerCase().includes(q),
        );
    });

    const handleUploadRelease = async (event: Event) => {
        event.preventDefault();
        const mirrorId = uploadMirrorId();
        const file = uploadFile();
        if (!mirrorId || !file) return;

        setError(null);
        setUploading(true);
        setUploadProgress(0);
        try {
            const form = new FormData();
            form.append('archive', file);
            if (uploadChangelog().trim()) {
                form.append('changelog', uploadChangelog().trim());
            }
            form.append('sign_if_unsigned', uploadSignIfUnsigned() ? 'true' : 'false');

            const res = await apiUploadWithProgress<{ extension: Extension }>(
                `/api/admin/mirrors/${mirrorId}/releases`,
                form,
                (percent) => setUploadProgress(percent),
            );
            setUploadFile(null);
            setUploadChangelog('');
            setShowUpload(false);
            navigate(`/admin/packages/${res.extension.id}`);
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to upload package.');
            }
        } finally {
            setUploading(false);
            setUploadProgress(null);
        }
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Packages</h1>
                        <p class="text-sm text-slate-400">
                            Browse extension packages across your mirrors and click any package to manage its versions.
                        </p>
                    </div>
                    <button
                        type="button"
                        disabled={mirrors().length === 0}
                        onClick={() => setShowUpload((prev) => !prev)}
                        class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-teal-400 disabled:opacity-50"
                    >
                        {showUpload() ? 'Close upload' : 'Upload .zip'}
                    </button>
                </div>

                <Show when={error()}>
                    <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-3 text-sm text-rose-300">
                        {error()}
                    </p>
                </Show>

                <Show when={showUpload()}>
                    <form
                        onSubmit={handleUploadRelease}
                        class="flex flex-col gap-3 rounded-xl border border-teal-500/30 bg-slate-900/80 p-5"
                    >
                        <h2 class="text-sm font-semibold text-slate-100">Upload Extension Archive (.zip)</h2>
                        <div class="grid gap-3 sm:grid-cols-2">
                            <label class="flex flex-col gap-1 text-xs text-slate-400">
                                <span>Target mirror</span>
                                <select
                                    value={uploadMirrorId() ?? ''}
                                    onChange={(e) => setUploadMirrorId(Number(e.currentTarget.value))}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100"
                                >
                                    <For each={mirrors()}>
                                        {(mirror) => (
                                            <option value={mirror.id}>
                                                {mirror.name} (/{mirror.slug})
                                            </option>
                                        )}
                                    </For>
                                </select>
                            </label>
                            <label class="flex flex-col gap-1 text-xs text-slate-400">
                                <span>Package archive</span>
                                <input
                                    type="file"
                                    accept=".zip,application/zip"
                                    required
                                    onChange={(e) => setUploadFile(e.currentTarget.files?.[0] ?? null)}
                                    class="text-sm text-slate-300 file:mr-3 file:rounded-lg file:border-0 file:bg-slate-800 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-slate-100 hover:file:bg-slate-700"
                                />
                            </label>
                        </div>
                        <textarea
                            rows={2}
                            placeholder="Optional changelog"
                            value={uploadChangelog()}
                            onInput={(e) => setUploadChangelog(e.currentTarget.value)}
                            class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                        />
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <label class="flex items-center gap-2 text-xs text-slate-300">
                                <input
                                    type="checkbox"
                                    checked={uploadSignIfUnsigned()}
                                    onChange={(e) => setUploadSignIfUnsigned(e.currentTarget.checked)}
                                />
                                <span>Sign server-side if archive is unsigned</span>
                            </label>
                            <button
                                type="submit"
                                disabled={uploading() || !uploadFile() || !uploadMirrorId()}
                                class="rounded-lg bg-teal-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-teal-400 disabled:opacity-60"
                            >
                                {uploading() ? 'Uploading...' : 'Upload package'}
                            </button>
                        </div>
                        <Show when={uploading()}>
                            <div class="flex flex-col gap-1.5 pt-1">
                                <div class="flex items-center justify-between text-xs text-slate-300">
                                    <span>
                                        {(uploadProgress() ?? 0) >= 100
                                            ? 'Processing, validating & signing on server…'
                                            : `Uploading archive… ${uploadProgress() ?? 0}%`}
                                    </span>
                                    <span class="font-mono text-teal-300">{uploadProgress() ?? 0}%</span>
                                </div>
                                <div class="h-2 w-full overflow-hidden rounded-full bg-slate-800">
                                    <div
                                        class={`h-full rounded-full bg-teal-400 transition-all duration-150 ${
                                            (uploadProgress() ?? 0) >= 100 ? 'animate-pulse' : ''
                                        }`}
                                        style={{ width: `${Math.max(4, uploadProgress() ?? 0)}%` }}
                                    />
                                </div>
                            </div>
                        </Show>
                    </form>
                </Show>

                <div class="flex flex-wrap items-center gap-3">
                    <select
                        value={selectedMirrorFilter()}
                        onChange={(e) => handleMirrorFilterChange(e.currentTarget.value)}
                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100"
                    >
                        <option value="">All mirrors</option>
                        <For each={mirrors()}>
                            {(mirror) => (
                                <option value={String(mirror.id)}>
                                    {mirror.name} (/{mirror.slug})
                                </option>
                            )}
                        </For>
                    </select>
                    <input
                        type="search"
                        placeholder="Search by name, extension ID, or author..."
                        value={query()}
                        onInput={(e) => setQuery(e.currentTarget.value)}
                        class="min-w-[240px] flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 outline-none focus:border-teal-400"
                    />
                </div>

                <section class="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/70">
                    <Show
                        when={!loading()}
                        fallback={<p class="p-6 text-center text-sm text-slate-400">Loading packages...</p>}
                    >
                        <Show
                            when={mirrors().length > 0}
                            fallback={
                                <p class="p-6 text-center text-sm text-slate-400">
                                    No mirrors configured yet.{' '}
                                    <A href="/admin/mirrors" class="text-teal-300 underline">
                                        Create your first mirror
                                    </A>
                                    .
                                </p>
                            }
                        >
                            <Show
                                when={filteredExtensions().length > 0}
                                fallback={
                                    <p class="p-6 text-center text-sm text-slate-400">
                                        No packages found. Upload a <code class="text-slate-200">.zip</code> release to
                                        get started.
                                    </p>
                                }
                            >
                                <table class="w-full text-left text-sm">
                                    <thead>
                                        <tr class="border-b border-slate-800 text-xs uppercase text-slate-400">
                                            <th class="px-4 py-3">Package</th>
                                            <th class="px-4 py-3">Mirror</th>
                                            <th class="px-4 py-3">Author / License</th>
                                            <th class="px-4 py-3">Status</th>
                                            <th class="px-4 py-3 text-right">Action</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-800/70">
                                        <For each={filteredExtensions()}>
                                            {(ext) => {
                                                const mirror = () => mirrorById().get(ext.mirror_id);
                                                return (
                                                    <tr class="transition hover:bg-slate-800/40">
                                                        <td class="px-4 py-3">
                                                            <div class="flex items-center gap-3">
                                                                <Show
                                                                    when={ext.icon_path}
                                                                    fallback={
                                                                        <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-slate-700 bg-slate-800 text-xs font-semibold uppercase text-teal-300">
                                                                            {ext.name.slice(0, 2)}
                                                                        </div>
                                                                    }
                                                                >
                                                                    <img
                                                                        src={`/api/admin/extensions/${ext.id}/icon`}
                                                                        alt={ext.name}
                                                                        class="h-9 w-9 shrink-0 rounded-lg border border-slate-800 bg-slate-950 object-cover"
                                                                    />
                                                                </Show>
                                                                <div class="min-w-0">
                                                                    <A
                                                                        href={`/admin/packages/${ext.id}`}
                                                                        class="font-medium text-slate-100 hover:text-teal-300"
                                                                    >
                                                                        {ext.name}
                                                                    </A>
                                                                    <div class="truncate font-mono text-xs text-sky-300">
                                                                        {ext.extension_id}
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        </td>
                                                        <td class="px-4 py-3">
                                                            <span class="rounded bg-slate-800 px-2 py-0.5 text-xs text-slate-200">
                                                                {mirror()?.name ?? `Mirror #${ext.mirror_id}`}
                                                            </span>
                                                        </td>
                                                        <td class="px-4 py-3 text-xs text-slate-300">
                                                            <div>{ext.author ?? '-'}</div>
                                                            <div class="text-slate-500">{ext.license ?? '-'}</div>
                                                        </td>
                                                        <td class="px-4 py-3">
                                                            <span
                                                                class={`rounded px-2 py-0.5 text-[10px] font-semibold uppercase ${
                                                                    ext.published
                                                                        ? 'bg-emerald-500/15 text-emerald-300'
                                                                        : 'bg-slate-800 text-slate-400'
                                                                }`}
                                                            >
                                                                {ext.published ? 'Published' : 'Hidden'}
                                                            </span>
                                                        </td>
                                                        <td class="px-4 py-3 text-right">
                                                            <A
                                                                href={`/admin/packages/${ext.id}`}
                                                                class="inline-flex items-center rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-teal-500/50 hover:text-teal-200"
                                                            >
                                                                View versions →
                                                            </A>
                                                        </td>
                                                    </tr>
                                                );
                                            }}
                                        </For>
                                    </tbody>
                                </table>
                            </Show>
                        </Show>
                    </Show>
                </section>
            </div>
        </AdminLayout>
    );
};

import { A, useNavigate, useParams } from '@solidjs/router';
import { createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { PasswordConfirmModal } from '../../components/PasswordConfirmModal';
import {
    ApiError,
    apiRequest,
    apiUploadWithProgress,
    type Extension,
    type ExtensionRelease,
    type Mirror,
} from '../../lib/api';
import { useAuth } from '../../lib/auth';
import { copyToClipboard } from '../../lib/clipboard';

export const PackageDetailPage: Component = () => {
    const { user } = useAuth();
    const isAdmin = () => user()?.role === 'admin';
    const params = useParams<{ id: string }>();
    const navigate = useNavigate();

    const [extension, setExtension] = createSignal<Extension | null>(null);
    const [releases, setReleases] = createSignal<ExtensionRelease[]>([]);
    const [mirror, setMirror] = createSignal<Mirror | null>(null);
    const [loading, setLoading] = createSignal(true);
    const [error, setError] = createSignal<string | null>(null);
    const [notice, setNotice] = createSignal<string | null>(null);
    const [copiedSha, setCopiedSha] = createSignal<number | null>(null);

    // Upload new version form
    const [showUpload, setShowUpload] = createSignal(false);
    const [uploadFile, setUploadFile] = createSignal<File | null>(null);
    const [uploadChangelog, setUploadChangelog] = createSignal('');
    const [uploadSignIfUnsigned, setUploadSignIfUnsigned] = createSignal(true);
    const [uploading, setUploading] = createSignal(false);
    const [uploadProgress, setUploadProgress] = createSignal<number | null>(null);

    // Password confirmation modal
    const [pendingAction, setPendingAction] = createSignal<(() => Promise<void>) | null>(null);

    const loadDetail = async () => {
        setLoading(true);
        setError(null);
        try {
            const [detailRes, mirrorsRes] = await Promise.all([
                apiRequest<{ extension: Extension; releases: ExtensionRelease[] }>(
                    `/api/admin/extensions/${params.id}`,
                ),
                apiRequest<{ mirrors: Mirror[] }>('/api/admin/mirrors'),
            ]);
            setExtension(detailRes.extension);
            setReleases(detailRes.releases);
            setMirror(mirrorsRes.mirrors.find((m) => m.id === detailRes.extension.mirror_id) ?? null);
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to load package details.');
            }
        } finally {
            setLoading(false);
        }
    };

    onMount(() => {
        void loadDetail();
    });

    const runWithPasswordConfirm = async (action: () => Promise<void>) => {
        setError(null);
        setNotice(null);
        try {
            await action();
        } catch (err) {
            if (err instanceof ApiError && err.status === 423) {
                setPendingAction(() => action);
                return;
            }
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Operation failed.');
            }
        }
    };

    const handleTogglePublished = async () => {
        const ext = extension();
        if (!ext) return;
        setError(null);
        setNotice(null);
        try {
            const res = await apiRequest<{ extension: Extension }>(`/api/admin/extensions/${ext.id}`, {
                method: 'PATCH',
                body: JSON.stringify({ published: !ext.published }),
            });
            setExtension(res.extension);
            setNotice(res.extension.published ? 'Package is now published.' : 'Package is now hidden.');
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleDeletePackage = () => {
        const ext = extension();
        if (!ext) return;
        void runWithPasswordConfirm(async () => {
            await apiRequest(`/api/admin/extensions/${ext.id}`, { method: 'DELETE' });
            navigate('/admin/packages', { replace: true });
        });
    };

    const handleUploadVersion = async (event: Event) => {
        event.preventDefault();
        const ext = extension();
        const file = uploadFile();
        if (!ext || !file) return;

        setError(null);
        setNotice(null);
        setUploading(true);
        setUploadProgress(0);
        try {
            const form = new FormData();
            form.append('archive', file);
            if (uploadChangelog().trim()) {
                form.append('changelog', uploadChangelog().trim());
            }
            form.append('sign_if_unsigned', uploadSignIfUnsigned() ? 'true' : 'false');

            const res = await apiUploadWithProgress<{
                extension: Extension;
                release: ExtensionRelease;
                generated_key_id: number | null;
            }>(`/api/admin/mirrors/${ext.mirror_id}/releases`, form, (percent) => setUploadProgress(percent));
            setUploadFile(null);
            setUploadChangelog('');
            setShowUpload(false);
            setNotice(
                `Uploaded ${res.extension.name} v${res.release.version}` +
                    (res.generated_key_id ? ` (generated signing key #${res.generated_key_id})` : ''),
            );
            await loadDetail();
        } catch (err) {
            if (err instanceof ApiError) {
                setError(err.firstError());
            } else {
                setError('Failed to upload version.');
            }
        } finally {
            setUploading(false);
            setUploadProgress(null);
        }
    };

    const handleToggleDeprecation = async (release: ExtensionRelease) => {
        setError(null);
        setNotice(null);
        const endpoint = release.deprecated ? 'undeprecate' : 'deprecate';
        try {
            await apiRequest(`/api/admin/releases/${release.id}/${endpoint}`, { method: 'POST' });
            setNotice(
                release.deprecated
                    ? `Restored version v${release.version}.`
                    : `Deprecated version v${release.version}.`,
            );
            await loadDetail();
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleDeleteRelease = (release: ExtensionRelease) => {
        void runWithPasswordConfirm(async () => {
            await apiRequest(`/api/admin/releases/${release.id}`, { method: 'DELETE' });
            setNotice(`Deleted version v${release.version}.`);
            await loadDetail();
        });
    };

    const copySha = async (release: ExtensionRelease) => {
        const ok = await copyToClipboard(release.sha256);
        if (ok) {
            setCopiedSha(release.id);
            setTimeout(() => setCopiedSha(null), 1600);
        }
    };

    const formatBytes = (bytes: number) => {
        if (!Number.isFinite(bytes) || bytes < 0) return '-';
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div class="flex items-center gap-3 text-sm">
                    <A href="/admin/packages" class="text-slate-400 transition hover:text-teal-300">
                        ← Back to Packages
                    </A>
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

                <Show
                    when={!loading() && extension()}
                    fallback={
                        <Show when={loading()}>
                            <p class="text-sm text-slate-400">Loading package...</p>
                        </Show>
                    }
                >
                    {(ext) => (
                        <>
                            <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-6">
                                <div class="flex flex-wrap items-start justify-between gap-4">
                                    <div class="flex min-w-0 items-start gap-4">
                                        <Show
                                            when={ext().icon_path}
                                            fallback={
                                                <div class="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl border border-slate-700 bg-slate-800 text-lg font-semibold uppercase text-teal-300">
                                                    {ext().name.slice(0, 2)}
                                                </div>
                                            }
                                        >
                                            <img
                                                src={`/api/admin/extensions/${ext().id}/icon`}
                                                alt={ext().name}
                                                class="h-14 w-14 shrink-0 rounded-xl border border-slate-800 bg-slate-950 object-cover"
                                            />
                                        </Show>
                                        <div class="min-w-0">
                                            <div class="flex flex-wrap items-center gap-2.5">
                                                <h1 class="text-2xl font-semibold tracking-tight text-slate-50">
                                                    {ext().name}
                                                </h1>
                                                <span
                                                    class={`rounded px-2 py-0.5 text-[10px] font-semibold uppercase ${
                                                        ext().published
                                                            ? 'bg-emerald-500/15 text-emerald-300'
                                                            : 'bg-slate-800 text-slate-400'
                                                    }`}
                                                >
                                                    {ext().published ? 'Published' : 'Hidden'}
                                                </span>
                                                <Show when={mirror()}>
                                                    {(m) => (
                                                        <span class="rounded bg-slate-800 px-2 py-0.5 text-[11px] text-slate-200">
                                                            {m().name} (/{m().slug})
                                                        </span>
                                                    )}
                                                </Show>
                                            </div>
                                            <p class="mt-1 font-mono text-xs text-sky-300">{ext().extension_id}</p>
                                            <Show when={ext().description}>
                                                <p class="mt-3 max-w-2xl text-sm text-slate-300">{ext().description}</p>
                                            </Show>
                                            <div class="mt-3 flex flex-wrap gap-4 text-xs text-slate-400">
                                                <span>Author: {ext().author ?? '-'}</span>
                                                <span>License: {ext().license ?? '-'}</span>
                                                <span>
                                                    Total downloads:{' '}
                                                    <span class="font-semibold text-cyan-300">
                                                        {releases().reduce(
                                                            (sum, release) => sum + (release.downloads_count ?? 0),
                                                            0,
                                                        )}
                                                    </span>
                                                </span>
                                                <Show when={ext().homepage}>
                                                    <a
                                                        href={ext().homepage ?? '#'}
                                                        target="_blank"
                                                        rel="noreferrer"
                                                        class="text-teal-300 hover:underline"
                                                    >
                                                        Homepage ↗
                                                    </a>
                                                </Show>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="flex flex-wrap items-center gap-2">
                                        <button
                                            type="button"
                                            onClick={() => setShowUpload((prev) => !prev)}
                                            class="rounded-lg bg-teal-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 hover:bg-teal-400"
                                        >
                                            {showUpload() ? 'Close upload' : 'Upload new version'}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => void handleTogglePublished()}
                                            class="rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            {ext().published ? 'Hide package' : 'Publish package'}
                                        </button>
                                        <Show when={isAdmin()}>
                                            <button
                                                type="button"
                                                onClick={handleDeletePackage}
                                                class="rounded-lg border border-rose-500/40 px-3 py-1.5 text-xs font-medium text-rose-300 hover:bg-rose-500/10"
                                            >
                                                Delete package
                                            </button>
                                        </Show>
                                    </div>
                                </div>
                            </section>

                            <Show when={showUpload()}>
                                <form
                                    onSubmit={handleUploadVersion}
                                    class="flex flex-col gap-3 rounded-xl border border-teal-500/30 bg-slate-900/80 p-5"
                                >
                                    <h2 class="text-sm font-semibold text-slate-100">
                                        Upload New Version to {mirror()?.name ?? `Mirror #${ext().mirror_id}`}
                                    </h2>
                                    <input
                                        type="file"
                                        accept=".zip,application/zip"
                                        required
                                        onChange={(e) => setUploadFile(e.currentTarget.files?.[0] ?? null)}
                                        class="text-sm text-slate-300 file:mr-3 file:rounded-lg file:border-0 file:bg-slate-800 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-slate-100 hover:file:bg-slate-700"
                                    />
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
                                            disabled={uploading() || !uploadFile()}
                                            class="rounded-lg bg-teal-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-teal-400 disabled:opacity-60"
                                        >
                                            {uploading() ? 'Uploading...' : 'Upload .zip'}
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

                            <section class="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/70">
                                <div class="border-b border-slate-800 px-5 py-3.5">
                                    <h2 class="text-base font-semibold text-slate-100">
                                        Versions ({releases().length})
                                    </h2>
                                </div>

                                <Show
                                    when={releases().length > 0}
                                    fallback={
                                        <p class="p-6 text-center text-sm text-slate-400">
                                            No versions uploaded for this package yet.
                                        </p>
                                    }
                                >
                                    <table class="w-full text-left text-sm">
                                        <thead>
                                            <tr class="border-b border-slate-800 text-xs uppercase text-slate-400">
                                                <th class="px-4 py-3">Version</th>
                                                <th class="px-4 py-3">Size</th>
                                                <th class="px-4 py-3">Downloads</th>
                                                <th class="px-4 py-3">SHA-256</th>
                                                <th class="px-4 py-3">Status</th>
                                                <th class="px-4 py-3">Uploaded</th>
                                                <th class="px-4 py-3 text-right">Actions</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-slate-800/70">
                                            <For each={releases()}>
                                                {(release) => (
                                                    <tr>
                                                        <td class="px-4 py-3">
                                                            <div class="font-mono font-semibold text-slate-100">
                                                                v{release.version}
                                                            </div>
                                                            <Show when={release.changelog}>
                                                                <p class="mt-0.5 max-w-xs truncate text-xs text-slate-400">
                                                                    {release.changelog}
                                                                </p>
                                                            </Show>
                                                        </td>
                                                        <td class="px-4 py-3 text-xs text-slate-300">
                                                            {formatBytes(release.size)}
                                                        </td>
                                                        <td class="px-4 py-3 font-mono text-xs text-cyan-300">
                                                            {release.downloads_count ?? 0}
                                                        </td>
                                                        <td class="px-4 py-3">
                                                            <div class="flex items-center gap-2">
                                                                <code class="font-mono text-xs text-slate-400">
                                                                    {release.sha256.slice(0, 12)}…
                                                                </code>
                                                                <button
                                                                    type="button"
                                                                    onClick={() => void copySha(release)}
                                                                    class="rounded border border-slate-700 px-1.5 py-0.5 text-[10px] text-slate-300 hover:bg-slate-800"
                                                                >
                                                                    {copiedSha() === release.id ? 'Copied' : 'Copy'}
                                                                </button>
                                                            </div>
                                                        </td>
                                                        <td class="px-4 py-3">
                                                            <div class="flex flex-wrap gap-1.5">
                                                                <span
                                                                    class={`rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase ${
                                                                        release.signed
                                                                            ? 'bg-emerald-500/15 text-emerald-300'
                                                                            : 'bg-amber-500/15 text-amber-300'
                                                                    }`}
                                                                >
                                                                    {release.signed ? 'Signed' : 'Unsigned'}
                                                                </span>
                                                                <Show when={release.deprecated}>
                                                                    <span class="rounded bg-rose-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-rose-300">
                                                                        Deprecated
                                                                    </span>
                                                                </Show>
                                                            </div>
                                                        </td>
                                                        <td class="px-4 py-3 text-xs text-slate-400">
                                                            {release.created_at}
                                                        </td>
                                                        <td class="px-4 py-3 text-right">
                                                            <div class="inline-flex items-center gap-2">
                                                                <button
                                                                    type="button"
                                                                    onClick={() =>
                                                                        void handleToggleDeprecation(release)
                                                                    }
                                                                    class="rounded border border-slate-700 px-2.5 py-1 text-xs text-slate-300 hover:bg-slate-800"
                                                                >
                                                                    {release.deprecated ? 'Restore' : 'Deprecate'}
                                                                </button>
                                                                <Show when={isAdmin()}>
                                                                    <button
                                                                        type="button"
                                                                        onClick={() => handleDeleteRelease(release)}
                                                                        class="rounded border border-rose-500/40 px-2.5 py-1 text-xs text-rose-300 hover:bg-rose-500/10"
                                                                    >
                                                                        Delete
                                                                    </button>
                                                                </Show>
                                                            </div>
                                                        </td>
                                                    </tr>
                                                )}
                                            </For>
                                        </tbody>
                                    </table>
                                </Show>
                            </section>
                        </>
                    )}
                </Show>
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

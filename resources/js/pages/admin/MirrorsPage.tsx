import { createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { PasswordConfirmModal } from '../../components/PasswordConfirmModal';
import {
    ApiError,
    apiRequest,
    type Extension,
    type ExtensionRelease,
    type Mirror,
    type SigningKeySummary,
} from '../../lib/api';
import { useAuth } from '../../lib/auth';

export const MirrorsPage: Component = () => {
    const { user } = useAuth();
    const isAdmin = () => user()?.role === 'admin';

    const [mirrors, setMirrors] = createSignal<Mirror[]>([]);
    const [selectedMirrorId, setSelectedMirrorId] = createSignal<number | null>(null);
    const [extensions, setExtensions] = createSignal<Extension[]>([]);
    const [releasesByExt, setReleasesByExt] = createSignal<Record<number, ExtensionRelease[]>>({});
    const [signingKeys, setSigningKeys] = createSignal<SigningKeySummary[]>([]);
    const [error, setError] = createSignal<string | null>(null);
    const [notice, setNotice] = createSignal<string | null>(null);
    const [plainToken, setPlainToken] = createSignal<string | null>(null);

    // Create mirror form
    const [newSlug, setNewSlug] = createSignal('');
    const [newName, setNewName] = createSignal('');
    const [newAccessMode, setNewAccessMode] = createSignal<'public' | 'token'>('public');
    const [newIsDefault, setNewIsDefault] = createSignal(false);
    const [newAllowUnsigned, setNewAllowUnsigned] = createSignal(true);
    const [newDefaultSign, setNewDefaultSign] = createSignal(false);

    // Upload release form
    const [uploadFile, setUploadFile] = createSignal<File | null>(null);
    const [uploadChangelog, setUploadChangelog] = createSignal('');
    const [uploadSignIfUnsigned, setUploadSignIfUnsigned] = createSignal(true);
    const [uploading, setUploading] = createSignal(false);

    // Signing key form
    const [keyLabel, setKeyLabel] = createSignal('');
    const [keyGenerate, setKeyGenerate] = createSignal(true);
    const [keyPublicKey, setKeyPublicKey] = createSignal('');

    // Password confirmation modal
    const [pendingAction, setPendingAction] = createSignal<(() => Promise<void>) | null>(null);

    const runWithPasswordConfirm = async (action: () => Promise<void>) => {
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

    const loadMirrors = async () => {
        try {
            const res = await apiRequest<{ mirrors: Mirror[] }>('/api/admin/mirrors');
            setMirrors(res.mirrors);
            if (res.mirrors.length > 0 && !selectedMirrorId()) {
                await selectMirror(res.mirrors[0].id);
            } else if (selectedMirrorId()) {
                await selectMirror(selectedMirrorId()!);
            }
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const selectMirror = async (mirrorId: number) => {
        setSelectedMirrorId(mirrorId);
        setError(null);
        try {
            const [extRes, keyRes] = await Promise.all([
                apiRequest<{ extensions: Extension[] }>(`/api/admin/mirrors/${mirrorId}/extensions`),
                apiRequest<{ signing_keys: SigningKeySummary[] }>(`/api/admin/mirrors/${mirrorId}/signing-keys`),
            ]);
            setExtensions(extRes.extensions);
            setSigningKeys(keyRes.signing_keys);

            const map: Record<number, ExtensionRelease[]> = {};
            await Promise.all(
                extRes.extensions.map(async (ext) => {
                    const relRes = await apiRequest<{ releases: ExtensionRelease[] }>(
                        `/api/admin/extensions/${ext.id}/releases`,
                    );
                    map[ext.id] = relRes.releases;
                }),
            );
            setReleasesByExt(map);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    onMount(() => {
        void loadMirrors();
    });

    const selectedMirror = () => mirrors().find((m) => m.id === selectedMirrorId()) ?? null;

    const handleCreateMirror = async (event: Event) => {
        event.preventDefault();
        setError(null);
        setNotice(null);
        setPlainToken(null);
        try {
            const res = await apiRequest<{ mirror: Mirror; plain_read_token?: string }>('/api/admin/mirrors', {
                method: 'POST',
                body: JSON.stringify({
                    slug: newSlug().trim().toLowerCase(),
                    name: newName().trim(),
                    access_mode: newAccessMode(),
                    is_default: newIsDefault(),
                    allow_unsigned_uploads: newAllowUnsigned(),
                    default_sign_uploads: newDefaultSign(),
                }),
            });
            setNewSlug('');
            setNewName('');
            setNewIsDefault(false);
            if (res.plain_read_token) {
                setPlainToken(res.plain_read_token);
            }
            setNotice(`Created mirror "${res.mirror.slug}".`);
            await loadMirrors();
            await selectMirror(res.mirror.id);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleUploadRelease = async (event: Event) => {
        event.preventDefault();
        const mirrorId = selectedMirrorId();
        const file = uploadFile();
        if (!mirrorId || !file) return;

        setError(null);
        setNotice(null);
        setUploading(true);
        try {
            const form = new FormData();
            form.append('archive', file);
            if (uploadChangelog().trim()) {
                form.append('changelog', uploadChangelog().trim());
            }
            form.append('sign_if_unsigned', uploadSignIfUnsigned() ? 'true' : 'false');

            const res = await apiRequest<{
                extension: Extension;
                release: ExtensionRelease;
                generated_key_id: number | null;
            }>(`/api/admin/mirrors/${mirrorId}/releases`, {
                method: 'POST',
                body: form,
            });
            setUploadFile(null);
            setUploadChangelog('');
            setNotice(
                `Uploaded ${res.extension.name} v${res.release.version}` +
                    (res.generated_key_id ? ` (generated signing key #${res.generated_key_id})` : ''),
            );
            await selectMirror(mirrorId);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        } finally {
            setUploading(false);
        }
    };

    const handleToggleReleaseDeprecation = async (release: ExtensionRelease) => {
        setError(null);
        const endpoint = release.deprecated ? 'undeprecate' : 'deprecate';
        try {
            await apiRequest(`/api/admin/releases/${release.id}/${endpoint}`, { method: 'POST' });
            if (selectedMirrorId()) await selectMirror(selectedMirrorId()!);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleDeleteRelease = (releaseId: number) => {
        void runWithPasswordConfirm(async () => {
            await apiRequest(`/api/admin/releases/${releaseId}`, { method: 'DELETE' });
            setNotice('Release deleted.');
            if (selectedMirrorId()) await selectMirror(selectedMirrorId()!);
        });
    };

    const handleCreateKey = async (event: Event) => {
        event.preventDefault();
        const mirrorId = selectedMirrorId();
        if (!mirrorId) return;
        setError(null);
        try {
            await apiRequest(`/api/admin/mirrors/${mirrorId}/signing-keys`, {
                method: 'POST',
                body: JSON.stringify({
                    label: keyLabel().trim(),
                    generate: keyGenerate(),
                    public_key: keyGenerate() ? null : keyPublicKey().trim(),
                }),
            });
            setKeyLabel('');
            setKeyPublicKey('');
            setNotice(keyGenerate() ? 'Generated new Ed25519 signing key.' : 'Pinned public key.');
            await selectMirror(mirrorId);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleToggleKey = async (key: SigningKeySummary) => {
        setError(null);
        try {
            await apiRequest(`/api/admin/signing-keys/${key.id}`, {
                method: 'PATCH',
                body: JSON.stringify({ enabled: !key.enabled }),
            });
            if (selectedMirrorId()) await selectMirror(selectedMirrorId()!);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const handleDeleteKey = (keyId: number) => {
        void runWithPasswordConfirm(async () => {
            await apiRequest(`/api/admin/signing-keys/${keyId}`, { method: 'DELETE' });
            setNotice('Signing key deleted.');
            if (selectedMirrorId()) await selectMirror(selectedMirrorId()!);
        });
    };

    const formatBytes = (bytes: number) => {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div>
                    <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Mirrors &amp; Releases</h1>
                    <p class="text-sm text-slate-400">
                        Manage mirror channels, upload <code class="text-slate-200">.zip</code> extension releases, and
                        control Ed25519 signing keys.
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
                <Show when={plainToken()}>
                    <div class="rounded-xl border border-amber-500/40 bg-amber-500/10 p-4 text-sm text-amber-200">
                        <p class="font-semibold">One-time private mirror read token</p>
                        <p class="mt-1 text-xs text-amber-300/90">
                            Save this token now. It is hashed in SQLite and will never be shown again.
                        </p>
                        <code class="mt-2 block break-all rounded bg-slate-950 px-3 py-2 font-mono text-xs text-amber-300">
                            {plainToken()}
                        </code>
                    </div>
                </Show>

                <div class="grid gap-6 lg:grid-cols-[280px_1fr]">
                    <div class="flex flex-col gap-4">
                        <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
                            <h2 class="text-sm font-semibold text-slate-200">Mirrors</h2>
                            <div class="mt-3 flex flex-col gap-1.5">
                                <For each={mirrors()}>
                                    {(mirror) => (
                                        <button
                                            type="button"
                                            onClick={() => void selectMirror(mirror.id)}
                                            class={`flex flex-col rounded-lg border px-3 py-2 text-left text-sm transition ${
                                                selectedMirrorId() === mirror.id
                                                    ? 'border-teal-500/40 bg-teal-500/10 text-teal-200'
                                                    : 'border-slate-800 bg-slate-950/60 text-slate-300 hover:border-slate-700'
                                            }`}
                                        >
                                            <span class="font-medium">{mirror.name}</span>
                                            <span class="text-xs text-slate-400">
                                                /{mirror.slug} · {mirror.access_mode}
                                            </span>
                                        </button>
                                    )}
                                </For>
                                <Show when={mirrors().length === 0}>
                                    <p class="text-xs text-slate-500">No mirrors yet.</p>
                                </Show>
                            </div>
                        </section>

                        <Show when={isAdmin()}>
                            <form
                                onSubmit={handleCreateMirror}
                                class="flex flex-col gap-3 rounded-xl border border-slate-800 bg-slate-900/70 p-4"
                            >
                                <h2 class="text-sm font-semibold text-slate-200">Create Mirror</h2>
                                <input
                                    type="text"
                                    required
                                    placeholder="slug (e.g. stable)"
                                    value={newSlug()}
                                    onInput={(e) => setNewSlug(e.currentTarget.value)}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100 outline-none focus:border-teal-400"
                                />
                                <input
                                    type="text"
                                    required
                                    placeholder="Display name"
                                    value={newName()}
                                    onInput={(e) => setNewName(e.currentTarget.value)}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100 outline-none focus:border-teal-400"
                                />
                                <select
                                    value={newAccessMode()}
                                    onChange={(e) => setNewAccessMode(e.currentTarget.value as 'public' | 'token')}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100"
                                >
                                    <option value="public">Public (read-only)</option>
                                    <option value="token">Private (read token)</option>
                                </select>
                                <label class="flex items-center gap-2 text-xs text-slate-300">
                                    <input
                                        type="checkbox"
                                        checked={newIsDefault()}
                                        onChange={(e) => setNewIsDefault(e.currentTarget.checked)}
                                    />
                                    <span>Set as default mirror</span>
                                </label>
                                <label class="flex items-center gap-2 text-xs text-slate-300">
                                    <input
                                        type="checkbox"
                                        checked={newAllowUnsigned()}
                                        onChange={(e) => setNewAllowUnsigned(e.currentTarget.checked)}
                                    />
                                    <span>Allow unsigned uploads</span>
                                </label>
                                <label class="flex items-center gap-2 text-xs text-slate-300">
                                    <input
                                        type="checkbox"
                                        checked={newDefaultSign()}
                                        onChange={(e) => setNewDefaultSign(e.currentTarget.checked)}
                                    />
                                    <span>Default sign uploads</span>
                                </label>
                                <button
                                    type="submit"
                                    class="rounded-lg bg-teal-500 px-3 py-2 text-xs font-semibold text-slate-950 hover:bg-teal-400"
                                >
                                    Create mirror
                                </button>
                            </form>
                        </Show>
                    </div>

                    <Show
                        when={selectedMirror()}
                        fallback={
                            <div class="rounded-xl border border-slate-800 bg-slate-900/50 p-8 text-center text-sm text-slate-400">
                                Select or create a mirror to manage releases and signing keys.
                            </div>
                        }
                    >
                        {(mirror) => (
                            <div class="flex flex-col gap-6">
                                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                                    <h2 class="text-base font-semibold text-slate-100">
                                        Upload Extension Release to {mirror().name}
                                    </h2>
                                    <form onSubmit={handleUploadRelease} class="mt-4 flex flex-col gap-3">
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
                                    </form>
                                </section>

                                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                                    <h2 class="text-base font-semibold text-slate-100">Extensions &amp; Releases</h2>
                                    <Show
                                        when={extensions().length > 0}
                                        fallback={
                                            <p class="mt-3 text-sm text-slate-400">
                                                No extensions published in this mirror yet.
                                            </p>
                                        }
                                    >
                                        <div class="mt-4 flex flex-col gap-4">
                                            <For each={extensions()}>
                                                {(ext) => (
                                                    <div class="rounded-lg border border-slate-800 bg-slate-950/60 p-4">
                                                        <div class="flex items-start justify-between gap-3">
                                                            <div>
                                                                <h3 class="text-sm font-semibold text-slate-100">
                                                                    {ext.name}
                                                                </h3>
                                                                <p class="font-mono text-xs text-sky-300">
                                                                    {ext.extension_id}
                                                                </p>
                                                            </div>
                                                            <span class="rounded bg-slate-800 px-2 py-0.5 text-[10px] font-semibold uppercase text-slate-300">
                                                                {ext.published ? 'Published' : 'Hidden'}
                                                            </span>
                                                        </div>

                                                        <div class="mt-3 flex flex-col gap-2">
                                                            <For each={releasesByExt()[ext.id] ?? []}>
                                                                {(release) => (
                                                                    <div class="flex flex-wrap items-center justify-between gap-2 rounded border border-slate-800/80 bg-slate-900/60 px-3 py-2 text-xs">
                                                                        <div class="flex flex-wrap items-center gap-2">
                                                                            <span class="font-mono font-semibold text-slate-100">
                                                                                v{release.version}
                                                                            </span>
                                                                            <span class="text-slate-400">
                                                                                {formatBytes(
                                                                                    release.archive_size_bytes,
                                                                                )}
                                                                            </span>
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
                                                                        <div class="flex items-center gap-2">
                                                                            <button
                                                                                type="button"
                                                                                onClick={() =>
                                                                                    void handleToggleReleaseDeprecation(
                                                                                        release,
                                                                                    )
                                                                                }
                                                                                class="rounded border border-slate-700 px-2 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                                                                            >
                                                                                {release.deprecated
                                                                                    ? 'Restore'
                                                                                    : 'Deprecate'}
                                                                            </button>
                                                                            <Show when={isAdmin()}>
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() =>
                                                                                        handleDeleteRelease(release.id)
                                                                                    }
                                                                                    class="rounded border border-rose-500/40 px-2 py-1 text-[11px] text-rose-300 hover:bg-rose-500/10"
                                                                                >
                                                                                    Delete
                                                                                </button>
                                                                            </Show>
                                                                        </div>
                                                                    </div>
                                                                )}
                                                            </For>
                                                        </div>
                                                    </div>
                                                )}
                                            </For>
                                        </div>
                                    </Show>
                                </section>

                                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                                    <h2 class="text-base font-semibold text-slate-100">Ed25519 Signing Keys</h2>

                                    <div class="mt-3 flex flex-col gap-2">
                                        <For each={signingKeys()}>
                                            {(key) => (
                                                <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-slate-800 bg-slate-950/60 px-3 py-2.5 text-xs">
                                                    <div class="min-w-0">
                                                        <div class="flex items-center gap-2">
                                                            <span class="font-medium text-slate-100">{key.label}</span>
                                                            <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] uppercase text-slate-300">
                                                                {key.server_managed ? 'Server-managed' : 'Pinned'}
                                                            </span>
                                                            <span
                                                                class={`rounded px-1.5 py-0.5 text-[10px] uppercase ${
                                                                    key.enabled
                                                                        ? 'bg-teal-500/15 text-teal-300'
                                                                        : 'bg-slate-800 text-slate-400'
                                                                }`}
                                                            >
                                                                {key.enabled ? 'Enabled' : 'Disabled'}
                                                            </span>
                                                        </div>
                                                        <code class="mt-1 block truncate font-mono text-[11px] text-slate-400">
                                                            {key.fingerprint}
                                                        </code>
                                                    </div>
                                                    <Show when={isAdmin()}>
                                                        <div class="flex items-center gap-2">
                                                            <button
                                                                type="button"
                                                                onClick={() => void handleToggleKey(key)}
                                                                class="rounded border border-slate-700 px-2 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                                                            >
                                                                {key.enabled ? 'Disable' : 'Enable'}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                onClick={() => handleDeleteKey(key.id)}
                                                                class="rounded border border-rose-500/40 px-2 py-1 text-[11px] text-rose-300 hover:bg-rose-500/10"
                                                            >
                                                                Delete
                                                            </button>
                                                        </div>
                                                    </Show>
                                                </div>
                                            )}
                                        </For>
                                        <Show when={signingKeys().length === 0}>
                                            <p class="text-xs text-slate-500">No signing keys configured yet.</p>
                                        </Show>
                                    </div>

                                    <Show when={isAdmin()}>
                                        <form
                                            onSubmit={handleCreateKey}
                                            class="mt-4 flex flex-col gap-3 border-t border-slate-800 pt-4"
                                        >
                                            <div class="grid gap-3 sm:grid-cols-2">
                                                <input
                                                    type="text"
                                                    required
                                                    placeholder="Key label (e.g. primary-2026)"
                                                    value={keyLabel()}
                                                    onInput={(e) => setKeyLabel(e.currentTarget.value)}
                                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100 outline-none focus:border-teal-400"
                                                />
                                                <label class="flex items-center gap-2 text-xs text-slate-300">
                                                    <input
                                                        type="checkbox"
                                                        checked={keyGenerate()}
                                                        onChange={(e) => setKeyGenerate(e.currentTarget.checked)}
                                                    />
                                                    <span>Generate new Ed25519 keypair server-side</span>
                                                </label>
                                            </div>
                                            <Show when={!keyGenerate()}>
                                                <input
                                                    type="text"
                                                    required
                                                    placeholder="Base64 Ed25519 public key"
                                                    value={keyPublicKey()}
                                                    onInput={(e) => setKeyPublicKey(e.currentTarget.value)}
                                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 font-mono text-xs text-slate-100 outline-none focus:border-teal-400"
                                                />
                                            </Show>
                                            <button
                                                type="submit"
                                                class="w-fit rounded-lg bg-slate-800 px-4 py-1.5 text-xs font-semibold text-slate-100 hover:bg-slate-700"
                                            >
                                                {keyGenerate() ? 'Generate key' : 'Pin public key'}
                                            </button>
                                        </form>
                                    </Show>
                                </section>
                            </div>
                        )}
                    </Show>
                </div>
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

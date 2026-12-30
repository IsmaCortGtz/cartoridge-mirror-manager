import { A } from '@solidjs/router';
import { createSignal, For, onMount, Show, type Component } from 'solid-js';
import { AdminLayout } from '../../components/AdminLayout';
import { PasswordConfirmModal } from '../../components/PasswordConfirmModal';
import { ApiError, apiRequest, type Mirror, type SigningKeySummary } from '../../lib/api';
import { useAuth } from '../../lib/auth';
import { copyToClipboard } from '../../lib/clipboard';

export const MirrorsPage: Component = () => {
    const { user } = useAuth();
    const isAdmin = () => user()?.role === 'admin';

    const [mirrors, setMirrors] = createSignal<Mirror[]>([]);
    const [selectedMirrorId, setSelectedMirrorId] = createSignal<number | null>(null);
    const [signingKeys, setSigningKeys] = createSignal<SigningKeySummary[]>([]);
    const [error, setError] = createSignal<string | null>(null);
    const [notice, setNotice] = createSignal<string | null>(null);
    const [plainToken, setPlainToken] = createSignal<string | null>(null);
    const [copiedSlug, setCopiedSlug] = createSignal<string | null>(null);

    // Create mirror form
    const [newSlug, setNewSlug] = createSignal('');
    const [newName, setNewName] = createSignal('');
    const [newPublicUrl, setNewPublicUrl] = createSignal('');
    const [newSchemaMode, setNewSchemaMode] = createSignal<'none' | 'json_schema'>('none');
    const [newManifestSchema, setNewManifestSchema] = createSignal('');
    const [newAccessMode, setNewAccessMode] = createSignal<'public' | 'token'>('public');
    const [newIsDefault, setNewIsDefault] = createSignal(false);
    const [newAllowUnsigned, setNewAllowUnsigned] = createSignal(true);
    const [newDefaultSign, setNewDefaultSign] = createSignal(false);

    // Edit selected mirror settings
    const [editPublicUrl, setEditPublicUrl] = createSignal('');
    const [savingPublicUrl, setSavingPublicUrl] = createSignal(false);
    const [editSchemaMode, setEditSchemaMode] = createSignal<'none' | 'json_schema'>('none');
    const [editManifestSchema, setEditManifestSchema] = createSignal('');
    const [savingSchema, setSavingSchema] = createSignal(false);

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

    const selectMirror = async (mirrorId: number, mirrorList?: Mirror[]) => {
        setSelectedMirrorId(mirrorId);
        const target = (mirrorList ?? mirrors()).find((m) => m.id === mirrorId);
        setEditPublicUrl(target?.public_url ?? '');
        setEditSchemaMode(target?.manifest_schema ? 'json_schema' : 'none');
        setEditManifestSchema(target?.manifest_schema ?? '');
        setError(null);
        try {
            const keyRes = await apiRequest<{ signing_keys: SigningKeySummary[] }>(
                `/api/admin/mirrors/${mirrorId}/signing-keys`,
            );
            setSigningKeys(keyRes.signing_keys);
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    const loadMirrors = async () => {
        try {
            const res = await apiRequest<{ mirrors: Mirror[] }>('/api/admin/mirrors');
            setMirrors(res.mirrors);
            if (res.mirrors.length > 0 && !selectedMirrorId()) {
                await selectMirror(res.mirrors[0].id, res.mirrors);
            } else if (selectedMirrorId()) {
                await selectMirror(selectedMirrorId()!, res.mirrors);
            }
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        }
    };

    onMount(() => {
        void loadMirrors();
    });

    const selectedMirror = () => mirrors().find((m) => m.id === selectedMirrorId()) ?? null;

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
                    public_url: newPublicUrl().trim() || null,
                    manifest_schema: newSchemaMode() === 'json_schema' ? newManifestSchema().trim() || null : null,
                    access_mode: newAccessMode(),
                    is_default: newIsDefault(),
                    allow_unsigned_uploads: newAllowUnsigned(),
                    default_sign_uploads: newDefaultSign(),
                }),
            });
            setNewSlug('');
            setNewName('');
            setNewPublicUrl('');
            setNewSchemaMode('none');
            setNewManifestSchema('');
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

    const handleUpdatePublicUrl = async (event: Event) => {
        event.preventDefault();
        const mirrorId = selectedMirrorId();
        if (!mirrorId) return;
        setError(null);
        setNotice(null);
        setSavingPublicUrl(true);
        try {
            await apiRequest(`/api/admin/mirrors/${mirrorId}`, {
                method: 'PATCH',
                body: JSON.stringify({
                    public_url: editPublicUrl().trim() || null,
                }),
            });
            setNotice('Updated public URL.');
            await loadMirrors();
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        } finally {
            setSavingPublicUrl(false);
        }
    };

    const handleUpdateManifestSchema = async (event: Event) => {
        event.preventDefault();
        const mirrorId = selectedMirrorId();
        if (!mirrorId) return;
        setError(null);
        setNotice(null);
        setSavingSchema(true);
        try {
            const schemaValue = editSchemaMode() === 'json_schema' ? editManifestSchema().trim() || null : null;
            await apiRequest(`/api/admin/mirrors/${mirrorId}`, {
                method: 'PATCH',
                body: JSON.stringify({
                    manifest_schema: schemaValue,
                }),
            });
            setNotice(schemaValue ? 'Updated manifest JSON Schema.' : 'Manifest validation set to None.');
            await loadMirrors();
        } catch (err) {
            if (err instanceof ApiError) setError(err.firstError());
        } finally {
            setSavingSchema(false);
        }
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
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(0)} MB`;
    };

    return (
        <AdminLayout>
            <div class="mx-auto flex max-w-6xl flex-col gap-6">
                <div>
                    <h1 class="text-2xl font-semibold tracking-tight text-slate-50">Mirrors &amp; Keys</h1>
                    <p class="text-sm text-slate-400">
                        Configure mirror channels, access policies, and Ed25519 signing keys. Manage uploaded extensions
                        and versions in{' '}
                        <A href="/admin/packages" class="text-teal-300 hover:underline">
                            Packages
                        </A>
                        .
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
                                <input
                                    type="url"
                                    placeholder="Public URL (optional, e.g. https://mirror.example.com)"
                                    value={newPublicUrl()}
                                    onInput={(e) => setNewPublicUrl(e.currentTarget.value)}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100 outline-none focus:border-teal-400"
                                />
                                <select
                                    value={newSchemaMode()}
                                    onChange={(e) => setNewSchemaMode(e.currentTarget.value as 'none' | 'json_schema')}
                                    class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-slate-100"
                                >
                                    <option value="none">Manifest schema: None (any extension)</option>
                                    <option value="json_schema">Manifest schema: Custom JSON Schema</option>
                                </select>
                                <Show when={newSchemaMode() === 'json_schema'}>
                                    <textarea
                                        rows={4}
                                        placeholder='{"type": "object", "required": ["id", "metadata"]}'
                                        value={newManifestSchema()}
                                        onInput={(e) => setNewManifestSchema(e.currentTarget.value)}
                                        class="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-100 outline-none focus:border-teal-400"
                                    />
                                </Show>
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
                                Select or create a mirror to manage settings and signing keys.
                            </div>
                        }
                    >
                        {(mirror) => (
                            <div class="flex flex-col gap-6">
                                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-5">
                                    <div class="flex flex-wrap items-start justify-between gap-4">
                                        <div>
                                            <div class="flex items-center gap-2">
                                                <h2 class="text-lg font-semibold text-slate-100">{mirror().name}</h2>
                                                <Show when={mirror().is_default}>
                                                    <span class="rounded bg-teal-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-teal-300">
                                                        Default
                                                    </span>
                                                </Show>
                                            </div>
                                            <p class="mt-1 text-xs text-slate-400">
                                                Access: <span class="text-slate-200">{mirror().access_mode}</span> · Max
                                                archive:{' '}
                                                <span class="text-slate-200">
                                                    {formatBytes(mirror().max_archive_bytes)}
                                                </span>{' '}
                                                · Unsigned uploads:{' '}
                                                <span class="text-slate-200">
                                                    {mirror().allow_unsigned_uploads ? 'Allowed' : 'Blocked'}
                                                </span>
                                            </p>
                                        </div>
                                        <A
                                            href={`/admin/packages?mirror=${mirror().id}`}
                                            class="rounded-lg bg-teal-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-teal-400"
                                        >
                                            Manage packages →
                                        </A>
                                    </div>

                                    <div class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-slate-800 bg-slate-950/70 px-4 py-2.5">
                                        <code class="truncate text-xs text-sky-300">{mirrorUrl(mirror())}</code>
                                        <button
                                            type="button"
                                            onClick={() => void copyUrl(mirror())}
                                            class={`rounded border px-2.5 py-1 text-xs font-medium transition ${
                                                copiedSlug() === mirror().slug
                                                    ? 'border-teal-500/60 bg-teal-500/15 text-teal-300'
                                                    : 'border-slate-700 text-slate-200 hover:bg-slate-800'
                                            }`}
                                        >
                                            {copiedSlug() === mirror().slug ? 'Copied!' : 'Copy URL'}
                                        </button>
                                    </div>

                                    <Show when={isAdmin()}>
                                        <form
                                            onSubmit={handleUpdatePublicUrl}
                                            class="mt-3 flex flex-wrap items-center gap-2"
                                        >
                                            <input
                                                type="url"
                                                placeholder="Public URL override (e.g. https://mirror.example.com)"
                                                value={editPublicUrl()}
                                                onInput={(e) => setEditPublicUrl(e.currentTarget.value)}
                                                class="min-w-[240px] flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-slate-100 outline-none focus:border-teal-400"
                                            />
                                            <button
                                                type="submit"
                                                disabled={savingPublicUrl()}
                                                class="rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-slate-700 disabled:opacity-50"
                                            >
                                                {savingPublicUrl() ? 'Saving…' : 'Save'}
                                            </button>
                                        </form>
                                        <p class="mt-1.5 text-[11px] text-slate-500">
                                            Overrides the base URL used in <code>repository.json</code> download links
                                            (leave empty to use the request origin).
                                        </p>

                                        <form
                                            onSubmit={handleUpdateManifestSchema}
                                            class="mt-4 flex flex-col gap-2 border-t border-slate-800 pt-4"
                                        >
                                            <div class="flex flex-wrap items-center justify-between gap-2">
                                                <label class="text-xs font-medium text-slate-300">
                                                    Manifest validation
                                                </label>
                                                <select
                                                    value={editSchemaMode()}
                                                    onChange={(e) =>
                                                        setEditSchemaMode(
                                                            e.currentTarget.value as 'none' | 'json_schema',
                                                        )
                                                    }
                                                    class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs text-slate-100"
                                                >
                                                    <option value="none">None (any react-native-extended)</option>
                                                    <option value="json_schema">Custom JSON Schema</option>
                                                </select>
                                            </div>
                                            <Show when={editSchemaMode() === 'json_schema'}>
                                                <textarea
                                                    rows={6}
                                                    placeholder='{"type": "object", "required": ["id", "metadata"]}'
                                                    value={editManifestSchema()}
                                                    onInput={(e) => setEditManifestSchema(e.currentTarget.value)}
                                                    class="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-100 outline-none focus:border-teal-400"
                                                />
                                            </Show>
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="text-[11px] text-slate-500">
                                                    Validates the full <code>manifest.json</code> on new uploads only.
                                                </span>
                                                <button
                                                    type="submit"
                                                    disabled={savingSchema()}
                                                    class="rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-slate-700 disabled:opacity-50"
                                                >
                                                    {savingSchema() ? 'Saving…' : 'Save schema'}
                                                </button>
                                            </div>
                                        </form>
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

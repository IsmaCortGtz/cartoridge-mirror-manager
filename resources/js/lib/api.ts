export interface AuthUser {
    id: number;
    username: string;
    display_name: string;
    role: 'admin' | 'maintainer';
    has_two_factor: boolean;
    requires_two_factor_setup: boolean;
    must_change_password: boolean;
    disabled_at: string | null;
}

export interface Mirror {
    id: number;
    slug: string;
    name: string;
    description: string | null;
    public_url: string | null;
    manifest_schema: string | null;
    is_default: boolean;
    access_mode: 'public' | 'token';
    read_token_header: string;
    allow_unsigned_uploads: boolean;
    default_sign_uploads: boolean;
    max_archive_bytes: number;
    enabled: boolean;
    created_at: string;
    updated_at: string;
}

export interface Extension {
    id: number;
    mirror_id: number;
    extension_id: string;
    name: string;
    description: string | null;
    author: string | null;
    homepage: string | null;
    license: string | null;
    cover_path: string | null;
    icon_path: string | null;
    published: boolean;
    created_at: string;
    updated_at: string;
}

export interface ExtensionRelease {
    id: number;
    extension_id: number;
    version: string;
    archive_path: string;
    sha256: string;
    size: number;
    required_library_version: string;
    required_app_version: string;
    signed: boolean;
    signer_fingerprint: string | null;
    changelog: string | null;
    deprecated: boolean;
    downloads_count: number;
    published_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface SigningKeySummary {
    id: number;
    mirror_id: number;
    extension_id: number | null;
    label: string;
    public_key: string;
    fingerprint: string;
    enabled: boolean;
    server_managed: boolean;
    created_at?: string;
}

export interface AuditEvent {
    id: number;
    actor_user_id: number | null;
    action: string;
    target_type: string | null;
    target_id: string | null;
    metadata: Record<string, unknown>;
    ip_address: string | null;
    created_at: string;
}

export interface DashboardData {
    counts: {
        mirrors: number;
        extensions: number;
        releases: number;
        downloads: number;
        signing_keys: number;
        users: number;
    };
    mirrors: Mirror[];
    recent_audit_events: AuditEvent[];
}

export class ApiError extends Error {
    readonly status: number;
    readonly errors: Record<string, string[]>;

    constructor(status: number, message: string, errors: Record<string, string[]> = {}) {
        super(message);
        this.name = 'ApiError';
        this.status = status;
        this.errors = errors;
    }

    firstError(field?: string): string {
        if (field && this.errors[field]?.length) {
            return this.errors[field][0];
        }
        const firstKey = Object.keys(this.errors)[0];
        if (firstKey && this.errors[firstKey]?.length) {
            return this.errors[firstKey][0];
        }
        return this.message;
    }
}

export function readCsrfToken(): string | null {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    if (match?.[1]) {
        try {
            return decodeURIComponent(match[1]);
        } catch {
            return match[1];
        }
    }

    const meta = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]');
    return meta?.content || null;
}

export async function apiRequest<T = unknown>(path: string, init: RequestInit = {}): Promise<T> {
    const method = (init.method ?? 'GET').toUpperCase();
    const isMutating = method !== 'GET' && method !== 'HEAD' && method !== 'OPTIONS';
    const isFormData = typeof FormData !== 'undefined' && init.body instanceof FormData;

    const headers = new Headers(init.headers);
    if (!headers.has('Accept')) {
        headers.set('Accept', 'application/json');
    }
    if (!isFormData && init.body !== undefined && !headers.has('Content-Type')) {
        headers.set('Content-Type', 'application/json');
    }
    if (isMutating) {
        const csrf = readCsrfToken();
        if (csrf && !headers.has('X-XSRF-TOKEN')) {
            headers.set('X-XSRF-TOKEN', csrf);
        }
    }

    const response = await fetch(path, {
        ...init,
        method,
        headers,
        credentials: 'same-origin',
    });

    if (response.status === 204) {
        return undefined as T;
    }

    const contentType = response.headers.get('content-type') ?? '';
    const isJson = contentType.includes('application/json');
    const payload = isJson ? await response.json().catch(() => null) : null;

    if (!response.ok) {
        const message =
            (payload && typeof payload === 'object' && 'error' in payload && typeof payload.error === 'string'
                ? payload.error
                : null) ??
            (payload && typeof payload === 'object' && 'message' in payload && typeof payload.message === 'string'
                ? payload.message
                : null) ??
            `Request failed (${response.status})`;

        const errors: Record<string, string[]> = {};
        if (
            payload &&
            typeof payload === 'object' &&
            'errors' in payload &&
            payload.errors &&
            typeof payload.errors === 'object'
        ) {
            for (const [key, value] of Object.entries(payload.errors as Record<string, unknown>)) {
                if (Array.isArray(value)) {
                    errors[key] = value.map(String);
                } else if (typeof value === 'string') {
                    errors[key] = [value];
                }
            }
        }

        throw new ApiError(response.status, message, errors);
    }

    return payload as T;
}

export function apiUploadWithProgress<T = unknown>(
    path: string,
    formData: FormData,
    onProgress: (percent: number) => void,
): Promise<T> {
    return new Promise((resolve, reject) => {
        const xhr = new XMLHttpRequest();
        xhr.open('POST', path, true);
        xhr.withCredentials = true;
        xhr.setRequestHeader('Accept', 'application/json');

        const csrf = readCsrfToken();
        if (csrf) {
            xhr.setRequestHeader('X-XSRF-TOKEN', csrf);
        }

        xhr.upload.onprogress = (event) => {
            if (event.lengthComputable && event.total > 0) {
                onProgress(Math.min(100, Math.round((event.loaded / event.total) * 100)));
            }
        };

        xhr.onerror = () => {
            reject(new ApiError(0, 'Network error while uploading archive.'));
        };

        xhr.onabort = () => {
            reject(new ApiError(0, 'Upload aborted.'));
        };

        xhr.onload = () => {
            const contentType = xhr.getResponseHeader('content-type') ?? '';
            const isJson = contentType.includes('application/json');
            let payload: unknown = null;
            if (isJson && xhr.responseText) {
                try {
                    payload = JSON.parse(xhr.responseText);
                } catch {
                    payload = null;
                }
            }

            if (xhr.status >= 200 && xhr.status < 300) {
                resolve(payload as T);
                return;
            }

            const message =
                (payload && typeof payload === 'object' && 'error' in payload && typeof payload.error === 'string'
                    ? payload.error
                    : null) ??
                (payload && typeof payload === 'object' && 'message' in payload && typeof payload.message === 'string'
                    ? payload.message
                    : null) ??
                `Upload failed (${xhr.status})`;

            const errors: Record<string, string[]> = {};
            if (
                payload &&
                typeof payload === 'object' &&
                'errors' in payload &&
                payload.errors &&
                typeof payload.errors === 'object'
            ) {
                for (const [key, value] of Object.entries(payload.errors as Record<string, unknown>)) {
                    if (Array.isArray(value)) {
                        errors[key] = value.map(String);
                    } else if (typeof value === 'string') {
                        errors[key] = [value];
                    }
                }
            }

            reject(new ApiError(xhr.status, message, errors));
        };

        xhr.send(formData);
    });
}

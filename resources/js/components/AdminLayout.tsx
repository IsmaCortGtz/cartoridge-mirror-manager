import { A, useLocation, useNavigate } from '@solidjs/router';
import { createEffect, Show, type ParentComponent } from 'solid-js';
import { useAuth } from '../lib/auth';

export const AdminLayout: ParentComponent = (props) => {
    const { user, loading, logout } = useAuth();
    const navigate = useNavigate();
    const location = useLocation();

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
        if (current.requires_two_factor_setup) {
            navigate('/setup-2fa', { replace: true });
        }
    });

    const handleLogout = async () => {
        await logout();
        navigate('/login', { replace: true });
    };

    const isActive = (path: string) => {
        if (path === '/admin') return location.pathname === '/admin';
        return location.pathname.startsWith(path);
    };

    const navLinkClass = (path: string) =>
        `flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition ${
            isActive(path)
                ? 'bg-teal-500/15 text-teal-300 border border-teal-500/30'
                : 'text-slate-300 border border-transparent hover:bg-slate-800/70 hover:text-slate-100'
        }`;

    return (
        <Show
            when={!loading() && user() && !user()?.must_change_password && !user()?.requires_two_factor_setup}
            fallback={
                <div class="flex min-h-screen items-center justify-center bg-slate-950 text-sm text-slate-400">
                    Loading workspace...
                </div>
            }
        >
            <div class="min-h-screen bg-slate-950 text-slate-100 md:grid md:grid-cols-[240px_1fr]">
                <aside class="flex flex-col border-b border-slate-800/80 bg-slate-900/60 p-4 md:min-h-screen md:border-r md:border-b-0">
                    <A href="/admin" class="mb-6 flex items-center gap-2.5 px-2">
                        <img src="/logo.svg" alt="RN-Extended Mirror Manager" class="h-8 w-8 shrink-0 rounded-lg" />
                        <div class="flex flex-col">
                            <span class="text-sm font-semibold text-slate-100">RN-Extended</span>
                            <span class="text-[11px] text-slate-400">Mirror Manager</span>
                        </div>
                    </A>

                    <nav class="flex flex-col gap-1">
                        <A href="/admin" class={navLinkClass('/admin')}>
                            Dashboard
                        </A>
                        <A href="/admin/packages" class={navLinkClass('/admin/packages')}>
                            Packages
                        </A>
                        <A href="/admin/mirrors" class={navLinkClass('/admin/mirrors')}>
                            Mirrors &amp; Keys
                        </A>
                        <Show when={user()?.role === 'admin'}>
                            <A href="/admin/users" class={navLinkClass('/admin/users')}>
                                Users
                            </A>
                            <A href="/admin/audit" class={navLinkClass('/admin/audit')}>
                                Audit Log
                            </A>
                        </Show>
                        <div class="my-2 border-t border-slate-800/80" />
                        <A
                            href="/docs"
                            class="flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium text-slate-400 transition hover:bg-slate-800/70 hover:text-slate-100"
                        >
                            Documentation
                        </A>
                    </nav>
                </aside>

                <div class="flex min-w-0 flex-col">
                    <header class="flex items-center justify-between gap-4 border-b border-slate-800/80 bg-slate-950/80 px-6 py-3.5 backdrop-blur">
                        <div class="flex items-center gap-2 text-xs text-slate-400">
                            <span class="h-2 w-2 rounded-full bg-teal-400" />
                            <span>Signed in as</span>
                            <span class="font-medium text-slate-100">{user()?.display_name}</span>
                            <span class="text-slate-500">(@{user()?.username})</span>
                        </div>

                        <div class="flex items-center gap-3">
                            <span class="rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-amber-300">
                                {user()?.role}
                            </span>
                            <button
                                type="button"
                                onClick={handleLogout}
                                class="rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-600 hover:bg-slate-800 hover:text-slate-100"
                            >
                                Sign out
                            </button>
                        </div>
                    </header>

                    <main class="flex-1 p-6">{props.children}</main>
                </div>
            </div>
        </Show>
    );
};

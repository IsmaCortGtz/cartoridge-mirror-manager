import { A, Route, Router } from '@solidjs/router';
import { ErrorBoundary, type Component } from 'solid-js';
import { AuthProvider } from './lib/auth';
import { AuditLogPage } from './pages/admin/AuditLogPage';
import { DashboardPage } from './pages/admin/DashboardPage';
import { MirrorsPage } from './pages/admin/MirrorsPage';
import { PackageDetailPage } from './pages/admin/PackageDetailPage';
import { PackagesPage } from './pages/admin/PackagesPage';
import { UsersPage } from './pages/admin/UsersPage';
import { ChangePasswordPage } from './pages/ChangePasswordPage';
import { DocsPage } from './pages/DocsPage';
import { LoginPage } from './pages/LoginPage';
import { SetupTwoFactorPage } from './pages/SetupTwoFactorPage';
import { TwoFactorChallengePage } from './pages/TwoFactorChallengePage';

const HomeShell: Component = () => {
    return (
        <main class="mx-auto flex min-h-screen max-w-3xl flex-col justify-center gap-6 px-6 py-16">
            <div class="inline-flex w-fit items-center gap-2 rounded-full border border-teal-500/30 bg-teal-500/10 px-3 py-1 text-xs font-medium text-teal-300">
                <span class="h-2 w-2 rounded-full bg-amber-400" />
                Self-hosted extension mirror
            </div>

            <div class="flex flex-col gap-3">
                <div class="flex items-center gap-4">
                    <img src="/logo.svg" alt="RN-Extended Mirror Manager" class="h-12 w-12 shrink-0 rounded-xl" />
                    <h1 class="text-4xl font-semibold tracking-tight text-slate-50">RN-Extended Mirror Manager</h1>
                </div>
                <p class="max-w-2xl text-base leading-relaxed text-slate-300">
                    Self-hosted extension mirror and administration server built with Laravel for Rust, SQLite, Laravel
                    Storage, mandatory Google Authenticator 2FA, strict cookie sessions, and SolidJS with TypeScript.
                </p>
            </div>

            <div class="grid gap-4 sm:grid-cols-3">
                <A
                    href="/admin"
                    class="rounded-xl border border-slate-800 bg-slate-900/70 p-4 transition hover:border-teal-500/50"
                >
                    <h2 class="text-sm font-semibold text-teal-300">Admin Console</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        Manage mirrors, upload signed releases, keys, users, and audit logs.
                    </p>
                </A>
                <A
                    href="/docs"
                    class="rounded-xl border border-slate-800 bg-slate-900/70 p-4 transition hover:border-sky-500/50"
                >
                    <h2 class="text-sm font-semibold text-sky-300">Documentation Portal</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        Browse the live human-readable guides served straight from{' '}
                        <code class="text-slate-200">docs/</code> at <code class="text-slate-200">/docs</code>.
                    </p>
                </A>
                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
                    <h2 class="text-sm font-semibold text-amber-300">Mirror Endpoints</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        Standard <code class="text-slate-200">react-native-extended</code>{' '}
                        <code class="text-slate-200">repository.json</code> and archive streams are live under{' '}
                        <code class="text-slate-200">/mirror</code>.
                    </p>
                </section>
            </div>
        </main>
    );
};

const NotFoundPage: Component = () => {
    return (
        <main class="mx-auto flex min-h-screen max-w-xl flex-col items-center justify-center gap-4 px-6 py-16 text-center">
            <span class="rounded-full border border-amber-500/30 bg-amber-500/10 px-3 py-1 text-xs font-semibold text-amber-300">
                404
            </span>
            <h1 class="text-3xl font-semibold tracking-tight text-slate-50">Page not found</h1>
            <p class="text-sm text-slate-400">The requested route does not exist in RN-Extended Mirror Manager.</p>
            <div class="mt-2 flex flex-wrap items-center justify-center gap-3">
                <A
                    href="/"
                    class="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-800"
                >
                    Home
                </A>
                <A
                    href="/admin"
                    class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-teal-400"
                >
                    Admin Console
                </A>
                <A
                    href="/docs"
                    class="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-800"
                >
                    Documentation
                </A>
            </div>
        </main>
    );
};

export const RootApp: Component = () => {
    return (
        <ErrorBoundary
            fallback={(err, reset) => (
                <main class="mx-auto flex min-h-screen max-w-xl flex-col items-center justify-center gap-4 px-6 py-16 text-center">
                    <h1 class="text-2xl font-semibold text-slate-50">Something went wrong</h1>
                    <p class="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-2 font-mono text-xs text-rose-300">
                        {err instanceof Error ? err.message : String(err)}
                    </p>
                    <div class="flex items-center gap-3">
                        <button
                            type="button"
                            onClick={reset}
                            class="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-800"
                        >
                            Try again
                        </button>
                        <button
                            type="button"
                            onClick={() => window.location.reload()}
                            class="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-teal-400"
                        >
                            Reload page
                        </button>
                    </div>
                </main>
            )}
        >
            <AuthProvider>
                <Router>
                    <Route path="/" component={HomeShell} />
                    <Route path="/docs" component={DocsPage} />
                    <Route path="/docs/:slug" component={DocsPage} />
                    <Route path="/login" component={LoginPage} />
                    <Route path="/change-password" component={ChangePasswordPage} />
                    <Route path="/two-factor-challenge" component={TwoFactorChallengePage} />
                    <Route path="/setup-2fa" component={SetupTwoFactorPage} />
                    <Route path="/admin" component={DashboardPage} />
                    <Route path="/admin/packages" component={PackagesPage} />
                    <Route path="/admin/packages/:id" component={PackageDetailPage} />
                    <Route path="/admin/mirrors" component={MirrorsPage} />
                    <Route path="/admin/users" component={UsersPage} />
                    <Route path="/admin/audit" component={AuditLogPage} />
                    <Route path="*404" component={NotFoundPage} />
                </Router>
            </AuthProvider>
        </ErrorBoundary>
    );
};

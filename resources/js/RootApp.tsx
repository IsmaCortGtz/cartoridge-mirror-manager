import { A, Route, Router } from '@solidjs/router';
import type { Component } from 'solid-js';
import { AuthProvider } from './lib/auth';
import { AuditLogPage } from './pages/admin/AuditLogPage';
import { DashboardPage } from './pages/admin/DashboardPage';
import { MirrorsPage } from './pages/admin/MirrorsPage';
import { PackageDetailPage } from './pages/admin/PackageDetailPage';
import { PackagesPage } from './pages/admin/PackagesPage';
import { UsersPage } from './pages/admin/UsersPage';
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
                <h1 class="text-4xl font-semibold tracking-tight text-slate-50">CartoRidge Mirror Manager</h1>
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
                        CartoRidge <code class="text-slate-200">repository.json</code> and archive streams are live
                        under <code class="text-slate-200">/mirror</code>.
                    </p>
                </section>
            </div>
        </main>
    );
};

export const RootApp: Component = () => {
    return (
        <AuthProvider>
            <Router>
                <Route path="/" component={HomeShell} />
                <Route path="/docs" component={DocsPage} />
                <Route path="/docs/:slug" component={DocsPage} />
                <Route path="/login" component={LoginPage} />
                <Route path="/two-factor-challenge" component={TwoFactorChallengePage} />
                <Route path="/setup-2fa" component={SetupTwoFactorPage} />
                <Route path="/admin" component={DashboardPage} />
                <Route path="/admin/packages" component={PackagesPage} />
                <Route path="/admin/packages/:id" component={PackageDetailPage} />
                <Route path="/admin/mirrors" component={MirrorsPage} />
                <Route path="/admin/users" component={UsersPage} />
                <Route path="/admin/audit" component={AuditLogPage} />
            </Router>
        </AuthProvider>
    );
};

import { A, Route, Router } from '@solidjs/router';
import type { Component } from 'solid-js';
import { DocsPage } from './pages/DocsPage';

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

            <div class="grid gap-4 sm:grid-cols-2">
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
                    <h2 class="text-sm font-semibold text-teal-300">Mirror Endpoints</h2>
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
        <Router>
            <Route path="/" component={HomeShell} />
            <Route path="/docs" component={DocsPage} />
            <Route path="/docs/:slug" component={DocsPage} />
        </Router>
    );
};

import type { Component } from 'solid-js';

export const RootApp: Component = () => {
    return (
        <main class="mx-auto flex min-h-screen max-w-3xl flex-col justify-center gap-6 px-6 py-16">
            <div class="inline-flex w-fit items-center gap-2 rounded-full border border-teal-500/30 bg-teal-500/10 px-3 py-1 text-xs font-medium text-teal-300">
                <span class="h-2 w-2 rounded-full bg-amber-400" />
                Self-hosted extension mirror
            </div>

            <div class="flex flex-col gap-3">
                <h1 class="text-4xl font-semibold tracking-tight text-slate-50">CartoRidge Mirror Manager</h1>
                <p class="max-w-2xl text-base leading-relaxed text-slate-300">
                    Environment bootstrapped with Laravel for Rust, SQLite, Laravel Storage, strict cookie sessions, and
                    SolidJS with TypeScript. Feature routes are pending confirmation of open architectural decisions in{' '}
                    <code class="rounded bg-slate-800 px-1.5 py-0.5 text-sm text-teal-300">
                        agent_docs/memory/open_questions.md
                    </code>
                    .
                </p>
            </div>

            <div class="grid gap-4 sm:grid-cols-2">
                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
                    <h2 class="text-sm font-semibold text-sky-300">Documentation Portal</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        Human-readable guides live in <code class="text-slate-200">docs/</code> and will be served at{' '}
                        <code class="text-slate-200">/docs</code> in Phase 5.
                    </p>
                </section>
                <section class="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
                    <h2 class="text-sm font-semibold text-teal-300">Mirror Endpoints</h2>
                    <p class="mt-1 text-sm text-slate-400">
                        CartoRidge <code class="text-slate-200">repository.json</code> and archive streams will be
                        served under <code class="text-slate-200">/mirror</code> in Phase 4.
                    </p>
                </section>
            </div>
        </main>
    );
};

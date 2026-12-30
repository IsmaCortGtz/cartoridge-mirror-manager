import { A, useParams } from '@solidjs/router';
import { createEffect, createMemo, createResource, createSignal, For, Show, type Component } from 'solid-js';
import { copyToClipboard } from '../lib/clipboard';

interface DocNavItem {
    slug: string;
    title: string;
}

interface DocHeading {
    id: string;
    level: number;
    text: string;
}

interface DocPayload {
    doc: {
        slug: string;
        title: string;
        markdown: string;
        html: string;
        headings: DocHeading[];
    };
    nav: DocNavItem[];
}

const CALLOUT_LABELS: Record<string, string> = {
    note: 'Note',
    tip: 'Tip',
    important: 'Important',
    warning: 'Warning',
    caution: 'Caution',
};

async function fetchDoc(slug: string): Promise<DocPayload> {
    const response = await fetch(`/api/docs/${encodeURIComponent(slug)}`, {
        headers: { Accept: 'application/json' },
    });

    if (!response.ok) {
        throw new Error(response.status === 404 ? 'Documentation page not found.' : 'Failed to load documentation.');
    }

    return (await response.json()) as DocPayload;
}

function enhanceDocContent(article: HTMLElement): void {
    // 1. Wrap tables in horizontal scroll containers so wide cells never overflow sidebars.
    for (const table of Array.from(article.querySelectorAll('table'))) {
        if (table.parentElement?.classList.contains('doc-table-wrap')) {
            continue;
        }
        const wrapper = document.createElement('div');
        wrapper.className = 'doc-table-wrap';
        table.parentNode?.insertBefore(wrapper, table);
        wrapper.appendChild(table);
    }

    // 2. Wrap code blocks with a language badge and a copy-to-clipboard button.
    for (const pre of Array.from(article.querySelectorAll('pre'))) {
        if (pre.parentElement?.classList.contains('doc-code-block')) {
            continue;
        }
        const code = pre.querySelector('code');
        const langMatch = code?.className.match(/language-([a-z0-9_-]+)/i);
        const lang = langMatch ? langMatch[1].toLowerCase() : 'code';

        const wrapper = document.createElement('div');
        wrapper.className = 'doc-code-block';

        const header = document.createElement('div');
        header.className = 'doc-code-header';

        const langSpan = document.createElement('span');
        langSpan.className = 'doc-code-lang';
        langSpan.textContent = lang;

        const copyBtn = document.createElement('button');
        copyBtn.type = 'button';
        copyBtn.className = 'doc-copy-btn';
        copyBtn.textContent = 'Copy';
        copyBtn.setAttribute('aria-label', `Copy ${lang} snippet`);

        let resetTimer: number | undefined;
        copyBtn.addEventListener('click', () => {
            const text = code?.textContent ?? pre.textContent ?? '';
            void copyToClipboard(text).then((ok) => {
                if (!ok) {
                    return;
                }
                copyBtn.textContent = 'Copied!';
                copyBtn.dataset.copied = 'true';
                if (resetTimer !== undefined) {
                    window.clearTimeout(resetTimer);
                }
                resetTimer = window.setTimeout(() => {
                    copyBtn.textContent = 'Copy';
                    delete copyBtn.dataset.copied;
                }, 1800);
            });
        });

        header.appendChild(langSpan);
        header.appendChild(copyBtn);

        pre.parentNode?.insertBefore(wrapper, pre);
        wrapper.appendChild(header);
        wrapper.appendChild(pre);
    }

    // 3. Upgrade GitHub-style alert blockquotes ([!NOTE], [!TIP], [!IMPORTANT], [!WARNING], [!CAUTION]).
    for (const blockquote of Array.from(article.querySelectorAll('blockquote'))) {
        if (blockquote.classList.contains('doc-callout')) {
            continue;
        }
        const firstP = blockquote.querySelector('p');
        const firstNode = firstP?.firstChild;
        if (!firstP || !firstNode || firstNode.nodeType !== Node.TEXT_NODE) {
            continue;
        }
        const raw = firstNode.textContent ?? '';
        const match = raw.match(/^\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/);
        if (!match) {
            continue;
        }
        const kind = match[1].toLowerCase();
        firstNode.textContent = raw.slice(match[0].length);
        blockquote.classList.add('doc-callout', `doc-callout-${kind}`);

        const title = document.createElement('div');
        title.className = 'doc-callout-title';
        title.textContent = CALLOUT_LABELS[kind] ?? kind;
        blockquote.insertBefore(title, blockquote.firstChild);
    }
}

export const DocsPage: Component = () => {
    const params = useParams<{ slug?: string }>();
    const [search, setSearch] = createSignal('');
    const [sidebarOpen, setSidebarOpen] = createSignal(false);
    const [copiedMarkdown, setCopiedMarkdown] = createSignal(false);
    const [articleRef, setArticleRef] = createSignal<HTMLElement | undefined>();

    const activeSlug = createMemo(() => params.slug || 'index');
    const [data] = createResource(activeSlug, fetchDoc);

    createEffect(() => {
        const html = data()?.doc.html;
        const article = articleRef();
        if (html && article) {
            queueMicrotask(() => {
                enhanceDocContent(article);
            });
        }
    });

    const copyMarkdown = () => {
        const markdown = data()?.doc.markdown;
        if (!markdown) {
            return;
        }
        void copyToClipboard(markdown).then((ok) => {
            if (!ok) {
                return;
            }
            setCopiedMarkdown(true);
            window.setTimeout(() => setCopiedMarkdown(false), 1800);
        });
    };

    const filteredNav = createMemo(() => {
        const nav = data()?.nav ?? [];
        const needle = search().trim().toLowerCase();
        if (!needle) {
            return nav;
        }
        return nav.filter(
            (item) => item.title.toLowerCase().includes(needle) || item.slug.toLowerCase().includes(needle),
        );
    });

    const adjacent = createMemo(() => {
        const nav = data()?.nav ?? [];
        const index = nav.findIndex((item) => item.slug === activeSlug());
        if (index < 0) {
            return { prev: null as DocNavItem | null, next: null as DocNavItem | null };
        }
        return {
            prev: index > 0 ? nav[index - 1] : null,
            next: index < nav.length - 1 ? nav[index + 1] : null,
        };
    });

    const docHref = (slug: string) => (slug === 'index' ? '/docs' : `/docs/${slug}`);

    return (
        <div class="min-h-screen overflow-x-clip bg-slate-950 text-slate-100">
            <header class="sticky top-0 z-20 border-b border-slate-800 bg-slate-950/90 backdrop-blur">
                <div class="mx-auto flex max-w-[90rem] items-center justify-between gap-4 px-4 py-3 sm:px-6">
                    <div class="flex items-center gap-3">
                        <button
                            type="button"
                            onClick={() => setSidebarOpen((open) => !open)}
                            class="rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-800 lg:hidden"
                        >
                            Menu
                        </button>
                        <A href="/" class="flex items-center gap-2 text-sm font-semibold text-slate-50">
                            <img src="/logo.svg" alt="RN-Extended Mirror Manager" class="h-6 w-6 rounded-md" />
                            RN-Extended Mirror Manager
                        </A>
                        <span class="text-slate-600">/</span>
                        <span class="text-sm font-medium text-teal-300">Docs</span>
                    </div>

                    <div class="flex items-center gap-2 text-xs text-slate-400 sm:gap-3">
                        <span class="hidden md:inline">Single source: docs/{activeSlug()}.md</span>
                        <Show when={data()?.doc.markdown}>
                            <button
                                type="button"
                                onClick={copyMarkdown}
                                class="rounded-lg border border-slate-700 px-3 py-1.5 font-medium text-slate-200 transition hover:border-teal-500/50 hover:text-teal-300"
                            >
                                {copiedMarkdown() ? 'Copied!' : 'Copy Markdown'}
                            </button>
                        </Show>
                        <A
                            href="/"
                            class="rounded-lg border border-slate-700 px-3 py-1.5 font-medium text-slate-200 hover:border-teal-500/50 hover:text-teal-300"
                        >
                            Home
                        </A>
                    </div>
                </div>
            </header>

            <div class="mx-auto grid max-w-[90rem] gap-8 px-4 py-8 sm:px-6 lg:grid-cols-[240px_minmax(0,1fr)_220px]">
                <aside
                    class={`${sidebarOpen() ? 'block' : 'hidden'} lg:block lg:sticky lg:top-20 lg:max-h-[calc(100vh-5.5rem)] lg:self-start lg:overflow-y-auto lg:pr-1`}
                    aria-label="Documentation navigation"
                >
                    <div class="flex flex-col gap-4 rounded-xl border border-slate-800 bg-slate-900/60 p-4 lg:border-0 lg:bg-transparent lg:p-0">
                        <input
                            type="search"
                            value={search()}
                            onInput={(event) => setSearch(event.currentTarget.value)}
                            placeholder="Filter guides..."
                            class="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-slate-100 placeholder-slate-500 focus:border-teal-400 focus:outline-none"
                        />

                        <nav class="flex flex-col gap-1">
                            <For each={filteredNav()}>
                                {(item) => (
                                    <A
                                        href={docHref(item.slug)}
                                        onClick={() => setSidebarOpen(false)}
                                        class={`rounded-lg px-3 py-2 text-sm transition ${
                                            activeSlug() === item.slug
                                                ? 'bg-teal-500/15 font-medium text-teal-300'
                                                : 'text-slate-300 hover:bg-slate-900 hover:text-slate-100'
                                        }`}
                                    >
                                        {item.title}
                                    </A>
                                )}
                            </For>
                        </nav>
                    </div>
                </aside>

                <main class="min-w-0">
                    <Show
                        when={!data.loading}
                        fallback={<div class="py-12 text-sm text-slate-400">Loading documentation...</div>}
                    >
                        <Show
                            when={data.error === undefined && data()}
                            fallback={
                                <div class="rounded-xl border border-amber-500/30 bg-amber-500/10 p-6 text-amber-200">
                                    <h1 class="text-lg font-semibold">Page unavailable</h1>
                                    <p class="mt-2 text-sm">
                                        {data.error instanceof Error
                                            ? data.error.message
                                            : 'Documentation page not found.'}
                                    </p>
                                    <A
                                        href="/docs"
                                        class="mt-4 inline-block text-sm font-medium text-teal-300 underline"
                                    >
                                        Return to documentation index
                                    </A>
                                </div>
                            }
                        >
                            {(payload) => (
                                <>
                                    {/* HTML is rendered server-side by pulldown-cmark with raw HTML escaped. */}
                                    <article ref={setArticleRef} class="doc-content" innerHTML={payload().doc.html} />

                                    <div class="mt-12 grid gap-4 border-t border-slate-800 pt-6 sm:grid-cols-2">
                                        <Show when={adjacent().prev} fallback={<div />}>
                                            {(prev) => (
                                                <A
                                                    href={docHref(prev().slug)}
                                                    class="rounded-xl border border-slate-800 bg-slate-900/60 p-4 transition hover:border-teal-500/40"
                                                >
                                                    <span class="block text-xs text-slate-500">Previous</span>
                                                    <span class="mt-1 block text-sm font-medium text-teal-300">
                                                        {prev().title}
                                                    </span>
                                                </A>
                                            )}
                                        </Show>
                                        <Show when={adjacent().next}>
                                            {(next) => (
                                                <A
                                                    href={docHref(next().slug)}
                                                    class="rounded-xl border border-slate-800 bg-slate-900/60 p-4 text-right transition hover:border-teal-500/40"
                                                >
                                                    <span class="block text-xs text-slate-500">Next</span>
                                                    <span class="mt-1 block text-sm font-medium text-teal-300">
                                                        {next().title}
                                                    </span>
                                                </A>
                                            )}
                                        </Show>
                                    </div>
                                </>
                            )}
                        </Show>
                    </Show>
                </main>

                <aside
                    class="hidden lg:block lg:sticky lg:top-20 lg:max-h-[calc(100vh-5.5rem)] lg:self-start lg:overflow-y-auto lg:pr-1"
                    aria-label="On this page"
                >
                    <Show when={(data()?.doc.headings.length ?? 0) > 0}>
                        <div class="flex flex-col gap-2 border-l border-slate-800 pl-4">
                            <span class="text-xs font-semibold uppercase tracking-wide text-slate-500">
                                On this page
                            </span>
                            <For each={data()?.doc.headings ?? []}>
                                {(heading) => (
                                    <a
                                        href={`#${heading.id}`}
                                        class={`text-xs leading-5 text-slate-400 transition hover:text-teal-300 ${
                                            heading.level === 3 ? 'pl-3' : ''
                                        }`}
                                    >
                                        {heading.text}
                                    </a>
                                )}
                            </For>
                        </div>
                    </Show>
                </aside>
            </div>
        </div>
    );
};

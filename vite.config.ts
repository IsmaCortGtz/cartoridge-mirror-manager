import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import solid from 'vite-plugin-solid';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig(() => ({
    lint: {
        ignorePatterns: ['public/**', 'storage/**', 'target/**', 'docs/**', 'agent_docs/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**', 'assets/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        solid(),
        tailwindcss(),
    ]),
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));

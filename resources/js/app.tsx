import '../css/app.css';
import { render } from 'solid-js/web';
import { RootApp } from './RootApp';

function mount() {
    const root = document.getElementById('app');
    if (root) {
        render(() => <RootApp />, root);
    }
}

if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mount, { once: true });
} else {
    mount();
}

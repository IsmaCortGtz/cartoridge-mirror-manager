import '../css/app.css';
import { render } from 'solid-js/web';
import { RootApp } from './RootApp';

const root = document.getElementById('app');

if (root) {
    render(() => <RootApp />, root);
}

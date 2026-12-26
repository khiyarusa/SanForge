import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

// The Tauri desktop shell runs the same Rust HTTP bridge on a random local
// port and injects its base URL before page scripts run. Browser/headless mode
// leaves this empty and uses same-origin relative /api URLs.
const apiBase = (window as Window & { __SANFORGE_API_BASE__?: string }).__SANFORGE_API_BASE__ ?? '';
if (apiBase) {
  const nativeFetch = window.fetch.bind(window);
  window.fetch = (input: RequestInfo | URL, init?: RequestInit) => {
    if (typeof input === 'string' && input.startsWith('/api/')) {
      return nativeFetch(`${apiBase}${input}`, init);
    }
    return nativeFetch(input, init);
  };
}

const app = mount(App, { target: document.getElementById('app')! });
export default app;

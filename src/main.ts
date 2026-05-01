
import App from './App.svelte';
import '@/styles/bulma.scss';

import { setupI18n, setLocaleSafe } from '@/lib/stores/i18n';
import { Logging, isTauri } from '@/lib/api/tauri';


(window as any).__setLocale = setLocaleSafe;

const html = document.documentElement;
if ((window as any).__TAURI_INTERNALS__ || (window as any).__TAURI__) {
  html.classList.add('is-tauri');
}

window.addEventListener('error', (e) => {
  console.error('[Nodus] Uncaught error:', e.message);
  if (isTauri()) {
    void Logging.emit('error', 'UI error', {
      message: e.message,
      filename: e.filename,
      lineno: e.lineno,
      colno: e.colno,
      stack: (e as any).error?.stack
    });
  }
});

window.addEventListener('unhandledrejection', (e) => {
  console.error('[Nodus] Unhandled rejection:', (e as any).reason);
  if (isTauri()) {
    const reason = ((e as any).reason instanceof Error)
      ? (e as any).reason
      : new Error(String((e as any).reason));
    void Logging.emit('error', 'Unhandled promise rejection', {
      message: reason.message,
      stack: reason.stack
    });
  }
});

let app: App;

async function bootstrap() {
  try {
    await setupI18n();
  } catch (e) {
    console.warn('[Nodus] i18n setup failed, continuing anyway:', e);
  }

  app = new App({
    target: document.getElementById('app')!
  });
}

void bootstrap();

export default app!;

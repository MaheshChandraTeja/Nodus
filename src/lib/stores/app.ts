import { writable, type Writable } from 'svelte/store';

export type Theme = 'dark' | 'light' | 'system';

export interface AppState {
  theme: Theme;
  locale: string;
  sidebarOpen: boolean;
  online: boolean;
  appVersion: string;
  selectedJobId: string | null;
}

const STORAGE_KEY = 'nodus.app.v1';

function readStorage<T>(key: string): T | null {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) as T : null;
  } catch {
    return null;
  }
}

function writeStorage<T>(key: string, value: T): void {
  try { localStorage.setItem(key, JSON.stringify(value)); } catch {}
}

function applyTheme(theme: Theme) {
  const html = document.documentElement;
  const preferDark = window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? true;
  const dark = theme === 'dark' || (theme === 'system' && preferDark);
  html.classList.toggle('theme-dark', dark);
}

const initial: AppState = (() => {
  const saved = readStorage<AppState>(STORAGE_KEY);
  const state: AppState = {
    theme: saved?.theme ?? 'dark',
    locale: saved?.locale ?? 'en',
    sidebarOpen: saved?.sidebarOpen ?? true,
    online: navigator.onLine,
    appVersion: import.meta.env?.VITE_APP_VERSION ?? '0.1.0',
    selectedJobId: saved?.selectedJobId ?? null
  };
  
  if (typeof window !== 'undefined') applyTheme(state.theme);
  return state;
})();

function createAppStore() {
  const { subscribe, set, update }: Writable<AppState> = writable(initial);

  
  const persist = (updater: (s: AppState) => AppState) => {
    update((s) => {
      const next = updater(s);
      writeStorage(STORAGE_KEY, next);
      return next;
    });
  };

  
  if (typeof window !== 'undefined') {
    window.addEventListener('online', () => persist((s) => ({ ...s, online: true })));
    window.addEventListener('offline', () => persist((s) => ({ ...s, online: false })));
  }

  return {
    subscribe,
    reset: () => set(initial),

    setTheme: (theme: Theme) =>
      persist((s) => {
        applyTheme(theme);
        return { ...s, theme };
      }),

    setLocale: (locale: string) =>
      persist((s) => ({ ...s, locale })),

    setSidebarOpen: (sidebarOpen: boolean) =>
      persist((s) => ({ ...s, sidebarOpen })),

    selectJob: (jobId: string | null) =>
      persist((s) => ({ ...s, selectedJobId: jobId })),
  };
}

export const app = createAppStore();


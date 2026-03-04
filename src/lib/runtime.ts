import { detectTauri } from './tauri-env';

export const runtime = (async () => {
  const isTauri = await detectTauri();

  if (isTauri) {
    try {
      const [{ invoke }, dialog, fs, os] = await Promise.all([
        import('@tauri-apps/api/core'),
        import('@tauri-apps/plugin-dialog'),
        import('@tauri-apps/plugin-fs'),
        import('@tauri-apps/plugin-os'),
      ]);
      return { isTauri, invoke, dialog, fs, os };
    } catch (e) {
      console.warn('[runtime] Tauri detected, but plugin imports failed:', e);
      return {
        isTauri,
        invoke: async (..._a: any[]) => { throw new Error('Tauri detected, but plugins not loaded'); },
        dialog: {}, fs: {}, os: {}
      };
    }
  }

  console.warn('[runtime] Web mock path engaged');
  return {
    isTauri: false,
    invoke: async () => { throw new Error('Not in Tauri'); },
    dialog: { open: async () => { throw new Error('Not in Tauri'); } },
    fs: { readTextFile: async () => { throw new Error('Not in Tauri'); } },
    os: { platform: async () => 'web' },
  };
})();

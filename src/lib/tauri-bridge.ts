export async function getTauri() {
  const tauriLike = {
    invoke: async (_cmd: string, _args?: any) => {
      throw new Error('Tauri runtime not detected. Running in web mock mode.');
    },
    dialog: {
      open: async () => { throw new Error('dialog.open not available on web'); },
      message: async (m: string) => { console.log('[mock dialog]', m); },
    },
    fs: {
      readTextFile: async () => { throw new Error('fs.readTextFile not available on web'); },
      writeTextFile: async () => { throw new Error('fs.writeTextFile not available on web'); },
    },
    os: { platform: async () => 'web' },
  };

  try {
    const [{ invoke }, dialog, fs, os] = await Promise.all([
        import('@tauri-apps/api/core'),
        import('@tauri-apps/plugin-dialog'),
        import('@tauri-apps/plugin-fs'),
        import('@tauri-apps/plugin-os'),
    ]);
    return { invoke, dialog, fs, os };
  } catch {
    return tauriLike;
  }
}

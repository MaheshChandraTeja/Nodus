export async function detectTauri(): Promise<boolean> {
  if ('__TAURI_INTERNALS__' in window) return true;

  try {
    const { getVersion } = await import('@tauri-apps/api/app');
    await getVersion();
    return true;
  } catch (e) {
    console.warn('[detectTauri] probe failed:', e);
    return false;
  }
}

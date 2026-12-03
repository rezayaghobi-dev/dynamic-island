import { convertFileSrc } from '@tauri-apps/api/core';
import { appConfigDir } from '@tauri-apps/api/path';

/**
 * A private picture the user keeps in the app config directory. It is never
 * bundled and never committed, so the asset protocol scope in tauri.conf.json
 * covers `$APPCONFIG/*.png`.
 */
const SECRET_FILE = 'secret.png';

let cached: Promise<string | null> | null = null;

function probe(url: string): Promise<string | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve(url);
    img.onerror = () => resolve(null);
    img.src = url;
  });
}

async function resolveSecretUrl(): Promise<string | null> {
  try {
    const dir = await appConfigDir();
    const base = dir.endsWith('/') ? dir : `${dir}/`;
    return await probe(convertFileSrc(`${base}${SECRET_FILE}`));
  } catch {
    return null;
  }
}

/** Resolves once and stays cached for the session. */
export function loadSecretRevealUrl(): Promise<string | null> {
  if (!cached) cached = resolveSecretUrl();
  return cached;
}

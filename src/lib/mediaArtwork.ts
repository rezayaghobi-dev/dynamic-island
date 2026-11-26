import { convertFileSrc } from '@tauri-apps/api/core';

/**
 * MPRIS players publish local artwork as file:// URLs (Harmonoid uses
 * ~/.Harmonoid/Covers). A webview cannot load those directly, so hand local
 * paths to Tauri's asset protocol and leave remote/data URLs untouched.
 */
export function resolveArtworkUrl(raw?: string | null): string | undefined {
  if (!raw) return undefined;
  const value = raw.trim();
  if (!value) return undefined;

  if (/^(https?:|data:|asset:)/i.test(value)) {
    return value;
  }

  let path = value;
  if (value.startsWith('file://')) {
    path = value.slice('file://'.length);
    if (path.startsWith('localhost/')) {
      path = path.slice('localhost'.length);
    }
    try {
      path = decodeURIComponent(path);
    } catch {
      // Keep the raw path if it contains malformed escapes.
    }
  } else if (!value.startsWith('/')) {
    return value;
  }

  try {
    return convertFileSrc(path);
  } catch {
    return value;
  }
}

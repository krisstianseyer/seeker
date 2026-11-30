import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { openUrl as openExternal } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { previewSnapshot } from "./schedule";
import { SETTINGS_STORAGE_KEY, type Settings, type Snapshot, type UpdateInfo } from "./types";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function getSnapshot(): Promise<Snapshot> {
  if (!isTauri) return previewSnapshot();
  return invoke<Snapshot>("get_snapshot");
}

export async function saveSettings(settings: Settings): Promise<Settings> {
  if (!isTauri) {
    localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(settings));
    return settings;
  }
  return invoke<Settings>("save_settings", { settings });
}

export async function listenSnapshot(handler: (snapshot: Snapshot) => void): Promise<() => void> {
  if (!isTauri) return () => {};
  return listen<Snapshot>("seeker://snapshot", (event) => handler(event.payload));
}

export function refreshPreview(): Snapshot | null {
  return isTauri ? null : previewSnapshot();
}

export async function applyZoom(zoom: number): Promise<void> {
  if (isTauri) {
    try {
      await getCurrentWebview().setZoom(zoom);
    } catch {
      /* keep the previous zoom */
    }
    return;
  }
  document.documentElement.style.zoom = String(zoom);
}

export async function setWindowFocused(focused: boolean): Promise<void> {
  if (!isTauri) return;
  try {
    await invoke("set_window_focused", { focused });
  } catch {
    /* notifications fall back to always-on */
  }
}

export async function shouldStartHidden(): Promise<boolean> {
  if (!isTauri) return false;
  try {
    return await invoke<boolean>("should_start_hidden");
  } catch {
    return false;
  }
}

export async function openUrl(url: string): Promise<void> {
  if (isTauri) {
    await openExternal(url);
    return;
  }
  window.open(url, "_blank", "noopener,noreferrer");
}

let pendingUpdate: Update | null = null;

export async function checkForUpdate(): Promise<UpdateInfo | null> {
  if (!isTauri) return null;
  const update = await check();
  pendingUpdate = update;
  if (!update) return null;
  return { version: update.version, notes: update.body ?? null, date: update.date ?? null };
}

export async function installUpdate(onProgress?: (percent: number | null) => void): Promise<void> {
  if (!pendingUpdate) return;
  let total = 0;
  let downloaded = 0;
  await pendingUpdate.downloadAndInstall((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? 0;
      onProgress?.(total ? 0 : null);
      return;
    }
    if (event.event === "Progress") {
      downloaded += event.data.chunkLength;
      onProgress?.(total ? Math.min(100, Math.round((downloaded / total) * 100)) : null);
      return;
    }
    onProgress?.(100);
  });
  await relaunch();
}

export function restartApp(): void {
  if (isTauri) void relaunch();
}

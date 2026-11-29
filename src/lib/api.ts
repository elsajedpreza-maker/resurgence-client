import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  name: string;
  version: string;
  minecraft: string;
  javaMajor: number;
}

const fallback: AppInfo = {
  name: "Resurgence Client",
  version: "0.1.0",
  minecraft: "1.21.11",
  javaMajor: 21,
};

/** Falls back to defaults when running in a plain browser (npm run dev). */
export async function getAppInfo(): Promise<AppInfo> {
  try {
    return await invoke<AppInfo>("app_info");
  } catch {
    return fallback;
  }
}

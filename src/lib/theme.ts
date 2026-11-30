import { useSyncExternalStore } from "react";

export type ThemeChoice = "light" | "dark" | "system";
export type Accent = "ember" | "blue" | "green" | "violet";
export const THEMES: readonly ThemeChoice[] = ["light", "dark", "system"];
export const ACCENTS: readonly Accent[] = ["ember", "blue", "green", "violet"];

const KEY_THEME = "resurgence.theme";
const KEY_ACCENT = "resurgence.accent";

function read<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    return allowed.includes(v as T) ? (v as T) : fallback;
  } catch {
    return fallback;
  }
}

function write(key: string, value: string) {
  try { localStorage.setItem(key, value); } catch { /* storage unavailable */ }
}

export function resolveTheme(choice: ThemeChoice): "light" | "dark" {
  if (choice !== "system") return choice;
  return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

let state = {
  choice: read<ThemeChoice>(KEY_THEME, THEMES, "dark"),
  accent: read<Accent>(KEY_ACCENT, ACCENTS, "ember"),
};
const subscribers = new Set<() => void>();

function apply() {
  const root = document.documentElement;
  root.dataset.theme = resolveTheme(state.choice);
  root.dataset.accent = state.accent;
}

function emit() {
  state = { ...state }; // new snapshot so React re-renders
  subscribers.forEach((f) => f());
}

/** Call once before the first render, so there is no flash of the wrong theme. */
export function initTheme() {
  apply();
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    if (state.choice === "system") { apply(); emit(); }
  });
}

export function setChoice(choice: ThemeChoice) {
  state = { ...state, choice };
  write(KEY_THEME, choice);
  apply();
  emit();
}

export function setAccent(accent: Accent) {
  state = { ...state, accent };
  write(KEY_ACCENT, accent);
  apply();
  emit();
}

function subscribe(f: () => void) {
  subscribers.add(f);
  return () => { subscribers.delete(f); };
}

export function useTheme() {
  const s = useSyncExternalStore(subscribe, () => state);
  return { ...s, resolved: resolveTheme(s.choice), setChoice, setAccent };
}

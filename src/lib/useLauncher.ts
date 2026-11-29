import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Phase = "idle" | "preparing" | "running" | "error";
export interface Progress { stage: string; done: number; total: number }

/** Lives in App so the launch state survives switching pages. */
export function useLauncher() {
  const [phase, setPhase] = useState<Phase>("idle");
  const [progress, setProgress] = useState<Progress | null>(null);
  const [message, setMessage] = useState("");

  useEffect(() => {
    const noop = () => {};
    const a = listen<Progress>("launch-progress", (e) => setProgress(e.payload)).catch(() => noop);
    const b = listen<number | null>("game-exited", (e) => {
      const code = e.payload;
      if (code === null || code === 0) {
        setPhase("idle");
      } else {
        setPhase("error");
        setMessage(`The game closed unexpectedly (code ${code}). Details are in the launch log.`);
      }
      setProgress(null);
    }).catch(() => noop);
    return () => { a.then((f) => f()); b.then((f) => f()); };
  }, []);

  const play = useCallback(async () => {
    setPhase("preparing");
    setMessage("");
    try {
      await invoke("launch_game");
      setPhase("running");
    } catch (e) {
      setPhase("error");
      setMessage(String(e));
    }
    setProgress(null);
  }, []);

  return { phase, progress, message, play };
}

export type Launcher = ReturnType<typeof useLauncher>;

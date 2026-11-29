import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Perf {
  launcherMb: number;
  gameRunning: boolean;
  gameMb: number | null;
  gameCpu: number | null;
  gameSecs: number | null;
  totalMb: number;
}

const fmtMb = (mb: number) => (mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${Math.round(mb)} MB`);
const fmtTime = (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;

export default function Performance() {
  const [p, setP] = useState<Perf | null>(null);

  // Sampled only while this page is open, so the launcher stays light in the background.
  useEffect(() => {
    let alive = true;
    const tick = async () => {
      try {
        const r = await invoke<Perf>("get_performance");
        if (alive) setP(r);
      } catch { /* browser preview */ }
    };
    tick();
    const t = setInterval(tick, 1000);
    return () => { alive = false; clearInterval(t); };
  }, []);

  const gamePct = p && p.gameMb !== null && p.totalMb > 0 ? Math.min(100, (p.gameMb / p.totalMb) * 100) : 0;

  return (
    <div className="page wide">
      <header>
        <h1>Performance</h1>
        <p className="muted">Memory and processor use, refreshed every second while this page is open.</p>
      </header>

      <div className="perf-grid">
        <section className="panel stat">
          <span className="muted small">Launcher</span>
          <b>{p ? fmtMb(p.launcherMb) : "…"}</b>
          <span className="muted small">memory, including its window</span>
        </section>
        <section className="panel stat">
          <span className="muted small">Game</span>
          <b>{p?.gameRunning && p.gameMb !== null ? fmtMb(p.gameMb) : "Not running"}</b>
          <span className="muted small">
            {p?.gameRunning && p.gameCpu !== null && p.gameSecs !== null
              ? `${p.gameCpu.toFixed(0)}% processor · running ${fmtTime(p.gameSecs)}`
              : "Press Play to see live numbers"}
          </span>
        </section>
        <section className="panel stat">
          <span className="muted small">Computer memory</span>
          <b>{p ? fmtMb(p.totalMb) : "…"}</b>
          <span className="muted small">installed in total</span>
        </section>
      </div>

      {p?.gameRunning && (
        <section className="panel stack">
          <h2>Game memory vs your computer</h2>
          <div className="bar" role="progressbar" aria-valuenow={Math.round(gamePct)}>
            <div className="bar-fill" style={{ width: `${gamePct}%` }} />
          </div>
        </section>
      )}

      <p className="muted small">
        Frames per second can only be measured from inside the game, so FPS needs a small companion mod. That comes later.
      </p>
    </div>
  );
}

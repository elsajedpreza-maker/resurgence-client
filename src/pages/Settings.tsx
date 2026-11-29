import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import GameOptions from "../components/GameOptions";
import LaunchForm, { LaunchSettings, factorySettings } from "../components/LaunchForm";

type Note = { kind: "ok" | "error"; text: string } | null;

function LauncherDefaults() {
  const [d, setD] = useState<LaunchSettings>(factorySettings);
  const [saved, setSaved] = useState<LaunchSettings>(factorySettings);
  const [note, setNote] = useState<Note>(null);

  useEffect(() => {
    invoke<LaunchSettings>("get_defaults").then((x) => { setD(x); setSaved(x); }).catch(() => {});
  }, []);

  const dirty = JSON.stringify(d) !== JSON.stringify(saved);

  async function save(values: LaunchSettings) {
    setNote(null);
    try {
      await invoke("set_defaults", { values });
      const fresh = await invoke<LaunchSettings>("get_defaults");
      setD(fresh);
      setSaved(fresh);
      setNote({ kind: "ok", text: "Saved. New instances start with these settings." });
    } catch (e) {
      setNote({ kind: "error", text: String(e) });
    }
  }

  return (
    <>
      {note && <p className={note.kind === "error" ? "error" : "ok"}>{note.text}</p>}
      <LaunchForm value={d} onChange={setD} />
      <div className="row-between" style={{ justifyContent: "flex-start", gap: 12 }}>
        <button className="small-btn" disabled={!dirty} onClick={() => save(d)}>Save</button>
        <button className="small-btn" onClick={() => { setD(factorySettings); save(factorySettings); }}>Reset to defaults</button>
      </div>
    </>
  );
}

export default function Settings() {
  const [tab, setTab] = useState<"launcher" | "game">("launcher");
  return (
    <div className="page wide">
      <header>
        <h1>Settings</h1>
        <p className="muted">
          Defaults for every new instance: how the launcher runs the game, and the options the game starts with. Each instance can be changed on its own later.
        </p>
      </header>
      <div className="seg" role="tablist" style={{ justifySelf: "start" }}>
        <button className={tab === "launcher" ? "on" : ""} onClick={() => setTab("launcher")}>Launcher</button>
        <button className={tab === "game" ? "on" : ""} onClick={() => setTab("game")}>In-game</button>
      </div>
      {tab === "launcher" ? <LauncherDefaults /> : <GameOptions />}
    </div>
  );
}

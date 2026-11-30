import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import GameOptions from "../components/GameOptions";
import LaunchForm, { LaunchSettings, factorySettings } from "../components/LaunchForm";
import { Group, Row } from "../components/ui";
import { ACCENTS, THEMES, useTheme } from "../lib/theme";

type Note = { kind: "ok" | "error"; text: string } | null;

function Appearance() {
  const { choice, accent, setChoice, setAccent } = useTheme();
  return (
    <>
      <Group title="Theme">
        <Row label="Appearance" hint="Light, dark, or follow your system. You can also switch from the top right corner.">
          <div className="seg" role="group" aria-label="Theme">
            {THEMES.map((t) => (
              <button key={t} className={choice === t ? "on" : ""} onClick={() => setChoice(t)}>
                {t === "system" ? "System" : t === "light" ? "Light" : "Dark"}
              </button>
            ))}
          </div>
        </Row>
      </Group>
      <Group title="Accent color">
        <Row label="Accent" hint="Used for switches, highlights and the Play button.">
          <div className="swatches" role="group" aria-label="Accent color">
            {ACCENTS.map((a) => (
              <button key={a} className={accent === a ? "swatch on" : "swatch"} data-swatch={a} aria-label={a} aria-pressed={accent === a} onClick={() => setAccent(a)} />
            ))}
          </div>
        </Row>
      </Group>
    </>
  );
}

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
      <div className="actions">
        <button className="small-btn primary" disabled={!dirty} onClick={() => save(d)}>Save</button>
        <button className="small-btn" onClick={() => { setD(factorySettings); save(factorySettings); }}>Reset to defaults</button>
      </div>
    </>
  );
}

export default function Settings() {
  const [tab, setTab] = useState<"appearance" | "launcher" | "game">("appearance");
  return (
    <div className="page wide">
      <header>
        <h1>Settings</h1>
        <p className="muted">
          Appearance, and the defaults every new instance starts from. Each instance can be changed on its own later.
        </p>
      </header>
      <div className="seg" role="tablist" style={{ justifySelf: "start" }}>
        <button className={tab === "appearance" ? "on" : ""} onClick={() => setTab("appearance")}>Appearance</button>
        <button className={tab === "launcher" ? "on" : ""} onClick={() => setTab("launcher")}>Launcher</button>
        <button className={tab === "game" ? "on" : ""} onClick={() => setTab("game")}>In-game</button>
      </div>
      {tab === "appearance" ? <Appearance /> : tab === "launcher" ? <LauncherDefaults /> : <GameOptions />}
    </div>
  );
}

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export interface LaunchSettings {
  ramMb: number;
  javaPath: string;
  jvmArgs: string;
  width: number | null;
  height: number | null;
  fullscreen: boolean;
  gameArgs: string;
}

export const factorySettings: LaunchSettings = {
  ramMb: 4096, javaPath: "", jvmArgs: "", width: null, height: null, fullscreen: false, gameArgs: "",
};

interface JavaInfo { path: string; major: number }

/** The launch settings fields, shared by the launcher defaults and each instance. */
export default function LaunchForm({ value, onChange }: { value: LaunchSettings; onChange: (v: LaunchSettings) => void }) {
  const [java, setJava] = useState<JavaInfo | null | undefined>(undefined);
  useEffect(() => {
    invoke<JavaInfo | null>("detect_java").then(setJava).catch(() => setJava(null));
  }, []);

  const set = <K extends keyof LaunchSettings>(k: K, v: LaunchSettings[K]) => onChange({ ...value, [k]: v });
  const num = (v: string) => (v === "" ? null : Number(v));

  return (
    <>
      <section className="panel stack">
        <h2>Java</h2>
        <div className="field">
          <label htmlFor="java">Java executable</label>
          <div className="searchbox">
            <input id="java" value={value.javaPath} onChange={(e) => set("javaPath", e.target.value)} placeholder="Automatic" />
          </div>
          <p className="muted small">
            {java === undefined ? "Looking for Java…"
              : java === null ? "No Java 21 or newer found. Install Java 21, or paste the full path to java.exe."
              : `Automatic uses Java ${java.major}${java.path === "java" ? " from your system" : ` (${java.path})`}.`}
          </p>
        </div>
      </section>

      <section className="panel stack">
        <h2>Memory</h2>
        <div className="field">
          <label htmlFor="ram">Memory for the game: <strong>{(value.ramMb / 1024).toFixed(1)} GB</strong></label>
          <input id="ram" type="range" min={1024} max={16384} step={256} value={value.ramMb} onChange={(e) => set("ramMb", Number(e.target.value))} />
          <p className="muted small">Vanilla runs well on 2 GB. With mods, 4–6 GB is usually plenty. Never give the game more than about half your computer's memory.</p>
        </div>
      </section>

      <section className="panel stack">
        <h2>Window</h2>
        <div className="row-between" style={{ justifyContent: "flex-start", gap: 16 }}>
          <div className="field">
            <label htmlFor="w">Width</label>
            <div className="searchbox"><input id="w" className="num" type="number" min={320} value={value.width ?? ""} onChange={(e) => set("width", num(e.target.value))} placeholder="Auto" /></div>
          </div>
          <div className="field">
            <label htmlFor="h">Height</label>
            <div className="searchbox"><input id="h" className="num" type="number" min={320} value={value.height ?? ""} onChange={(e) => set("height", num(e.target.value))} placeholder="Auto" /></div>
          </div>
          <div className="field">
            <label>Fullscreen</label>
            <button className={value.fullscreen ? "switch on" : "switch"} role="switch" aria-checked={value.fullscreen} aria-label="Fullscreen" onClick={() => set("fullscreen", !value.fullscreen)} />
          </div>
        </div>
        <p className="muted small">Set both width and height to use a custom size. Fullscreen overrides them.</p>
      </section>

      <section className="panel stack">
        <h2>Advanced</h2>
        <div className="field">
          <label htmlFor="jvm">JVM arguments</label>
          <div className="searchbox"><input id="jvm" value={value.jvmArgs} onChange={(e) => set("jvmArgs", e.target.value)} placeholder="-XX:+UseG1GC" /></div>
        </div>
        <div className="field">
          <label htmlFor="args">Launch arguments</label>
          <div className="searchbox"><input id="args" value={value.gameArgs} onChange={(e) => set("gameArgs", e.target.value)} placeholder="--quickPlayMultiplayer example.com" /></div>
        </div>
        <p className="muted small">Separate arguments with spaces. Only change these if you know what they do.</p>
      </section>
    </>
  );
}

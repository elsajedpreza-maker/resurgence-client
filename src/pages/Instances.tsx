import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Copy, FileUp, Plus, SlidersHorizontal, Trash2, Upload } from "lucide-react";
import LaunchForm, { LaunchSettings } from "../components/LaunchForm";

interface Info { id: string; name: string; loader: string; customSettings: boolean; active: boolean; mods: number }
interface Cfg { name: string; loader: string; settings: LaunchSettings | null }
type Note = { kind: "ok" | "error"; text: string } | null;

export default function Instances({ onChange }: { onChange: () => void }) {
  const [list, setList] = useState<Info[]>([]);
  const [open, setOpen] = useState<string | null>(null);
  const [cfg, setCfg] = useState<Cfg | null>(null);
  const [draft, setDraft] = useState<LaunchSettings | null>(null);
  const [nameDraft, setNameDraft] = useState("");
  const [newName, setNewName] = useState("");
  const [newLoader, setNewLoader] = useState("vanilla");
  const [confirmDel, setConfirmDel] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const [dragging, setDragging] = useState(false);

  const refresh = useCallback(async () => {
    try { setList(await invoke<Info[]>("list_instances")); } catch { /* browser preview */ }
    onChange();
  }, [onChange]);

  useEffect(() => { refresh(); }, [refresh]);

  const act = useCallback(async <T,>(fn: () => Promise<T>, ok?: (r: T) => string) => {
    setNote(null);
    try {
      const r = await fn();
      if (ok) setNote({ kind: "ok", text: ok(r) });
      return r;
    } catch (e) {
      setNote({ kind: "error", text: String(e) });
    } finally {
      refresh();
    }
  }, [refresh]);

  async function toggleOpen(id: string) {
    if (open === id) { setOpen(null); return; }
    try {
      const c = await invoke<Cfg>("get_instance_config", { id });
      setCfg(c);
      setDraft(c.settings);
      setNameDraft(c.name);
      setOpen(id);
      setConfirmDel(null);
    } catch (e) { setNote({ kind: "error", text: String(e) }); }
  }

  // Drop an exported instance (.zip) anywhere on the window to import it.
  useEffect(() => {
    let un: (() => void) | undefined;
    let dead = false;
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const p = e.payload;
        if (p.type === "enter" || p.type === "over") setDragging(true);
        else if (p.type === "leave") setDragging(false);
        else if (p.type === "drop") {
          setDragging(false);
          const zip = p.paths.find((x) => x.toLowerCase().endsWith(".zip"));
          if (!zip) { setNote({ kind: "error", text: "Drop a .zip exported from Resurgence." }); return; }
          act(() => invoke<string>("import_instance", { path: zip }), () => "Instance imported.");
        }
      })
      .then((f) => { if (dead) f(); else un = f; })
      .catch(() => {});
    return () => { dead = true; un?.(); };
  }, [act]);

  async function useCustom() {
    const defaults = await invoke<LaunchSettings>("get_defaults").catch(() => null);
    if (defaults) setDraft(defaults);
  }

  return (
    <div className="page wide">
      <header>
        <h1>Instances</h1>
        <p className="muted">Each instance has its own mods, worlds and settings. New instances start from your defaults in Settings.</p>
      </header>

      {note && <p className={note.kind === "error" ? "error" : "ok"}>{note.text}</p>}

      <section className="panel stack">
        <h2>New instance</h2>
        <div className="row-between" style={{ justifyContent: "flex-start", gap: 12 }}>
          <form className="searchbox grow" onSubmit={(e) => e.preventDefault()}>
            <input value={newName} onChange={(e) => setNewName(e.target.value)} placeholder="Name" maxLength={40} />
          </form>
          <div className="seg" role="group" aria-label="Loader">
            <button className={newLoader === "vanilla" ? "on" : ""} onClick={() => setNewLoader("vanilla")}>Vanilla</button>
            <button className={newLoader === "fabric" ? "on" : ""} onClick={() => setNewLoader("fabric")}>Fabric</button>
          </div>
          <button className="small-btn" disabled={!newName.trim()} onClick={async () => {
            const id = await act(() => invoke<string>("create_instance", { name: newName, loader: newLoader }), () => "Instance created.");
            if (id) setNewName("");
          }}>
            <Plus size={14} /> Create
          </button>
        </div>
      </section>

      <ul className="list">
        {list.map((i) => (
          <li key={i.id}>
            <div className="item">
              <div className="grow">
                <strong>{i.name}</strong>
                <span className="tag">{i.loader === "fabric" ? "Fabric" : "Vanilla"}</span>
                {i.active && <span className="badge">Active</span>}
                <p className="muted small">{i.mods} mod{i.mods === 1 ? "" : "s"} · {i.customSettings ? "own settings" : "launcher defaults"}</p>
              </div>
              {!i.active && <button className="small-btn" onClick={() => act(() => invoke("set_active_instance", { id: i.id }))}>Use</button>}
              <button className="icon-btn" aria-label={`Edit ${i.name}`} onClick={() => toggleOpen(i.id)}><SlidersHorizontal size={16} /></button>
              <button className="icon-btn" aria-label={`Duplicate ${i.name}`} onClick={() => act(() => invoke<string>("duplicate_instance", { id: i.id }), () => "Instance duplicated.")}><Copy size={16} /></button>
              <button className="icon-btn" aria-label={`Export ${i.name}`} onClick={() => act(() => invoke<string>("export_instance", { id: i.id }), (p) => `Exported to ${p}`)}><Upload size={16} /></button>
              {confirmDel === i.id ? (
                <button className="small-btn" onClick={async () => { setConfirmDel(null); if (open === i.id) setOpen(null); await act(() => invoke("delete_instance", { id: i.id }), () => "Instance deleted."); }}>
                  Confirm delete
                </button>
              ) : (
                <button className="icon-btn" aria-label={`Delete ${i.name}`} onClick={() => setConfirmDel(i.id)}><Trash2 size={16} /></button>
              )}
            </div>

            {open === i.id && cfg && (
              <div className="inst-detail">
                <div className="row-between" style={{ justifyContent: "flex-start", gap: 12 }}>
                  <form className="searchbox grow" onSubmit={(e) => { e.preventDefault(); act(() => invoke("rename_instance", { id: i.id, name: nameDraft }), () => "Renamed."); }}>
                    <input value={nameDraft} onChange={(e) => setNameDraft(e.target.value)} maxLength={40} aria-label="Instance name" />
                    <button className="small-btn" type="submit" disabled={!nameDraft.trim() || nameDraft === i.name}>Rename</button>
                  </form>
                  <div className="seg" role="group" aria-label="Loader">
                    {["vanilla", "fabric"].map((l) => (
                      <button key={l} className={i.loader === l ? "on" : ""} onClick={() => act(() => invoke("set_instance_loader", { id: i.id, loader: l }))}>
                        {l === "fabric" ? "Fabric" : "Vanilla"}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="seg" role="group" aria-label="Launch settings" style={{ justifySelf: "start" }}>
                  <button className={draft === null ? "on" : ""} onClick={async () => { setDraft(null); await act(() => invoke("set_instance_settings", { id: i.id, values: null }), () => "This instance follows the launcher defaults."); }}>
                    Launcher defaults
                  </button>
                  <button className={draft !== null ? "on" : ""} onClick={useCustom}>Own settings</button>
                </div>

                {draft !== null && (
                  <>
                    <LaunchForm value={draft} onChange={setDraft} />
                    <div>
                      <button className="small-btn" onClick={() => act(() => invoke("set_instance_settings", { id: i.id, values: draft }), () => "Settings saved.")}>
                        Save settings
                      </button>
                    </div>
                  </>
                )}
              </div>
            )}
          </li>
        ))}
      </ul>

      <p className="muted small">Export saves a .zip to your Desktop. Drop one onto this window to import it. Only import files from people you trust: mods inside can run code.</p>

      {dragging && <div className="drop-overlay"><FileUp size={32} /> Drop an exported instance (.zip)</div>}
    </div>
  );
}

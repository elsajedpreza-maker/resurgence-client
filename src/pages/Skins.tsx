import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { FileUp, Trash2, Upload } from "lucide-react";
import SkinPreview from "../components/SkinPreview";

interface Skin { id: string; name: string; variant: "classic" | "slim"; dataUrl: string }
interface SkinList { skins: Skin[]; selected: string | null }
type Note = { kind: "ok" | "error"; text: string } | null;

function toBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result).split(",")[1] ?? "");
    r.onerror = () => reject(new Error("Could not read the file"));
    r.readAsDataURL(file);
  });
}

export default function Skins() {
  const [list, setList] = useState<SkinList>({ skins: [], selected: null });
  const [signedIn, setSignedIn] = useState(false);
  const [username, setUsername] = useState("");
  const [note, setNote] = useState<Note>(null);
  const [busy, setBusy] = useState(false);
  const [dragging, setDragging] = useState(false);

  const refresh = useCallback(async () => {
    try { setList(await invoke<SkinList>("list_skins")); } catch { /* browser preview */ }
  }, []);

  const run = useCallback(async (fn: () => Promise<unknown>, ok?: string) => {
    setBusy(true);
    setNote(null);
    try {
      await fn();
      if (ok) setNote({ kind: "ok", text: ok });
    } catch (e) {
      setNote({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
      refresh();
    }
  }, [refresh]);

  useEffect(() => {
    refresh();
    invoke<{ active: string | null }>("list_accounts").then((a) => setSignedIn(a.active !== null)).catch(() => {});
  }, [refresh]);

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
          const pngs = p.paths.filter((x) => x.toLowerCase().endsWith(".png"));
          if (pngs.length === 0) { setNote({ kind: "error", text: "Only .png skin files can be dropped here." }); return; }
          run(async () => { for (const path of pngs) await invoke("add_skin_path", { path }); }, "Skin added.");
        }
      })
      .then((f) => { if (dead) f(); else un = f; })
      .catch(() => {});
    return () => { dead = true; un?.(); };
  }, [run]);

  async function onFiles(files: FileList | null) {
    if (!files) return;
    const picked = Array.from(files);
    run(async () => {
      for (const f of picked) {
        await invoke("add_skin_data", { name: f.name.replace(/\.png$/i, ""), data: await toBase64(f) });
      }
    }, "Skin added.");
  }

  const selected = list.skins.find((s) => s.id === list.selected) ?? null;

  return (
    <div className="page wide">
      <header>
        <h1>Skins</h1>
        <p className="muted">Collect skins, preview them, and apply one to your account.</p>
      </header>

      <div className="row-between">
        <label className="small-btn">
          <Upload size={14} /> Add .png
          <input type="file" accept="image/png" multiple hidden onChange={(e) => { onFiles(e.target.files); e.target.value = ""; }} />
        </label>
        <form className="searchbox" onSubmit={(e) => { e.preventDefault(); if (username.trim()) run(() => invoke("add_skin_username", { name: username }), "Skin added."); setUsername(""); }}>
          <input value={username} onChange={(e) => setUsername(e.target.value)} placeholder="Copy a player's skin by name" />
          <button className="small-btn" type="submit" disabled={busy}>Add</button>
        </form>
      </div>

      {note && <p className={note.kind === "error" ? "error" : "ok"}>{note.text}</p>}

      {list.skins.length === 0 ? (
        <section className="panel"><p className="muted">No skins yet. Add a .png, drop one into this window, or copy a player's skin by name.</p></section>
      ) : (
        <div className="skins-layout">
          <ul className="skin-grid">
            {list.skins.map((s) => (
              <li key={s.id}>
                <button className={s.id === list.selected ? "skin-card sel" : "skin-card"} onClick={() => run(() => invoke("select_skin", { id: s.id }))}>
                  <SkinPreview src={s.dataUrl} slim={s.variant === "slim"} scale={4} />
                  <span className="small">{s.name}</span>
                </button>
              </li>
            ))}
          </ul>

          {selected && (
            <aside className="panel stack skin-side">
              <SkinPreview src={selected.dataUrl} slim={selected.variant === "slim"} scale={9} />
              <strong>{selected.name}</strong>
              <div className="seg" role="group" aria-label="Arm model">
                <button className={selected.variant === "classic" ? "on" : ""} onClick={() => run(() => invoke("set_skin_variant", { id: selected.id, variant: "classic" }))}>Classic</button>
                <button className={selected.variant === "slim" ? "on" : ""} onClick={() => run(() => invoke("set_skin_variant", { id: selected.id, variant: "slim" }))}>Slim</button>
              </div>
              <button className="small-btn" disabled={busy || !signedIn} onClick={() => run(() => invoke("apply_skin", { id: selected.id }), "Skin applied to your account.")}>
                Apply to account
              </button>
              {!signedIn && <p className="muted small">Sign in on the Accounts page to apply skins.</p>}
              <button className="icon-btn" aria-label="Delete skin" onClick={() => run(() => invoke("remove_skin", { id: selected.id }))}>
                <Trash2 size={16} />
              </button>
            </aside>
          )}
        </div>
      )}

      {dragging && <div className="drop-overlay"><FileUp size={32} /> Drop .png skins to add them</div>}
    </div>
  );
}

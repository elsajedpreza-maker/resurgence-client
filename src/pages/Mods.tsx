import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Download, FileUp, Search, Trash2 } from "lucide-react";

interface Hit { source: string; id: string; name: string; summary: string; author: string; iconUrl?: string | null; downloads: number; url?: string | null }
interface Installed { file: string; enabled: boolean; name: string; source?: string | null }
interface Instance { loader: string }
type Note = { kind: "ok" | "error"; text: string } | null;
type Section = "mods" | "packs";

const nf = new Intl.NumberFormat("en", { notation: "compact" });

export default function Mods() {
  const [section, setSection] = useState<Section>("mods");
  const [loader, setLoader] = useState("vanilla");
  const [tab, setTab] = useState<"installed" | "browse">("installed");
  const [installed, setInstalled] = useState<Installed[]>([]);
  const [source, setSource] = useState<"modrinth" | "curseforge">("modrinth");
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Hit[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const [hasKey, setHasKey] = useState(false);
  const [keyInput, setKeyInput] = useState("");
  const [url, setUrl] = useState("");
  const [dragging, setDragging] = useState(false);
  const [searching, setSearching] = useState(false);
  const reqId = useRef(0);
  const isPack = section === "packs";

  const refresh = useCallback(async () => {
    try { setInstalled(await invoke<Installed[]>(isPack ? "list_packs" : "list_mods")); } catch { /* browser preview */ }
  }, [isPack]);

  async function run<T>(key: string, fn: () => Promise<T>, ok?: (r: T) => string) {
    setBusy(key);
    setNote(null);
    try {
      const r = await fn();
      if (ok) setNote({ kind: "ok", text: ok(r) });
      return r;
    } catch (e) {
      setNote({ kind: "error", text: String(e) });
    } finally {
      setBusy(null);
    }
  }

  useEffect(() => {
    invoke<Instance>("get_instance").then((i) => setLoader(i.loader)).catch(() => {});
    invoke<boolean>("has_curseforge_key").then(setHasKey).catch(() => {});
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  // Drag & drop: .jar files are mods, .zip files are resource packs.
  useEffect(() => {
    let un: (() => void) | undefined;
    let dead = false;
    getCurrentWebview()
      .onDragDropEvent(async (e) => {
        const p = e.payload;
        if (p.type === "enter" || p.type === "over") setDragging(true);
        else if (p.type === "leave") setDragging(false);
        else if (p.type === "drop") {
          setDragging(false);
          const jars = p.paths.filter((x) => x.toLowerCase().endsWith(".jar"));
          const zips = p.paths.filter((x) => x.toLowerCase().endsWith(".zip"));
          if (jars.length === 0 && zips.length === 0) {
            setNote({ kind: "error", text: "Drop .jar mods or .zip resource packs." });
            return;
          }
          await run("drop", async () => {
            let n = 0;
            if (jars.length) n += (await invoke<string[]>("install_from_paths", { paths: jars })).length;
            if (zips.length) n += (await invoke<string[]>("install_pack_paths", { paths: zips })).length;
            return n;
          }, (n) => `Added ${n} file${n > 1 ? "s" : ""}.`);
          refresh();
        }
      })
      .then((f) => { if (dead) f(); else un = f; })
      .catch(() => {});
    return () => { dead = true; un?.(); };
  }, [refresh]);

  // Live search: popular items when the box is empty, results as you type.
  useEffect(() => {
    if (tab !== "browse") return;
    if ((!isPack && loader === "vanilla") || (source === "curseforge" && !hasKey)) {
      setResults([]);
      return;
    }
    const id = ++reqId.current;
    const t = setTimeout(async () => {
      setSearching(true);
      try {
        const r = await invoke<Hit[]>(isPack ? "search_packs" : "search_mods", { source, query });
        if (id === reqId.current) { setResults(r); setNote(null); }
      } catch (e) {
        if (id === reqId.current) setNote({ kind: "error", text: String(e) });
      } finally {
        if (id === reqId.current) setSearching(false);
      }
    }, query.trim() ? 300 : 0);
    return () => clearTimeout(t);
  }, [tab, source, query, loader, hasKey, isPack]);

  function switchSection(s: Section) {
    setSection(s);
    setResults([]);
    setQuery("");
    setNote(null);
    setInstalled([]);
  }

  function openPage(u?: string | null) {
    if (u) invoke("open_url", { url: u }).catch((e) => setNote({ kind: "error", text: String(e) }));
  }

  async function chooseLoader(l: string) {
    await run("loader", () => invoke("set_loader", { loader: l }));
    setLoader(l);
  }

  async function install(h: Hit) {
    await run(`install:${h.id}`,
      () => invoke<string[] | string>(isPack ? "install_pack" : "install_mod", { source: h.source, id: h.id }),
      (r) => `Installed ${Array.isArray(r) ? r.join(", ") : r}.`);
    refresh();
  }

  async function addUrl() {
    if (!url.trim()) return;
    const r = await run("url", () => invoke<string>(isPack ? "install_pack_url" : "install_from_url", { url }), (n) => `Added ${n}.`);
    if (r) setUrl("");
    refresh();
  }

  async function saveKey() {
    await run("key", () => invoke("set_curseforge_key", { key: keyInput }));
    setKeyInput("");
    setHasKey(await invoke<boolean>("has_curseforge_key").catch(() => false));
  }

  const noun = isPack ? "resource pack" : "mod";

  return (
    <div className="page wide">
      <header>
        <h1>Mods</h1>
        <p className="muted">
          {isPack
            ? "Resource packs change textures and sounds. Turn them on in the game under Options → Resource Packs."
            : "Minecraft 1.21.11. Mods run code on your computer, so only install ones from authors you trust."}
        </p>
      </header>

      <div className="row-between">
        <div className="seg" role="tablist" aria-label="Content type">
          <button className={!isPack ? "on" : ""} onClick={() => switchSection("mods")}>Mods</button>
          <button className={isPack ? "on" : ""} onClick={() => switchSection("packs")}>Resource packs</button>
        </div>
        <div className="seg" role="tablist">
          <button className={tab === "installed" ? "on" : ""} onClick={() => { setTab("installed"); refresh(); }}>Installed ({installed.length})</button>
          <button className={tab === "browse" ? "on" : ""} onClick={() => setTab("browse")}>Browse</button>
        </div>
      </div>

      {!isPack && (
        <div className="seg" role="group" aria-label="Mod loader" style={{ justifySelf: "start" }}>
          <button className={loader === "vanilla" ? "on" : ""} onClick={() => chooseLoader("vanilla")}>Vanilla</button>
          <button className={loader === "fabric" ? "on" : ""} onClick={() => chooseLoader("fabric")}>Fabric</button>
          <button disabled title="Coming soon">Forge</button>
          <button disabled title="Coming soon">NeoForge</button>
        </div>
      )}

      {note && <p className={note.kind === "error" ? "error" : "ok"}>{note.text}</p>}

      {tab === "browse" && (
        <section className="panel stack">
          <div className="row-between">
            <div className="seg">
              <button className={source === "modrinth" ? "on" : ""} onClick={() => setSource("modrinth")}>Modrinth</button>
              <button className={source === "curseforge" ? "on" : ""} onClick={() => setSource("curseforge")}>CurseForge</button>
            </div>
            <form className="searchbox" onSubmit={(e) => e.preventDefault()}>
              <Search size={16} />
              <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={`Search ${noun}s`} />
            </form>
          </div>

          {source === "curseforge" && !hasKey && (
            <div className="stack">
              <p className="muted small">CurseForge needs a free API key (console.curseforge.com). It stays on this computer.</p>
              <form className="searchbox" onSubmit={(e) => { e.preventDefault(); saveKey(); }}>
                <input type="password" value={keyInput} onChange={(e) => setKeyInput(e.target.value)} placeholder="CurseForge API key" />
                <button className="small-btn" type="submit">Save</button>
              </form>
            </div>
          )}

          {!isPack && loader === "vanilla" ? (
            <p className="muted">Pick Fabric above to browse mods.</p>
          ) : (source !== "curseforge" || hasKey) && (
            <p className="muted small">
              {searching ? "Searching…" : query.trim() ? "Results" : "Most popular"} · click a name to open its page
            </p>
          )}
          <ul className="list">
            {results.map((h) => (
              <li key={h.source + h.id} className="item">
                {h.iconUrl ? <img src={h.iconUrl} alt="" className="icon" /> : <div className="icon" />}
                <div className="grow">
                  <button className="linklike" onClick={() => openPage(h.url)} disabled={!h.url}>{h.name}</button>
                  <span className="muted small"> · {h.author} · {nf.format(h.downloads)} downloads</span>
                  <p className="muted small clamp">{h.summary}</p>
                </div>
                <button className="small-btn" disabled={busy !== null} onClick={() => install(h)}>
                  <Download size={14} /> {busy === `install:${h.id}` ? "Installing…" : "Install"}
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}

      {tab === "installed" && (
        <section className="panel stack">
          {installed.length === 0 && (
            <p className="muted">No {noun}s yet. Browse a site, paste a link, or drop {isPack ? ".zip" : ".jar"} files into this window.</p>
          )}
          <ul className="list">
            {installed.map((m) => (
              <li key={m.file} className="item">
                <div className="grow">
                  <strong className={m.enabled ? "" : "off"}>{m.name}</strong>
                  <span className="muted small"> · {m.file.replace(".disabled", "")}{m.source ? ` · ${m.source}` : ""}</span>
                </div>
                {!isPack && (
                  <button
                    className={m.enabled ? "switch on" : "switch"}
                    role="switch"
                    aria-checked={m.enabled}
                    aria-label={`${m.enabled ? "Disable" : "Enable"} ${m.name}`}
                    onClick={async () => { await run("toggle", () => invoke("toggle_mod", { file: m.file, enabled: !m.enabled })); refresh(); }}
                  />
                )}
                <button className="icon-btn" aria-label={`Remove ${m.name}`}
                  onClick={async () => { await run("remove", () => invoke(isPack ? "remove_pack" : "remove_mod", { file: m.file })); refresh(); }}>
                  <Trash2 size={16} />
                </button>
              </li>
            ))}
          </ul>
          <form className="searchbox" onSubmit={(e) => { e.preventDefault(); addUrl(); }}>
            <input value={url} onChange={(e) => setUrl(e.target.value)} placeholder={`Paste a direct https link to a ${isPack ? ".zip" : ".jar"} file`} />
            <button className="small-btn" type="submit" disabled={busy !== null}>Add</button>
          </form>
        </section>
      )}

      {dragging && (
        <div className="drop-overlay"><FileUp size={32} /> Drop .jar mods or .zip resource packs</div>
      )}
    </div>
  );
}

import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Copy, ExternalLink, Trash2, UserPlus } from "lucide-react";

interface Account { uuid: string; name: string }
interface AccountList { accounts: Account[]; active: string | null }
interface DeviceCode { userCode: string; verificationUri: string; deviceCode: string; expiresIn: number; interval: number }

export default function Accounts({ onChange }: { onChange: () => void }) {
  const [list, setList] = useState<AccountList>({ accounts: [], active: null });
  const [hasId, setHasId] = useState(false);
  const [idInput, setIdInput] = useState("");
  const [code, setCode] = useState<DeviceCode | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(async () => {
    try {
      setList(await invoke<AccountList>("list_accounts"));
      setHasId(await invoke<boolean>("has_client_id"));
    } catch { /* browser preview */ }
    onChange();
  }, [onChange]);

  useEffect(() => { refresh(); }, [refresh]);

  async function saveId() {
    setError("");
    try {
      await invoke("set_client_id", { id: idInput });
      setIdInput("");
      refresh();
    } catch (e) { setError(String(e)); }
  }

  async function addAccount() {
    setError("");
    try {
      const c = await invoke<DeviceCode>("begin_login");
      setCode(c);
      await invoke("finish_login", { deviceCode: c.deviceCode, expiresIn: c.expiresIn, interval: c.interval });
      setCode(null);
      refresh();
    } catch (e) {
      setCode(null);
      setError(String(e));
    }
  }

  async function cancel() {
    await invoke("cancel_login").catch(() => {});
    setCode(null);
  }

  async function act(fn: () => Promise<unknown>) {
    setError("");
    try { await fn(); } catch (e) { setError(String(e)); }
    refresh();
  }

  return (
    <div className="page wide">
      <header>
        <h1>Accounts</h1>
        <p className="muted">Sign-in happens on Microsoft's own page. The launcher never sees your password; only a renewable token is kept in your system's credential store.</p>
      </header>

      {error && <p className="error">{error}</p>}

      {!hasId && (
        <section className="panel stack">
          <h2>One-time setup</h2>
          <p className="muted small">Sign-in needs a Microsoft application ID (an Azure app registration that Mojang has approved). Paste it here once. It is not a secret.</p>
          <form className="searchbox" onSubmit={(e) => { e.preventDefault(); saveId(); }}>
            <input value={idInput} onChange={(e) => setIdInput(e.target.value)} placeholder="Application (client) ID" />
            <button className="small-btn" type="submit">Save</button>
          </form>
        </section>
      )}

      {code && (
        <section className="panel stack">
          <h2>Finish signing in</h2>
          <p className="muted small">Open the Microsoft page, enter this code, and approve. This window continues by itself.</p>
          <div className="code-box">
            <span>{code.userCode}</span>
            <button className="icon-btn" aria-label="Copy code" onClick={() => navigator.clipboard.writeText(code.userCode)}><Copy size={16} /></button>
          </div>
          <div className="row-between">
            <button className="small-btn" onClick={() => invoke("open_url", { url: code.verificationUri }).catch((e) => setError(String(e)))}>
              <ExternalLink size={14} /> Open Microsoft
            </button>
            <button className="small-btn" onClick={cancel}>Cancel</button>
          </div>
        </section>
      )}

      <section className="panel stack">
        <div className="row-between">
          <h2>Your accounts</h2>
          <button className="small-btn" disabled={!hasId || code !== null} onClick={addAccount}><UserPlus size={14} /> Add account</button>
        </div>
        {list.accounts.length === 0 && <p className="muted">No accounts yet.</p>}
        <ul className="list">
          {list.accounts.map((a) => (
            <li key={a.uuid} className="item">
              <div className="avatar">{a.name.slice(0, 1).toUpperCase()}</div>
              <div className="grow">
                <strong>{a.name}</strong>
                {list.active === a.uuid && <span className="badge">Active</span>}
              </div>
              {list.active !== a.uuid && (
                <button className="small-btn" onClick={() => act(() => invoke("set_active_account", { uuid: a.uuid }))}>Use</button>
              )}
              <button className="icon-btn" aria-label={`Remove ${a.name}`} onClick={() => act(() => invoke("remove_account", { uuid: a.uuid }))}>
                <Trash2 size={16} />
              </button>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}

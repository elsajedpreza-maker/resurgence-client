import { useCallback, useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import Scene from "./components/Scene";
import Sidebar, { PageId } from "./components/Sidebar";
import Titlebar from "./components/Titlebar";
import Home from "./pages/Home";
import Mods from "./pages/Mods";
import Skins from "./pages/Skins";
import Accounts from "./pages/Accounts";
import Settings from "./pages/Settings";
import Instances from "./pages/Instances";
import Performance from "./pages/Performance";
import Placeholder from "./pages/Placeholder";
import { AppInfo, getAppInfo } from "./lib/api";
import { useLauncher } from "./lib/useLauncher";

export default function App() {
  const [page, setPage] = useState<PageId>("home");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [accountName, setAccountName] = useState<string | null>(null);
  const [instanceName, setInstanceName] = useState<string | null>(null);
  const launcher = useLauncher();

  const refreshAccount = useCallback(async () => {
    try {
      const l = await invoke<{ accounts: { uuid: string; name: string }[]; active: string | null }>("list_accounts");
      setAccountName(l.accounts.find((a) => a.uuid === l.active)?.name ?? null);
    } catch { /* browser preview */ }
  }, []);

  const refreshInstance = useCallback(async () => {
    try {
      const i = await invoke<{ name: string } | null>("get_active_instance");
      setInstanceName(i?.name ?? null);
    } catch { /* browser preview */ }
  }, []);

  useEffect(() => {
    getAppInfo().then(setInfo);
    refreshAccount();
    refreshInstance();
  }, [refreshAccount, refreshInstance]);

  if (!info) return null;

  const view = {
    home: <Home info={info} launcher={launcher} accountName={accountName} instanceName={instanceName} />,
    mods: <Mods />,
    skins: <Skins />,
    accounts: <Accounts onChange={refreshAccount} />,
    instances: <Instances onChange={refreshInstance} />,
    performance: <Performance />,
    settings: <Settings />,
  }[page];

  return (
    <div className="shell">
      <Scene />
      <Titlebar />
      <Sidebar page={page} onNavigate={setPage} accountName={accountName} />
      <main className="content">
        <AnimatePresence mode="wait">
          <motion.div
            key={page}
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.16, ease: "easeOut" }}
          >
            {view}
          </motion.div>
        </AnimatePresence>
      </main>
    </div>
  );
}

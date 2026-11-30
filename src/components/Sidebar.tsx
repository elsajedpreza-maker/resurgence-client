import { Home, Puzzle, Shirt, Boxes, Gauge, Settings, UserRound } from "lucide-react";

export type PageId = "home" | "mods" | "skins" | "instances" | "performance" | "settings" | "accounts";

const GROUPS = [
  { label: "Play", items: [
    { id: "home", label: "Home", Icon: Home },
    { id: "instances", label: "Instances", Icon: Boxes },
  ] },
  { label: "Library", items: [
    { id: "mods", label: "Mods", Icon: Puzzle },
    { id: "skins", label: "Skins", Icon: Shirt },
  ] },
  { label: "Launcher", items: [
    { id: "performance", label: "Performance", Icon: Gauge },
    { id: "settings", label: "Settings", Icon: Settings },
  ] },
] as const;

interface Props {
  page: PageId;
  onNavigate: (p: PageId) => void;
  accountName: string | null;
}

export default function Sidebar({ page, onNavigate, accountName }: Props) {
  return (
    <nav className="sidebar" aria-label="Main">
      <div className="brand">Resurgence</div>
      {GROUPS.map((group) => (
        <div key={group.label} className="nav-group">
          <div className="nav-label">{group.label}</div>
          <ul>
            {group.items.map(({ id, label, Icon }) => (
              <li key={id}>
                <button
                  className={page === id ? "nav active" : "nav"}
                  onClick={() => onNavigate(id)}
                  aria-current={page === id ? "page" : undefined}
                >
                  <Icon size={18} strokeWidth={1.75} />
                  {label}
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <button className={page === "accounts" ? "nav account active" : "nav account"} onClick={() => onNavigate("accounts")}>
        {accountName ? <span className="avatar sm">{accountName.slice(0, 1).toUpperCase()}</span> : <UserRound size={18} strokeWidth={1.75} />}
        {accountName ?? "Sign in"}
      </button>
    </nav>
  );
}

import { useState, useEffect, useCallback } from "react";
import { createPortal } from "react-dom";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  Activity, HardDrive, Settings as SettingsIcon,
  Plus, Trash, Edit, X,
  RefreshCw, Zap, Shield, Monitor, ChevronRight,
  ToggleLeft, ToggleRight, Info, Download, Github, Star
} from "lucide-react";

interface ShareData {
  id: string;
  name: string;
  unc_path: string;
  drive_letter: string | null;
  enabled: boolean;
  notes: string;
  require_credentials: boolean;
}

export default function App() {
  const [activeTab, setActiveTab] = useState("dashboard");
  const [starCount, setStarCount] = useState<number | null>(null);
  const [appVersion, setAppVersion] = useState("1.0.0");
  const [latestVersion, setLatestVersion] = useState<string | null>(null);

  useEffect(() => {
    getVersion().then(setAppVersion).catch(console.error);

    fetch("https://api.github.com/repos/mathis-emaille/easy-smb")
      .then(res => res.json())
      .then(data => {
        if (data.stargazers_count !== undefined) {
          setStarCount(data.stargazers_count);
        }
      })
      .catch(console.error);

    fetch("https://api.github.com/repos/mathis-emaille/easy-smb/releases/latest")
      .then(res => res.json())
      .then(data => {
        if (data.tag_name) {
          setLatestVersion(data.tag_name.replace(/^v/, ''));
        }
      })
      .catch(console.error);
  }, []);

  const hasUpdate = Boolean(latestVersion && latestVersion !== appVersion && latestVersion.localeCompare(appVersion, undefined, { numeric: true, sensitivity: 'base' }) > 0);

  const tabs = [
    { id: "dashboard", label: "Dashboard", icon: Activity },
    { id: "shares", label: "Shares", icon: HardDrive },
    { id: "settings", label: "Settings", icon: SettingsIcon },
  ];

  return (
    <div className="flex h-screen bg-background text-foreground">
      <div className="w-56 flex flex-col border-r border-border/40 bg-sidebarBg relative overflow-hidden">
        <div className="absolute inset-0 bg-gradient-to-b from-primary/5 via-transparent to-transparent pointer-events-none" />

        <div className="relative z-10 flex flex-col h-full">
          <div className="px-5 pt-6 pb-8">
            <div className="flex items-center gap-2.5">
              <div className="w-8 h-8 flex items-center justify-center">
                <img src="/icon.png" alt="EasySMB Logo" className="w-full h-full object-contain" />
              </div>
              <div>
                <h1 className="text-[15px] font-bold text-sidebarFg tracking-tight">EasySMB</h1>
                <p className="text-[10px] text-sidebarFg/40 font-medium tracking-wide uppercase">Manager</p>
              </div>
            </div>
          </div>

          <nav className="flex-1 px-3 space-y-1">
            {tabs.map((tab) => {
              const Icon = tab.icon;
              const isActive = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  onClick={() => setActiveTab(tab.id)}
                  className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-[13px] font-medium transition-all duration-200 group relative ${
                    isActive
                      ? "bg-primary/15 text-primary shadow-sm"
                      : "text-sidebarFg/60 hover:text-sidebarFg hover:bg-sidebarMuted/50"
                  }`}
                >
                  {isActive && (
                    <div className="absolute left-0 top-1/2 -translate-y-1/2 w-[3px] h-5 bg-primary rounded-r-full" />
                  )}
                  <Icon size={18} className={isActive ? "text-primary" : "text-sidebarFg/40 group-hover:text-sidebarFg/70"} />
                  <span>{tab.label}</span>
                  {isActive && <ChevronRight size={14} className="ml-auto text-primary/50" />}
                </button>
              );
            })}
          </nav>

          <div className="px-4 pt-3 pb-4 mt-auto flex flex-col gap-2">
            {/* GitHub island */}
            <button
              onClick={() => openUrl("https://github.com/mathis-emaille/easy-smb")}
              className="w-full px-3 py-2.5 rounded-lg bg-sidebarMuted/30 border border-sidebarMuted/50 hover:border-primary/30 hover:bg-primary/5 transition-all group text-left"
              title="Open on GitHub"
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2 text-sidebarFg/60 group-hover:text-sidebarFg transition-colors">
                  <Github size={14} />
                  <span className="text-[11px] font-semibold tracking-wide">GitHub Repo</span>
                </div>
                {starCount !== null && (
                  <div className="flex items-center gap-1 text-[10px] font-mono text-sidebarFg/40 group-hover:text-warning transition-colors">
                    <Star size={10} className="group-hover:fill-warning transition-all" />
                    <span>{starCount}</span>
                  </div>
                )}
              </div>
              <div className="flex items-center justify-between mt-1">
                <p className="text-[10px] text-sidebarFg/30 group-hover:text-sidebarFg/50 transition-colors truncate">
                  mathis-emaille/easy-smb
                </p>
                {hasUpdate && (
                  <span className="text-[9px] bg-primary text-primaryForeground px-1.5 py-0.5 rounded-sm font-bold uppercase tracking-wider animate-pulse">
                    Update
                  </span>
                )}
              </div>
            </button>

            {/* Version island */}
            <div className="px-3 py-2.5 rounded-lg bg-sidebarMuted/30 border border-sidebarMuted/50">
              <div className="flex items-center gap-2">
                <div className="w-2 h-2 rounded-full bg-success animate-pulse" />
                <span className="text-[11px] text-sidebarFg/50 font-medium">Agent Active</span>
              </div>
              <div className="flex items-center justify-between mt-1">
                <p className="text-[10px] text-sidebarFg/30 font-mono">v{appVersion}</p>
                {hasUpdate && (
                  <p className="text-[10px] text-primary font-mono">v{latestVersion} available!</p>
                )}
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="max-w-5xl mx-auto p-8">
          {activeTab === "dashboard" && <Dashboard />}
          {activeTab === "shares" && <Shares />}
          {activeTab === "settings" && <Settings appVersion={appVersion} latestVersion={latestVersion} hasUpdate={hasUpdate} />}
        </div>
      </div>
    </div>
  );
}

function Modal({ title, children, onClose }: { title: string; children: React.ReactNode; onClose: () => void }) {
  return createPortal(
    <div
      style={{ position: 'fixed', top: 0, left: 0, right: 0, bottom: 0, zIndex: 9999, display: 'flex', alignItems: 'center', justifyContent: 'center', padding: '16px', background: 'rgba(0,0,0,0.6)', backdropFilter: 'blur(4px)' }}
      onClick={(e) => { if (e.target === e.currentTarget) onClose(); }}
    >
      <div
        style={{ maxHeight: '85vh', overflowY: 'auto', width: '100%', maxWidth: '480px' }}
        className="bg-card rounded-xl shadow-2xl border border-border/50 p-6 relative animate-scale-in"
      >
        <button onClick={onClose} className="absolute top-4 right-4 text-mutedForeground hover:text-foreground transition-colors p-1 rounded-md hover:bg-muted z-10">
          <X size={18} />
        </button>
        <h2 className="text-lg font-bold mb-5">{title}</h2>
        {children}
      </div>
    </div>,
    document.body
  );
}

function Badge({ children, variant = "default", className = "", onClick }: { children: React.ReactNode; variant?: "default" | "success" | "warning" | "destructive" | "primary" | "muted"; className?: string; onClick?: () => void }) {
  const styles: Record<string, string> = {
    default: "bg-muted text-mutedForeground",
    success: "bg-success/15 text-success",
    warning: "bg-warning/15 text-warning",
    destructive: "bg-destructive/15 text-destructive",
    primary: "bg-primary/15 text-primary",
    muted: "bg-muted/50 text-mutedForeground",
  };
  return (
    <span onClick={onClick} className={`inline-flex items-center gap-1 px-2 py-0.5 text-[11px] font-semibold rounded-md ${styles[variant]} ${className}`}>
      {children}
    </span>
  );
}

function FormField({ label, children, hint }: { label: string; children: React.ReactNode; hint?: string }) {
  return (
    <div>
      <label className="block text-[13px] font-medium mb-1.5 text-foreground/80">{label}</label>
      {children}
      {hint && <p className="text-[11px] text-mutedForeground mt-1">{hint}</p>}
    </div>
  );
}

const inputClass = "w-full bg-background/50 border border-border rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary/30 focus:border-primary/50 transition-all placeholder:text-mutedForeground/50";

function Dashboard() {
  const [shares, setShares] = useState<ShareData[]>([]);
  const [shareStatuses, setShareStatuses] = useState<Record<string, boolean | null>>({});
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);

  const loadShares = useCallback(() => {
    setLoading(true);
    invoke("get_shares")
      .then((res) => setShares(res as ShareData[]))
      .catch(console.error)
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => { loadShares(); }, [loadShares]);

  useEffect(() => {
    if (shares.length === 0) return;
    const statuses: Record<string, boolean | null> = {};
    shares.forEach((s) => { statuses[s.id] = null; });
    setShareStatuses(statuses);

    shares.forEach((share) => {
      invoke("check_share_status", { shareId: share.id })
        .then((reachable) => {
          setShareStatuses((prev) => ({ ...prev, [share.id]: reachable as boolean }));
        })
        .catch(() => {
          setShareStatuses((prev) => ({ ...prev, [share.id]: false }));
        });
    });
  }, [shares]);

  const handleRefreshAll = async () => {
    setRefreshing(true);
    try {
      await invoke("refresh_all_shares");
      loadShares();
    } catch (e) {
      console.error("Refresh failed:", e);
    }
    setRefreshing(false);
  };

  const enabledShares = shares.filter((s) => s.enabled).length;
  const reachableCount = Object.values(shareStatuses).filter((v) => v === true).length;
  const mappedCount = Object.values(shareStatuses).filter((v) => v === true).length;

  return (
    <div className="animate-fade-in">
      <div className="flex items-center justify-between mb-8">
        <div>
          <h2 className="text-2xl font-bold">Dashboard</h2>
          <p className="text-sm text-mutedForeground mt-1">Overview of your managed network drives</p>
        </div>
        <button
          onClick={handleRefreshAll}
          disabled={refreshing}
          className="px-4 py-2 rounded-lg border border-border font-medium text-[13px] flex items-center gap-2 hover:bg-muted transition-colors text-mutedForeground hover:text-foreground disabled:opacity-50"
        >
          <RefreshCw size={16} className={refreshing ? "animate-spin" : ""} />
          {refreshing ? "Refreshing..." : "Refresh All"}
        </button>
      </div>

      <div className="grid grid-cols-3 gap-4 mb-6">
        <div className="p-5 rounded-xl border border-border bg-card hover:border-primary/30 transition-colors">
          <div className="flex items-center gap-2 mb-3">
            <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
              <HardDrive size={16} className="text-primary" />
            </div>
            <span className="text-[13px] text-mutedForeground font-medium">Total Shares</span>
          </div>
          <p className="text-3xl font-bold text-foreground">{enabledShares}<span className="text-lg text-mutedForeground font-normal">/{shares.length}</span></p>
          <p className="text-[11px] text-mutedForeground mt-1">enabled / total</p>
        </div>
        <div className="p-5 rounded-xl border border-border bg-card hover:border-success/30 transition-colors">
          <div className="flex items-center gap-2 mb-3">
            <div className="w-8 h-8 rounded-lg bg-success/10 flex items-center justify-center">
              <Zap size={16} className="text-success" />
            </div>
            <span className="text-[13px] text-mutedForeground font-medium">Reachable</span>
          </div>
          <p className="text-3xl font-bold text-foreground">{reachableCount}<span className="text-lg text-mutedForeground font-normal">/{shares.length}</span></p>
          <p className="text-[11px] text-mutedForeground mt-1">hosts responding</p>
        </div>
        <div className="p-5 rounded-xl border border-border bg-card hover:border-warning/30 transition-colors">
          <div className="flex items-center gap-2 mb-3">
            <div className="w-8 h-8 rounded-lg bg-warning/10 flex items-center justify-center">
              <Activity size={16} className="text-warning" />
            </div>
            <span className="text-[13px] text-mutedForeground font-medium">Mapped</span>
          </div>
          <p className="text-3xl font-bold text-foreground">{mappedCount}<span className="text-lg text-mutedForeground font-normal">/{shares.length}</span></p>
          <p className="text-[11px] text-mutedForeground mt-1">drives active</p>
        </div>
      </div>

      <div className="rounded-xl border border-border bg-card p-6">
        <h3 className="font-semibold text-base mb-4 flex items-center gap-2">
          <HardDrive size={16} className="text-primary" /> Share Status
        </h3>
        {shares.length > 0 ? (
          <div className="space-y-2">
            {shares.map((share) => {
              const status = shareStatuses[share.id];
              const checking = status === null;
              return (
                <div key={share.id} className={`flex items-center gap-3 p-3 rounded-lg bg-background/50 border border-border/50 transition-all ${!share.enabled ? "opacity-50" : ""}`}>
                  <div className={`w-2.5 h-2.5 rounded-full flex-shrink-0 ${checking ? "bg-mutedForeground/30 animate-pulse" : status ? "bg-success" : "bg-destructive"}`} />
                  <div className="flex-1 min-w-0">
                    <span className="font-medium text-sm truncate block">{share.name}</span>
                    <span className="text-[11px] text-mutedForeground font-mono">{share.unc_path}</span>
                  </div>
                  {share.drive_letter && (
                    <Badge variant="primary">{share.drive_letter}:</Badge>
                  )}
                  <Badge variant={checking ? "muted" : status ? "success" : "destructive"}>
                    {checking ? "Checking..." : status ? "Reachable" : "Unreachable"}
                  </Badge>
                  {!share.enabled && <Badge variant="muted">Disabled</Badge>}
                </div>
              );
            })}
          </div>
        ) : (
          <div className="text-center py-8">
            <HardDrive size={32} className="mx-auto text-mutedForeground/30 mb-2" />
            <p className="text-sm text-mutedForeground">{loading ? "Loading shares..." : "No shares configured"}</p>
          </div>
        )}
      </div>
    </div>
  );
}

function Shares() {
  const [shares, setShares] = useState<ShareData[]>([]);
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingShare, setEditingShare] = useState<ShareData | null>(null);

  const loadShares = () => {
    invoke("get_shares").then((res) => setShares(res as ShareData[])).catch(console.error);
  };

  useEffect(() => { loadShares(); }, []);

  const handleSave = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const fd = new FormData(e.currentTarget);
    const share = {
      id: editingShare?.id || crypto.randomUUID(),
      name: fd.get("name") as string,
      unc_path: fd.get("unc_path") as string,
      drive_letter: fd.get("drive_letter") ? (fd.get("drive_letter") as string).charAt(0).toUpperCase() : null,
      enabled: fd.get("enabled") === "on",
      notes: fd.get("notes") as string,
      require_credentials: fd.get("require_credentials") === "on",
    };
    try {
      if (editingShare) {
        await invoke("update_share", { share });
      } else {
        await invoke("add_share", { share });
      }
      setIsModalOpen(false);
      loadShares();
    } catch (err) {
      alert("Error saving share: " + err);
    }
  };

  const toggleEnabled = async (share: ShareData) => {
    try {
      await invoke("update_share", { share: { ...share, enabled: !share.enabled } });
      loadShares();
    } catch (err) {
      alert("Error: " + err);
    }
  };

  return (
    <div className="animate-fade-in">
      <div className="flex items-center justify-between mb-8">
        <div>
          <h2 className="text-2xl font-bold">Managed Shares</h2>
          <p className="text-sm text-mutedForeground mt-1">Shares auto-map when reachable and auto-unmap when not</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={async () => {
              try {
                await invoke("refresh_all_shares");
                loadShares();
                alert("Refresh complete — shares have been checked and mapped/unmapped based on reachability.");
              } catch (e) { alert("Refresh failed: " + e); }
            }}
            className="px-4 py-2 rounded-lg border border-border font-medium text-[13px] flex items-center gap-2 hover:bg-muted transition-colors text-mutedForeground hover:text-foreground"
          >
            <RefreshCw size={16} /> Refresh All
          </button>
          <button
            onClick={() => { setEditingShare(null); setIsModalOpen(true); }}
            className="bg-primary text-primaryForeground px-4 py-2 rounded-lg font-medium text-[13px] flex items-center gap-2 hover:brightness-110 transition-all shadow-sm shadow-primary/20"
          >
            <Plus size={16} /> Add Share
          </button>
        </div>
      </div>

      {shares.length === 0 ? (
        <div className="text-center py-16 border border-dashed border-border rounded-xl bg-card/50">
          <HardDrive size={40} className="mx-auto text-mutedForeground/20 mb-3" />
          <p className="text-mutedForeground font-medium mb-1">No shares configured</p>
          <p className="text-[13px] text-mutedForeground/60">Add a share to start managing your network drives</p>
        </div>
      ) : (
        <div className="space-y-3">
          {shares.map((share) => (
            <div
              key={share.id}
              className={`p-5 rounded-xl border bg-card transition-all hover:shadow-md ${
                share.enabled ? "border-border hover:border-primary/30" : "border-border/50 opacity-60"
              }`}
            >
              <div className="flex justify-between items-start gap-4">
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2.5 mb-1.5">
                    <h3 className="font-semibold text-[15px] truncate">{share.name}</h3>
                    <Badge variant={share.enabled ? "success" : "destructive"}>
                      {share.enabled ? "Active" : "Disabled"}
                    </Badge>
                    {share.require_credentials && (
                      <Badge variant="warning"><Shield size={10} /> Auth</Badge>
                    )}
                  </div>
                  <p className="text-[13px] text-mutedForeground font-mono flex items-center gap-2">
                    {share.unc_path}
                    <span className="text-primary/60">→</span>
                    <span className="text-primary font-semibold">{share.drive_letter ? `${share.drive_letter}:` : "Auto"}</span>
                  </p>
                  {share.notes && <p className="text-[12px] text-mutedForeground/70 mt-1.5">{share.notes}</p>}
                </div>
                <div className="flex items-center gap-1.5 flex-shrink-0">
                  <button
                    onClick={async () => {
                      try {
                        const msg = await invoke("map_share_now", { shareId: share.id });
                        alert(msg);
                      } catch (e) { alert("Map failed: " + e); }
                    }}
                    className="px-2.5 py-1.5 rounded-lg border border-success/30 hover:bg-success/10 transition-colors text-[11px] font-medium text-success"
                    title="Map this drive now"
                  >
                    Map
                  </button>
                  <button
                    onClick={async () => {
                      try {
                        const msg = await invoke("unmap_share_now", { shareId: share.id });
                        alert(msg);
                      } catch (e) { alert("Unmap failed: " + e); }
                    }}
                    className="px-2.5 py-1.5 rounded-lg border border-warning/30 hover:bg-warning/10 transition-colors text-[11px] font-medium text-warning"
                    title="Unmap this drive now"
                  >
                    Unmap
                  </button>
                  <button onClick={() => toggleEnabled(share)} className="p-2 rounded-lg border border-border hover:bg-muted transition-colors" title={share.enabled ? "Disable" : "Enable"}>
                    {share.enabled ? <ToggleRight size={16} className="text-success" /> : <ToggleLeft size={16} className="text-mutedForeground" />}
                  </button>
                  <button onClick={() => { setEditingShare(share); setIsModalOpen(true); }} className="p-2 rounded-lg border border-border hover:bg-muted transition-colors" title="Edit">
                    <Edit size={16} className="text-mutedForeground" />
                  </button>
                  <button
                    onClick={async () => {
                      if (confirm("Delete this share?")) {
                        await invoke("delete_share", { id: share.id });
                        loadShares();
                      }
                    }}
                    className="p-2 rounded-lg border border-destructive/20 hover:bg-destructive/10 transition-colors" title="Delete"
                  >
                    <Trash size={16} className="text-destructive" />
                  </button>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {isModalOpen && (
        <Modal title={editingShare ? "Edit Share" : "Add Share"} onClose={() => setIsModalOpen(false)}>
          <form onSubmit={handleSave} className="space-y-4">
            <FormField label="Display Name">
              <input required name="name" defaultValue={editingShare?.name} className={inputClass} placeholder="e.g. Media Drive" />
            </FormField>
            <FormField label="UNC Path">
              <input required name="unc_path" defaultValue={editingShare?.unc_path} className={`${inputClass} font-mono`} placeholder="\\server\share" />
            </FormField>
            <FormField label="Drive Letter" hint="Leave empty for automatic assignment">
              <input name="drive_letter" maxLength={1} defaultValue={editingShare?.drive_letter ?? ""} className={inputClass} placeholder="e.g. Z" />
            </FormField>
            <FormField label="Notes">
              <textarea name="notes" defaultValue={editingShare?.notes} className={inputClass} placeholder="Optional notes about this share" rows={2} />
            </FormField>
            <div className="flex gap-6 pt-1">
              <label className="flex items-center gap-2 text-[13px] cursor-pointer">
                <input type="checkbox" name="enabled" defaultChecked={editingShare ? editingShare.enabled : true} className="rounded accent-primary" />
                Enabled
              </label>
              <label className="flex items-center gap-2 text-[13px] cursor-pointer">
                <input type="checkbox" name="require_credentials" defaultChecked={editingShare?.require_credentials} className="rounded accent-primary" />
                Require Credentials
              </label>
            </div>
            <div className="pt-3 flex justify-end gap-2">
              <button type="button" onClick={() => setIsModalOpen(false)} className="px-4 py-2 rounded-lg font-medium text-[13px] text-mutedForeground hover:text-foreground hover:bg-muted transition-colors">
                Cancel
              </button>
              <button type="submit" className="bg-primary text-primaryForeground px-4 py-2 rounded-lg font-medium text-[13px] hover:brightness-110 transition-all">
                Save Share
              </button>
            </div>
          </form>
        </Modal>
      )}
    </div>
  );
}

function Settings({ appVersion, latestVersion, hasUpdate }: { appVersion: string, latestVersion: string | null, hasUpdate: boolean | null }) {
  const [systemShares, setSystemShares] = useState<{ drive_letter: string; unc_path: string }[]>([]);

  useEffect(() => {
    invoke("get_system_shares").then((res) => setSystemShares(res as typeof systemShares)).catch(console.error);
  }, []);

  return (
    <div className="max-w-2xl animate-fade-in">
      <div className="mb-8">
        <h2 className="text-2xl font-bold">Settings</h2>
        <p className="text-sm text-mutedForeground mt-1">Application configuration and diagnostics</p>
      </div>

      <div className="space-y-5">
        <section className="p-6 rounded-xl border border-border bg-card">
          <div className="flex items-center gap-3 mb-4">
            <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-primary to-primary/60 flex items-center justify-center shadow-lg shadow-primary/20">
              <Monitor size={20} className="text-primaryForeground" />
            </div>
            <div>
              <h3 className="font-bold text-base">EasySMB</h3>
              <p className="text-[12px] text-mutedForeground">Roaming SMB Drive Manager</p>
            </div>
          </div>
          <p className="text-[13px] text-mutedForeground leading-relaxed mb-4">
            Intelligent network drive manager that automatically maps and unmaps SMB shares based on reachability. Eliminates File Explorer freezes caused by unreachable shares.
          </p>
          <div className="flex gap-3 items-center">
            <Badge variant="muted">v{appVersion}</Badge>
            <Badge variant="success"><div className="w-1.5 h-1.5 rounded-full bg-success" /> Agent Running</Badge>
            {hasUpdate && (
              <Badge variant="primary" className="cursor-pointer" onClick={() => openUrl("https://github.com/mathis-emaille/easy-smb/releases/latest")}>
                Update v{latestVersion} Available
              </Badge>
            )}
          </div>
        </section>

        <section className="p-6 rounded-xl border border-border bg-card">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-base flex items-center gap-2">
              <Download size={16} className="text-primary" /> Import Existing Shares
            </h3>
            {systemShares.length > 0 && (
              <button
                onClick={async () => {
                  let count = 0;
                  for (const s of systemShares) {
                    try {
                      await invoke("add_share", {
                        share: {
                          id: crypto.randomUUID(),
                          name: `${s.drive_letter}: → ${s.unc_path.split('\\').filter(Boolean).pop() || 'Share'}`,
                          unc_path: s.unc_path,
                          drive_letter: String(s.drive_letter),
                          enabled: true,
                          notes: 'Imported from system',
                          require_credentials: false,
                        },
                      });
                      count++;
                    } catch (_) {}
                  }
                  alert(`Imported ${count} shares. Go to the Shares tab to manage them.`);
                  invoke("get_system_shares").then((res) => setSystemShares(res as typeof systemShares)).catch(console.error);
                }}
                className="px-3 py-1.5 rounded-lg bg-primary text-primaryForeground text-[12px] font-medium hover:brightness-110 transition-all flex items-center gap-1.5"
              >
                <Download size={13} /> Import All
              </button>
            )}
          </div>
          <p className="text-[12px] text-mutedForeground mb-3">
            These are your currently mapped network drives on this system. Click Import to add them to EasySMB management.
          </p>
          {systemShares.length > 0 ? (
            <div className="space-y-2">
              {systemShares.map((s, i) => (
                <div key={i} className="flex items-center gap-3 p-2.5 rounded-lg bg-background/50 border border-border/50">
                  <span className="font-mono text-primary font-bold text-sm w-8">{s.drive_letter}:</span>
                  <span className="font-mono text-[13px] text-mutedForeground flex-1 truncate">{s.unc_path}</span>
                  <button
                    onClick={async () => {
                      try {
                        await invoke("add_share", {
                          share: {
                            id: crypto.randomUUID(),
                            name: `${s.drive_letter}: → ${s.unc_path.split('\\').filter(Boolean).pop() || 'Share'}`,
                            unc_path: s.unc_path,
                            drive_letter: String(s.drive_letter),
                            enabled: true,
                            notes: 'Imported from system',
                            require_credentials: false,
                          },
                        });
                        alert(`Imported ${s.drive_letter}: (${s.unc_path})`);
                      } catch (e) {
                        alert('Import failed: ' + e);
                      }
                    }}
                    className="px-2.5 py-1 rounded-md border border-primary/30 hover:bg-primary/10 transition-colors text-[11px] font-medium text-primary flex-shrink-0"
                  >
                    Import
                  </button>
                </div>
              ))}
            </div>
          ) : (
            <p className="text-[13px] text-mutedForeground">No system mapped drives detected.</p>
          )}
        </section>

        <section className="p-6 rounded-xl border border-border bg-card">
          <h3 className="font-semibold text-base mb-4 flex items-center gap-2">
            <Info size={16} className="text-primary" /> Diagnostics
          </h3>
          <div className="space-y-2.5">
            {[
              { label: "Platform", value: "Windows x64" },
              { label: "Database", value: "SQLite 3.x" },
              { label: "Background Agent", value: "Running (15s tick)", highlight: true },
            ].map((item) => (
              <div key={item.label} className="flex justify-between items-center py-2 border-b border-border/50 last:border-0">
                <span className="text-[13px] text-mutedForeground">{item.label}</span>
                <span className={`text-[13px] font-mono ${item.highlight ? "text-success" : "text-foreground"}`}>{item.value}</span>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}

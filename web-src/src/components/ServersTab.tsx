import { useState } from "react";
import { minJdkForTomcat } from "../bridge";
import type { I18nStrings } from "../i18n";
import type { TomcatServer, TomcatUser } from "../types";

interface Props {
  t: I18nStrings;
  servers: TomcatServer[];
  selectedServerId: string;
  onSelectServer: (id: string) => void;
  busy: boolean;
  onDetectServers: () => Promise<void>;
  onAddServer: (path?: string) => Promise<void>;
  onOpenDownloadModal: () => void;
  onUpdateServerName: (serverId: string, name: string) => Promise<void>;
  onSetDefault: (serverId: string) => Promise<void>;
  onDeleteServer: (serverId: string) => Promise<void>;
  onReloadUsers: (serverId: string) => Promise<void>;
  onSaveManagedUsers: (serverId: string, users: TomcatUser[]) => Promise<void>;
}

const ROLE_PRESETS = [
  "manager-gui",
  "manager-script",
  "manager-jmx",
  "manager-status",
  "admin-gui",
  "admin-script",
];

export function ServersTab({
  t,
  servers,
  selectedServerId,
  onSelectServer,
  busy,
  onDetectServers,
  onAddServer,
  onOpenDownloadModal,
  onUpdateServerName,
  onSetDefault,
  onDeleteServer,
  onReloadUsers,
  onSaveManagedUsers,
}: Props) {
  const selected = servers.find((s) => s.id === selectedServerId) ?? servers[0] ?? null;
  const [subTab, setSubTab] = useState<"general" | "users">("general");
  const [manualPath, setManualPath] = useState("");
  const [editName, setEditName] = useState(selected?.name ?? "");
  const [nameForId, setNameForId] = useState(selected?.id ?? "");
  const [selectedUserIdx, setSelectedUserIdx] = useState<number>(-1);
  const [userModal, setUserModal] = useState<{
    index: number;
    username: string;
    password: string;
    roles: string;
    showPassword: boolean;
  } | null>(null);

  if (selected && selected.id !== nameForId) {
    setEditName(selected.name);
    setNameForId(selected.id);
    setSelectedUserIdx(-1);
  } else if (!selected && nameForId) {
    setEditName("");
    setNameForId("");
  }

  const handleManualAdd = async () => {
    const trimmed = manualPath.trim();
    if (!trimmed) return;
    await onAddServer(trimmed);
    setManualPath("");
  };

  const handleSaveUserModal = async () => {
    if (!selected || !userModal) return;
    const uname = userModal.username.trim();
    if (!uname) return;
    const next = [...selected.managedUsers];
    const entry: TomcatUser = {
      username: uname,
      password: userModal.password,
      roles: userModal.roles
        .split(",")
        .map((r) => r.trim())
        .filter(Boolean)
        .join(","),
    };
    if (userModal.index >= 0 && userModal.index < next.length) {
      next[userModal.index] = entry;
    } else {
      next.push(entry);
    }
    await onSaveManagedUsers(selected.id, next);
    setUserModal(null);
  };

  const handleRemoveManagedUser = async (idx: number) => {
    if (!selected || idx < 0 || idx >= selected.managedUsers.length) return;
    const next = selected.managedUsers.filter((_, i) => i !== idx);
    await onSaveManagedUsers(selected.id, next);
    setSelectedUserIdx(-1);
  };

  const toggleRolePreset = (role: string) => {
    if (!userModal) return;
    const list = userModal.roles
      .split(",")
      .map((r) => r.trim())
      .filter(Boolean);
    const exists = list.includes(role);
    const next = exists ? list.filter((r) => r !== role) : [...list, role];
    setUserModal({ ...userModal, roles: next.join(",") });
  };

  return (
    <div>
      <div className="action-bar">
        <button type="button" className="btn primary" onClick={onOpenDownloadModal} disabled={busy}>
          ⬇ {t.serversTab.downloadTomcat}
        </button>
        <button type="button" className="btn" onClick={() => void onAddServer()} disabled={busy}>
          + {t.serversTab.addLocal}
        </button>
        <button type="button" className="btn" onClick={() => void onDetectServers()} disabled={busy}>
          🔍 {t.serversTab.autoDetect}
        </button>
        <div className="input-row" style={{ flex: 1, minWidth: 220 }}>
          <input
            type="text"
            className="mono"
            placeholder={t.serversTab.addByPath}
            value={manualPath}
            onChange={(e) => setManualPath(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleManualAdd();
            }}
          />
          <button
            type="button"
            className="btn"
            onClick={() => void handleManualAdd()}
            disabled={busy || !manualPath.trim()}
          >
            {t.serversTab.add}
          </button>
        </div>
      </div>

      <div className="split-layout">
        <div className="sidebar-list">
          <div className="field-label" style={{ padding: "2px 4px" }}>
            {t.serversTab.title} ({servers.length})
          </div>
          {servers.length === 0 ? (
            <div className="topbar-sub" style={{ whiteSpace: "normal", padding: 6 }}>
              {t.serversTab.empty}
            </div>
          ) : (
            servers.map((srv) => (
              <button
                type="button"
                key={srv.id}
                className={`sidebar-item ${selected?.id === srv.id ? "active" : ""}`}
                onClick={() => onSelectServer(srv.id)}
              >
                <span className="sidebar-item-title">{srv.name}</span>
                <span className="sidebar-item-meta">
                  <span>{srv.version || `Tomcat ${srv.majorVersion}`}</span>
                  <span className="chip-row" style={{ gap: 3 }}>
                    {srv.isDefault ? (
                      <span className="badge running">{t.serversTab.defaultBadge}</span>
                    ) : null}
                    {srv.managedInstall ? (
                      <span className="badge pro">{t.serversTab.managedBadge}</span>
                    ) : null}
                  </span>
                </span>
              </button>
            ))
          )}
        </div>

        <div>
          {!selected ? (
            <div className="empty-state">{t.serversTab.selectServerHint}</div>
          ) : (
            <div className="card">
              <div className="action-bar">
                <div className="input-row" style={{ flex: 1 }}>
                  <span className="field-label" style={{ flexShrink: 0 }}>
                    {t.serversTab.serverName}
                  </span>
                  <input
                    type="text"
                    value={editName}
                    onChange={(e) => setEditName(e.target.value)}
                  />
                  <button
                    type="button"
                    className="btn sm"
                    disabled={busy || !editName.trim() || editName.trim() === selected.name}
                    onClick={() => void onUpdateServerName(selected.id, editName.trim())}
                  >
                    {t.serversTab.saveName}
                  </button>
                </div>
                {!selected.isDefault ? (
                  <button
                    type="button"
                    className="btn sm"
                    onClick={() => void onSetDefault(selected.id)}
                    disabled={busy}
                  >
                    {t.serversTab.setDefault}
                  </button>
                ) : (
                  <span className="badge running">{t.serversTab.defaultBadge}</span>
                )}
                <button
                  type="button"
                  className="btn sm danger"
                  onClick={() => void onDeleteServer(selected.id)}
                  disabled={busy}
                >
                  {t.serversTab.remove}
                </button>
              </div>

              <div className="sub-tabs">
                <button
                  type="button"
                  className={`tab-btn ${subTab === "general" ? "active" : ""}`}
                  onClick={() => setSubTab("general")}
                >
                  {t.serversTab.generalTab}
                </button>
                <button
                  type="button"
                  className={`tab-btn ${subTab === "users" ? "active" : ""}`}
                  onClick={() => setSubTab("users")}
                >
                  {t.serversTab.usersTab} (
                  {selected.importedUsers.length + selected.managedUsers.length})
                </button>
              </div>

              {subTab === "general" ? (
                <div className="form-grid">
                  <div className="field full">
                    <span className="field-label">{t.serversTab.tomcatHome}</span>
                    <div className="mono">{selected.tomcatHome}</div>
                  </div>
                  <div className="field">
                    <span className="field-label">{t.serversTab.version}</span>
                    <div>{selected.version || "(unknown)"}</div>
                  </div>
                  <div className="field">
                    <span className="field-label">{t.serversTab.type}</span>
                    <div>
                      {selected.isTomee ? "Apache TomEE" : "Apache Tomcat"}{" "}
                      {selected.managedInstall ? (
                        <span className="badge pro">{t.serversTab.managedBadge}</span>
                      ) : null}
                    </div>
                  </div>
                  <div className="field">
                    <span className="field-label">{t.serversTab.portsLabel}</span>
                    <div>
                      HTTP {selected.defaultHttpPort} / Admin {selected.defaultAdminPort}
                    </div>
                  </div>
                  <div className="field">
                    <span className="field-label">{t.serversTab.minJdk}</span>
                    <div>Java {minJdkForTomcat(selected.majorVersion)}+</div>
                  </div>
                </div>
              ) : (
                <div>
                  <p className="topbar-sub" style={{ whiteSpace: "normal", marginTop: 0 }}>
                    {t.serversTab.usersHelp}
                  </p>
                  <div className="ide-table-wrap">
                    <div className="ide-toolbar">
                      <button
                        type="button"
                        className="btn sm primary"
                        disabled={busy}
                        onClick={() =>
                          setUserModal({
                            index: -1,
                            username: "",
                            password: "",
                            roles: "manager-gui,manager-jmx",
                            showPassword: false,
                          })
                        }
                      >
                        {t.serversTab.addUser}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        disabled={
                          busy ||
                          selectedUserIdx < 0 ||
                          selectedUserIdx >= selected.managedUsers.length
                        }
                        onClick={() => {
                          const u = selected.managedUsers[selectedUserIdx];
                          if (!u) return;
                          setUserModal({
                            index: selectedUserIdx,
                            username: u.username,
                            password: u.password,
                            roles: u.roles,
                            showPassword: false,
                          });
                        }}
                      >
                        ✎ {t.serversTab.editUser}
                      </button>
                      <button
                        type="button"
                        className="btn sm danger"
                        disabled={
                          busy ||
                          selectedUserIdx < 0 ||
                          selectedUserIdx >= selected.managedUsers.length
                        }
                        onClick={() => void handleRemoveManagedUser(selectedUserIdx)}
                      >
                        - {t.serversTab.removeUser}
                      </button>
                      <span className="spacer" />
                      <button
                        type="button"
                        className="btn sm"
                        disabled={busy}
                        onClick={() => void onReloadUsers(selected.id)}
                      >
                        ↻ {t.serversTab.reloadUsers}
                      </button>
                    </div>

                    <table className="ide-table">
                      <thead>
                        <tr>
                          <th>{t.serversTab.colUsername}</th>
                          <th>{t.serversTab.colPassword}</th>
                          <th>{t.serversTab.colRoles}</th>
                        </tr>
                      </thead>
                      <tbody>
                        <tr className="group-row">
                          <td colSpan={3}>
                            {t.serversTab.importedGroup}{" "}
                            <span className="topbar-sub">{t.serversTab.importedSub}</span>
                          </td>
                        </tr>
                        {selected.importedUsers.length === 0 ? (
                          <tr>
                            <td colSpan={3} className="topbar-sub">
                              {t.serversTab.noImportedUsers}
                            </td>
                          </tr>
                        ) : (
                          selected.importedUsers.map((u, idx) => (
                            <tr key={`imp-${idx}`}>
                              <td className="mono">{u.username}</td>
                              <td className="mono">******</td>
                              <td className="mono">{u.roles}</td>
                            </tr>
                          ))
                        )}
                        <tr className="group-row">
                          <td colSpan={3}>
                            {t.serversTab.managedGroup}{" "}
                            <span className="topbar-sub">{t.serversTab.managedSub}</span>
                          </td>
                        </tr>
                        {selected.managedUsers.length === 0 ? (
                          <tr>
                            <td colSpan={3} className="topbar-sub">
                              {t.serversTab.noManagedUsers}
                            </td>
                          </tr>
                        ) : (
                          selected.managedUsers.map((u, idx) => (
                            <tr
                              key={`man-${u.username}-${idx}`}
                              className={selectedUserIdx === idx ? "selected" : ""}
                              style={{ cursor: "pointer" }}
                              onClick={() => setSelectedUserIdx(idx)}
                              onDoubleClick={() =>
                                setUserModal({
                                  index: idx,
                                  username: u.username,
                                  password: u.password,
                                  roles: u.roles,
                                  showPassword: false,
                                })
                              }
                            >
                              <td className="mono">{u.username}</td>
                              <td className="mono">******</td>
                              <td className="mono">{u.roles}</td>
                            </tr>
                          ))
                        )}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {userModal ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <div className="modal-header">
              <span>
                {userModal.index >= 0 ? t.serversTab.editUser : t.serversTab.addUser}
              </span>
              <button type="button" className="btn sm" onClick={() => setUserModal(null)}>
                ✕
              </button>
            </div>
            <div className="form-grid">
              <div className="field full">
                <label className="field-label">{t.serversTab.colUsername}</label>
                <input
                  type="text"
                  className="mono"
                  value={userModal.username}
                  onChange={(e) => setUserModal({ ...userModal, username: e.target.value })}
                />
              </div>
              <div className="field full">
                <label className="field-label">
                  <span>{t.serversTab.colPassword}</span>
                  <button
                    type="button"
                    className="link-btn"
                    onClick={() =>
                      setUserModal({ ...userModal, showPassword: !userModal.showPassword })
                    }
                  >
                    {userModal.showPassword
                      ? t.serversTab.hidePassword
                      : t.serversTab.showPassword}
                  </button>
                </label>
                <input
                  type={userModal.showPassword ? "text" : "password"}
                  className="mono"
                  value={userModal.password}
                  onChange={(e) => setUserModal({ ...userModal, password: e.target.value })}
                />
              </div>
              <div className="field full">
                <label className="field-label">{t.serversTab.colRoles}</label>
                <input
                  type="text"
                  className="mono"
                  value={userModal.roles}
                  onChange={(e) => setUserModal({ ...userModal, roles: e.target.value })}
                />
              </div>
              <div className="field full">
                <span className="field-label">{t.serversTab.rolePresets}</span>
                <div className="chip-row">
                  {ROLE_PRESETS.map((role) => {
                    const active = userModal.roles
                      .split(",")
                      .map((r) => r.trim())
                      .includes(role);
                    return (
                      <button
                        key={role}
                        type="button"
                        className={`btn sm ${active ? "primary" : ""}`}
                        onClick={() => toggleRolePreset(role)}
                      >
                        {role}
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>
            <div className="modal-footer">
              <button type="button" className="btn" onClick={() => setUserModal(null)}>
                {t.deploymentsSection.cancel}
              </button>
              <button
                type="button"
                className="btn primary"
                disabled={busy || !userModal.username.trim()}
                onClick={() => void handleSaveUserModal()}
              >
                {t.deploymentsSection.apply}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}

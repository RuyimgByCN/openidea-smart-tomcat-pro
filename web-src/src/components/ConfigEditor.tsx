import { useState } from "react";
import { formatAppUrl, formatDeploymentUrl, minJdkForTomcat, validateConfigForm } from "../bridge";
import type { I18nStrings } from "../i18n";
import type {
  BeforeLaunchTask,
  BeforeLaunchTaskKind,
  DeploymentKind,
  DeploymentSpec,
  DetectedArtifact,
  FileEntryItem,
  JdkInfo,
  LogsResult,
  RunningSession,
  SmartTomcatProConfig,
  TomcatServer,
} from "../types";
import { LogsTab } from "./LogsTab";

interface Props {
  t: I18nStrings;
  mode?: "panel" | "run-config";
  controlledDraft?: SmartTomcatProConfig | null;
  onDraftChange?: (next: SmartTomcatProConfig) => void;
  formErrors?: Record<string, string>;
  configs: SmartTomcatProConfig[];
  selectedId: string;
  onSelectConfig: (id: string) => void;
  servers: TomcatServer[];
  jdks: JdkInfo[];
  sessions: RunningSession[];
  detectedArtifacts: DetectedArtifact[];
  modulePaths: string[];
  configureTipDismissed: boolean;
  activeLogs: LogsResult | null;
  busy: boolean;
  onCreateConfig: () => Promise<void>;
  onImportIdeaConfigs: () => Promise<void>;
  onSaveConfig: (cfg: SmartTomcatProConfig) => Promise<void>;
  onDuplicateConfig: (id: string) => Promise<void>;
  onDeleteConfig: (id: string) => Promise<void>;
  onRunConfig: (id: string, debug: boolean) => Promise<void>;
  onStopConfig: (id: string) => Promise<void>;
  onRestartConfig: (id: string) => Promise<void>;
  onBuildBeforeLaunch: (id: string) => Promise<void>;
  onOpenBrowser: (id: string, contextPath?: string) => Promise<void>;
  onBrowseDir: (title: string, initial: string, relative: boolean) => Promise<string | null>;
  onBrowseFile?: (
    title: string,
    extensions: string[],
    filterName: string,
    relative: boolean,
  ) => Promise<string | null>;
  onOpenInRunConfigs?: (id: string) => Promise<void>;
  onListFilesInDir: (dir: string, ext?: string) => Promise<{ dir: string; entries: FileEntryItem[] }>;
  onAddServerByBrowse: () => Promise<void>;
  onDetectJdks: () => Promise<void>;
  onConfigureServer: (serverId: string) => void;
  onDismissTip: () => Promise<void>;
  onOpenHttpsWizard: (draft: SmartTomcatProConfig, applyCb: (patch: Partial<SmartTomcatProConfig>) => void) => void;
  onReadLogs: (configId: string, file: string, tail: number, clear: boolean) => Promise<void>;
  onOpenLogFile: (path: string) => Promise<void>;
  onCopyText: (text: string) => Promise<void>;
}

export function ConfigEditor({
  t,
  mode = "panel",
  controlledDraft = null,
  onDraftChange,
  formErrors,
  configs,
  selectedId,
  onSelectConfig,
  servers,
  jdks,
  sessions,
  detectedArtifacts,
  modulePaths,
  configureTipDismissed,
  activeLogs,
  busy,
  onCreateConfig,
  onImportIdeaConfigs,
  onSaveConfig,
  onDuplicateConfig,
  onDeleteConfig,
  onRunConfig,
  onStopConfig,
  onRestartConfig,
  onBuildBeforeLaunch,
  onOpenBrowser,
  onBrowseDir,
  onBrowseFile,
  onOpenInRunConfigs,
  onListFilesInDir,
  onAddServerByBrowse,
  onDetectJdks,
  onConfigureServer,
  onDismissTip,
  onOpenHttpsWizard,
  onReadLogs,
  onOpenLogFile,
  onCopyText,
}: Props) {
  const isRunConfig = mode === "run-config";
  const active = isRunConfig
    ? controlledDraft
    : (configs.find((c) => c.id === selectedId) ?? configs[0] ?? null);
  const [localDraft, setLocalDraft] = useState<SmartTomcatProConfig | null>(active);
  const [draftId, setDraftId] = useState<string>(active?.id ?? "");
  const [dirty, setDirty] = useState(false);
  const [validationError, setValidationError] = useState<string | null>(null);
  const [subTab, setSubTab] = useState<"configuration" | "logs">("configuration");
  const [advancedOpen, setAdvancedOpen] = useState(true);
  const [selectedDepIdx, setSelectedDepIdx] = useState(0);
  const [selectedTaskIdx, setSelectedTaskIdx] = useState(0);

  const [depModal, setDepModal] = useState<{ index: number; dep: DeploymentSpec } | null>(null);
  const [filePicker, setFilePicker] = useState<{ dir: string; entries: FileEntryItem[] } | null>(null);
  const [taskModal, setTaskModal] = useState<{ index: number; task: BeforeLaunchTask } | null>(null);

  if (!isRunConfig) {
    if (active && active.id !== draftId) {
      setLocalDraft(active);
      setDraftId(active.id);
      setDirty(false);
      setValidationError(null);
      setSelectedDepIdx(0);
      setSelectedTaskIdx(0);
    } else if (!active && localDraft !== null) {
      setLocalDraft(null);
      setDraftId("");
      setDirty(false);
    }
  } else if (active && active.id !== draftId) {
    setDraftId(active.id);
    setSelectedDepIdx(0);
    setSelectedTaskIdx(0);
  }

  const draft = isRunConfig ? (controlledDraft ?? null) : localDraft;

  const update = (patch: Partial<SmartTomcatProConfig>) => {
    if (!draft) return;
    const next = { ...draft, ...patch };
    if (isRunConfig) {
      onDraftChange?.(next);
    } else {
      setLocalDraft(next);
      setDirty(true);
      setValidationError(null);
    }
  };

  const handleSave = async (): Promise<boolean> => {
    if (!draft) return false;
    const err = validateConfigForm(draft);
    if (err) {
      setValidationError(err);
      return false;
    }
    await onSaveConfig(draft);
    setDirty(false);
    return true;
  };

  const handleRunOrDebug = async (debug: boolean) => {
    if (!draft) return;
    if (dirty) {
      const ok = await handleSave();
      if (!ok) return;
    }
    await onRunConfig(draft.id, debug);
  };

  const handleBuildOnly = async () => {
    if (!draft) return;
    if (dirty) {
      const ok = await handleSave();
      if (!ok) return;
    }
    await onBuildBeforeLaunch(draft.id);
  };

  const selectedServer = draft
    ? (servers.find((s) => s.id === draft.serverId) ?? servers.find((s) => s.isDefault) ?? servers[0] ?? null)
    : null;
  const selectedJdk = draft?.jreHome
    ? jdks.find((j) => j.home === draft.jreHome) ?? null
    : null;
  const jdkTooOld =
    selectedServer &&
    selectedJdk &&
    selectedJdk.majorVersion > 0 &&
    selectedJdk.majorVersion < minJdkForTomcat(selectedServer.majorVersion);

  const activeSessions = draft ? sessions.filter((s) => s.configId === draft.id) : [];
  const envEntries = draft ? Object.entries(draft.envVars) : [];
  const activeDeployments = draft ? draft.deployments.filter((d) => d.active) : [];

  const openNewDeploymentModal = (kind: DeploymentKind) => {
    if (!draft) return;
    const preset = detectedArtifacts.find((a) => a.kind === kind) ?? detectedArtifacts[0];
    const usedContexts = new Set(draft.deployments.map((d) => d.contextPath));
    let ctx = preset?.suggestedContextPath ?? "/app";
    if (usedContexts.has(ctx)) {
      ctx = `/${kind}-${draft.deployments.length + 1}`;
    }
    setDepModal({
      index: -1,
      dep: {
        id: `dep-${Date.now()}`,
        active: true,
        kind,
        name: preset && preset.kind === kind ? preset.name : `${kind}-app`,
        sourcePath: preset && preset.kind === kind ? preset.sourcePath : "",
        contextPath: ctx,
        modulePath: preset?.modulePath ?? ".",
        moduleKey: preset?.moduleKey ?? "",
        artifactId: preset?.id ?? "",
        contextXmlPath: "",
      },
    });
  };

  const moveDeployment = (idx: number, dir: -1 | 1) => {
    if (!draft) return;
    const target = idx + dir;
    if (idx < 0 || target < 0 || target >= draft.deployments.length) return;
    const next = [...draft.deployments];
    const [item] = next.splice(idx, 1);
    next.splice(target, 0, item);
    update({ deployments: next });
    setSelectedDepIdx(target);
  };

  const moveTask = (idx: number, dir: -1 | 1) => {
    if (!draft) return;
    const target = idx + dir;
    if (idx < 0 || target < 0 || target >= draft.beforeLaunchTasks.length) return;
    const next = [...draft.beforeLaunchTasks];
    const [item] = next.splice(idx, 1);
    next.splice(target, 0, item);
    update({ beforeLaunchTasks: next });
    setSelectedTaskIdx(target);
  };

  const externalErrors = isRunConfig && formErrors ? Object.values(formErrors).filter(Boolean) : [];
  const displayedError = validationError ?? (externalErrors.length > 0 ? externalErrors[0] : null);

  return (
    <div className={isRunConfig ? "run-config-editor" : "split-layout"}>
      {!isRunConfig ? (
        <div className="sidebar-list">
          <button type="button" className="btn primary sm" onClick={() => void onCreateConfig()} disabled={busy}>
            + {t.newConfig}
          </button>
          <button type="button" className="btn sm" onClick={() => void onImportIdeaConfigs()} disabled={busy}>
            ⇣ {t.importIdea}
          </button>
          {configs.map((cfg) => {
            const cfgSessions = sessions.filter((s) => s.configId === cfg.id);
            const port = cfg.sslEnabled ? cfg.sslPort : cfg.httpPort;
            const activeCount = cfg.deployments.filter((d) => d.active).length;
            return (
              <button
                type="button"
                key={cfg.id}
                className={`sidebar-item ${draft?.id === cfg.id ? "active" : ""}`}
                onClick={() => onSelectConfig(cfg.id)}
              >
                <span className="sidebar-item-title">{cfg.name}</span>
                <span className="sidebar-item-meta">
                  <span>
                    :{port} · {activeCount} app(s)
                  </span>
                  {cfgSessions.length > 0 ? (
                    <span className={`badge ${cfgSessions.some((s) => s.debug) ? "debug" : "running"}`}>
                      {cfgSessions.length > 1
                        ? `${cfgSessions.length}×`
                        : cfgSessions[0].debug
                          ? t.debugBadge
                          : t.runningBadge}
                    </span>
                  ) : null}
                </span>
              </button>
            );
          })}
        </div>
      ) : null}

      <div>
        {!draft ? (
          <div className="empty-state">
            <p>{t.noConfigs}</p>
            {!isRunConfig ? (
              <div className="input-row" style={{ justifyContent: "center" }}>
                <button type="button" className="btn primary" onClick={() => void onCreateConfig()} disabled={busy}>
                  + {t.newConfig}
                </button>
                <button type="button" className="btn" onClick={() => void onImportIdeaConfigs()} disabled={busy}>
                  ⇣ {t.importIdea}
                </button>
              </div>
            ) : null}
          </div>
        ) : (
          <>
            {!isRunConfig ? (
              <div className="action-bar">
                <button
                  type="button"
                  className="btn ok"
                  onClick={() => void handleRunOrDebug(false)}
                  disabled={busy}
                >
                  ▶ {t.run}
                </button>
                <button
                  type="button"
                  className="btn primary"
                  onClick={() => void handleRunOrDebug(true)}
                  disabled={busy}
                >
                  🐞 {t.debug}
                </button>
                {activeSessions.length > 0 ? (
                  <>
                    <button
                      type="button"
                      className="btn"
                      onClick={() => void onRestartConfig(draft.id)}
                      disabled={busy}
                    >
                      ↻ {t.restart}
                    </button>
                    <button
                      type="button"
                      className="btn danger"
                      onClick={() => void onStopConfig(draft.id)}
                      disabled={busy}
                    >
                      ■ {t.stop}
                    </button>
                  </>
                ) : null}
                <button
                  type="button"
                  className="btn"
                  onClick={() => void handleBuildOnly()}
                  disabled={busy}
                >
                  ⚙ {t.build}
                </button>
                {activeDeployments.length <= 1 ? (
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void onOpenBrowser(draft.id)}
                    disabled={busy}
                    title={formatAppUrl(draft)}
                  >
                    🌐 {t.openBrowser}
                  </button>
                ) : (
                  <select
                    style={{ width: "auto" }}
                    value=""
                    onChange={(e) => {
                      if (e.target.value) {
                        void onOpenBrowser(draft.id, e.target.value);
                      }
                    }}
                  >
                    <option value="">🌐 {t.openBrowser}...</option>
                    {activeDeployments.map((d) => (
                      <option key={d.id} value={d.contextPath}>
                        {d.name} ({formatDeploymentUrl(draft, d.contextPath)})
                      </option>
                    ))}
                  </select>
                )}
                <span className="spacer" />
                <button
                  type="button"
                  className={`btn ${dirty ? "primary" : ""}`}
                  onClick={() => void handleSave()}
                  disabled={busy}
                >
                  {dirty ? `${t.save} *` : t.saved}
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={() => void onDuplicateConfig(draft.id)}
                  disabled={busy}
                >
                  {t.duplicate}
                </button>
                {onOpenInRunConfigs ? (
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void onOpenInRunConfigs(draft.id)}
                    disabled={busy}
                  >
                    ↗ {t.editInRunConfigs}
                  </button>
                ) : null}
                <button
                  type="button"
                  className="btn danger"
                  onClick={() => void onDeleteConfig(draft.id)}
                  disabled={busy}
                >
                  {t.delete}
                </button>
              </div>
            ) : null}

            {displayedError ? (
              <div className="banner error">
                <span>{displayedError}</span>
              </div>
            ) : null}

            <div className="card" style={{ paddingBottom: 8 }}>
              {!isRunConfig ? (
                <div className="input-row" style={{ marginBottom: 8 }}>
                  <span className="field-label" style={{ flexShrink: 0 }}>
                    {t.fields.name}
                  </span>
                  <input
                    type="text"
                    value={draft.name}
                    onChange={(e) => update({ name: e.target.value })}
                  />
                  <label className="checkbox-label" style={{ flexShrink: 0 }}>
                    <input
                      type="checkbox"
                      checked={draft.allowMultipleInstances}
                      onChange={(e) => update({ allowMultipleInstances: e.target.checked })}
                    />
                    {t.allowMultipleInstances}
                  </label>
                </div>
              ) : null}

              <div
                className="sub-tabs"
                style={{
                  marginBottom: 0,
                  alignItems: "center",
                  justifyContent: "space-between",
                }}
              >
                <div style={{ display: "flex", gap: 4 }}>
                  <button
                    type="button"
                    className={`tab-btn ${subTab === "configuration" ? "active" : ""}`}
                    onClick={() => setSubTab("configuration")}
                  >
                    {t.configSubTabs.configuration}
                  </button>
                  <button
                    type="button"
                    className={`tab-btn ${subTab === "logs" ? "active" : ""}`}
                    onClick={() => {
                      setSubTab("logs");
                      if (!activeLogs) {
                        void onReadLogs(draft.id, "", 300, false);
                      }
                    }}
                  >
                    {t.configSubTabs.logs}
                  </button>
                </div>
                {isRunConfig ? (
                  <label className="checkbox-label" style={{ flexShrink: 0, paddingBottom: 4 }}>
                    <input
                      type="checkbox"
                      checked={draft.allowMultipleInstances}
                      onChange={(e) => update({ allowMultipleInstances: e.target.checked })}
                    />
                    {t.allowMultipleInstances}
                  </label>
                ) : null}
              </div>
            </div>

            {subTab === "logs" ? (
              <LogsTab
                t={t}
                config={draft}
                logs={activeLogs}
                busy={busy}
                onReadLogs={onReadLogs}
                onOpenLogFile={onOpenLogFile}
                onCopyText={onCopyText}
              />
            ) : (
              <>
                <div className="card">
                  {!configureTipDismissed ? (
                    <div className="banner info" style={{ marginBottom: 10 }}>
                      <span>{t.configureTip}</span>
                      <button
                        type="button"
                        className="link-btn"
                        onClick={() => void onDismissTip()}
                      >
                        {t.dismissTip}
                      </button>
                    </div>
                  ) : null}

                  <div className="form-grid">
                    <div className="field full">
                      <label className="field-label">
                        <span>{t.fields.server}</span>
                        <button
                          type="button"
                          className="link-btn"
                          onClick={() => onConfigureServer(draft.serverId)}
                        >
                          {t.fields.manageServers}
                        </button>
                      </label>
                      <div className="input-row">
                        <select
                          value={draft.serverId}
                          onChange={(e) => update({ serverId: e.target.value })}
                        >
                          <option value="">{t.fields.selectServer}</option>
                          {servers.map((srv) => (
                            <option key={srv.id} value={srv.id}>
                              {srv.name} ({srv.version || srv.tomcatHome})
                            </option>
                          ))}
                        </select>
                        <button
                          type="button"
                          className="btn sm"
                          onClick={() => void onAddServerByBrowse()}
                          disabled={busy}
                        >
                          📁
                        </button>
                        <button
                          type="button"
                          className="btn sm"
                          onClick={() => onConfigureServer(draft.serverId)}
                        >
                          {t.configure}
                        </button>
                      </div>
                    </div>

                    <div className="field full">
                      <label className="field-label">
                        <span>{t.fields.jdk}</span>
                        <button
                          type="button"
                          className="link-btn"
                          onClick={() => void onDetectJdks()}
                        >
                          ↻ {t.fields.detectJdks}
                        </button>
                      </label>
                      <div className="input-row">
                        <select
                          value={draft.jreHome}
                          onChange={(e) => update({ jreHome: e.target.value })}
                        >
                          <option value="">{t.fields.projectSdk}</option>
                          {jdks.map((jdk) => (
                            <option key={jdk.id} value={jdk.home}>
                              {jdk.name} ({jdk.home})
                            </option>
                          ))}
                          {draft.jreHome && !jdks.some((j) => j.home === draft.jreHome) ? (
                            <option value={draft.jreHome}>{draft.jreHome}</option>
                          ) : null}
                        </select>
                        <button
                          type="button"
                          className="btn sm"
                          onClick={async () => {
                            const p = await onBrowseDir(t.fields.jdk, draft.jreHome, false);
                            if (p) update({ jreHome: p });
                          }}
                        >
                          {t.browse}
                        </button>
                      </div>
                      {jdkTooOld ? (
                        <span className="badge warn">
                          ⚠ {t.jdkCompatWarn} (Java {minJdkForTomcat(selectedServer!.majorVersion)}+)
                        </span>
                      ) : null}
                    </div>

                    <div className="field">
                      <label className="field-label">{t.fields.httpPort}</label>
                      <input
                        type="number"
                        min={1}
                        max={65535}
                        value={draft.httpPort}
                        onChange={(e) => update({ httpPort: Number(e.target.value) || 0 })}
                      />
                    </div>

                    <div className="field">
                      <label className="field-label">
                        <span>{t.fields.sslPort}</span>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.sslEnabled}
                            onChange={(e) => update({ sslEnabled: e.target.checked })}
                          />
                          {t.fields.sslEnabled}
                        </label>
                      </label>
                      <div className="input-row">
                        <input
                          type="number"
                          min={1}
                          max={65535}
                          disabled={!draft.sslEnabled}
                          value={draft.sslPort}
                          onChange={(e) => update({ sslPort: Number(e.target.value) || 0 })}
                        />
                        <button
                          type="button"
                          className="btn sm"
                          onClick={() =>
                            onOpenHttpsWizard(draft, (patch) => update(patch))
                          }
                        >
                          🔒 {t.fields.guidedHttps}
                        </button>
                      </div>
                    </div>
                  </div>
                </div>

                {/* Collapsible Advanced Settings matching SmartTomcat Pro screenshot */}
                <div className="card">
                  <div
                    className="section-header"
                    onClick={() => setAdvancedOpen((v) => !v)}
                  >
                    <span>
                      {advancedOpen ? "▾" : "▸"} {t.fields.advancedSettings}
                    </span>
                    <span className="topbar-sub">
                      Admin: {draft.adminPort || "disabled"}
                      {draft.ajpEnabled ? ` · AJP: ${draft.ajpPort}` : ""}
                    </span>
                  </div>

                  {advancedOpen ? (
                    <div style={{ marginTop: 10 }}>
                      <div className="form-grid">
                        <div className="field full">
                          <label className="field-label">{t.fields.vmOptions}</label>
                          <textarea
                            rows={2}
                            className="mono"
                            value={draft.vmOptions}
                            onChange={(e) => update({ vmOptions: e.target.value })}
                            placeholder="-Dfile.encoding=UTF-8 -Xmx1024m"
                          />
                        </div>

                        <div className="field full">
                          <label className="field-label">
                            <span>{t.fields.envVars}</span>
                            <label className="checkbox-label">
                              <input
                                type="checkbox"
                                checked={draft.passParentEnvs}
                                onChange={(e) => update({ passParentEnvs: e.target.checked })}
                              />
                              {t.fields.passParentEnvs}
                            </label>
                            <button
                              type="button"
                              className="btn sm"
                              onClick={() => {
                                let key = "NEW_VAR";
                                let n = 2;
                                while (key in draft.envVars) {
                                  key = `NEW_VAR_${n++}`;
                                }
                                update({ envVars: { ...draft.envVars, [key]: "" } });
                              }}
                            >
                              {t.fields.addEnv}
                            </button>
                          </label>
                          <div className="kv-list">
                            {envEntries.map(([k, v], idx) => (
                              <div className="kv-row" key={idx}>
                                <input
                                  type="text"
                                  className="mono"
                                  value={k}
                                  onChange={(e) => {
                                    const next: Record<string, string> = {};
                                    envEntries.forEach(([ek, ev], i) => {
                                      next[i === idx ? e.target.value : ek] = ev;
                                    });
                                    update({ envVars: next });
                                  }}
                                />
                                <input
                                  type="text"
                                  className="mono"
                                  value={v}
                                  onChange={(e) =>
                                    update({ envVars: { ...draft.envVars, [k]: e.target.value } })
                                  }
                                />
                                <button
                                  type="button"
                                  className="btn sm danger"
                                  onClick={() => {
                                    const next = { ...draft.envVars };
                                    delete next[k];
                                    update({ envVars: next });
                                  }}
                                >
                                  ✕
                                </button>
                              </div>
                            ))}
                          </div>
                        </div>

                        <div className="field full">
                          <label className="field-label">{t.fields.catalinaBase}</label>
                          <div className="input-row">
                            <input
                              type="text"
                              className="mono"
                              value={draft.catalinaBase}
                              placeholder={t.fields.catalinaBasePlaceholder}
                              onChange={(e) => update({ catalinaBase: e.target.value })}
                            />
                            <button
                              type="button"
                              className="btn sm"
                              onClick={async () => {
                                const p = await onBrowseDir(
                                  t.fields.catalinaBase,
                                  draft.catalinaBase || draft.projectRoot,
                                  false,
                                );
                                if (p) update({ catalinaBase: p });
                              }}
                            >
                              {t.browse}
                            </button>
                          </div>
                        </div>

                        <div className="field">
                          <label className="field-label">{t.fields.adminPort}</label>
                          <input
                            type="number"
                            min={0}
                            max={65535}
                            value={draft.adminPort}
                            placeholder={t.fields.adminPortPlaceholder}
                            onChange={(e) =>
                              update({ adminPort: Math.max(0, Number(e.target.value) || 0) })
                            }
                          />
                        </div>

                        <div className="field">
                          <label className="field-label">
                            <span>{t.fields.ajpPort}</span>
                            <label className="checkbox-label">
                              <input
                                type="checkbox"
                                checked={draft.ajpEnabled}
                                onChange={(e) => update({ ajpEnabled: e.target.checked })}
                              />
                              {t.fields.ajpEnabled}
                            </label>
                          </label>
                          <input
                            type="number"
                            min={1}
                            max={65535}
                            disabled={!draft.ajpEnabled}
                            value={draft.ajpPort}
                            onChange={(e) => update({ ajpPort: Number(e.target.value) || 0 })}
                          />
                        </div>

                        {draft.sslEnabled ? (
                          <>
                            <div className="field">
                              <label className="field-label">{t.fields.sslKeystorePath}</label>
                              <div className="input-row">
                                <input
                                  type="text"
                                  className="mono"
                                  value={draft.sslKeystorePath}
                                  placeholder={t.fields.sslKeystorePlaceholder}
                                  onChange={(e) => update({ sslKeystorePath: e.target.value })}
                                />
                                {onBrowseFile ? (
                                  <button
                                    type="button"
                                    className="btn sm"
                                    disabled={busy}
                                    onClick={async () => {
                                      const picked = await onBrowseFile(
                                        t.fields.sslKeystorePath,
                                        ["p12", "pfx", "jks", "keystore"],
                                        "Keystore",
                                        false,
                                      );
                                      if (picked) update({ sslKeystorePath: picked });
                                    }}
                                  >
                                    {t.browse}
                                  </button>
                                ) : null}
                              </div>
                            </div>
                            <div className="field">
                              <label className="field-label">{t.fields.sslKeystorePass}</label>
                              <input
                                type="text"
                                className="mono"
                                value={draft.sslKeystorePass}
                                placeholder="changeit"
                                onChange={(e) => update({ sslKeystorePass: e.target.value })}
                              />
                            </div>
                            <div className="field full">
                              <label className="field-label">{t.fields.sslKeystoreAlias}</label>
                              <input
                                type="text"
                                className="mono"
                                value={draft.sslKeystoreAlias}
                                placeholder="tomcat"
                                onChange={(e) => update({ sslKeystoreAlias: e.target.value })}
                              />
                            </div>
                          </>
                        ) : null}

                        <div className="field">
                          <label className="field-label">{t.fields.uriEncoding}</label>
                          <input
                            type="text"
                            className="mono"
                            value={draft.uriEncoding}
                            onChange={(e) => update({ uriEncoding: e.target.value })}
                          />
                        </div>

                        <div className="field">
                          <label className="field-label">{t.fields.cacheMaxSize}</label>
                          <input
                            type="number"
                            min={1024}
                            value={draft.cacheMaxSize}
                            onChange={(e) => update({ cacheMaxSize: Number(e.target.value) || 0 })}
                          />
                        </div>
                      </div>

                      <div className="checkbox-grid" style={{ marginTop: 10 }}>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.deployTomcatApps}
                            onChange={(e) => update({ deployTomcatApps: e.target.checked })}
                          />
                          {t.fields.deployTomcatApps}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.preserveSessions}
                            onChange={(e) => update({ preserveSessions: e.target.checked })}
                          />
                          {t.fields.preserveSessions}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.reloadable}
                            onChange={(e) => update({ reloadable: e.target.checked })}
                          />
                          {t.fields.reloadable}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.openBrowser}
                            onChange={(e) => update({ openBrowser: e.target.checked })}
                          />
                          {t.fields.openBrowserOpt}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.cleanWorkDir}
                            onChange={(e) => update({ cleanWorkDir: e.target.checked })}
                          />
                          {t.fields.cleanWorkDir}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.includeProvided}
                            onChange={(e) => update({ includeProvided: e.target.checked })}
                          />
                          {t.fields.includeProvided}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.allowLinking}
                            onChange={(e) => update({ allowLinking: e.target.checked })}
                          />
                          {t.fields.allowLinking}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.cachingAllowed}
                            onChange={(e) => update({ cachingAllowed: e.target.checked })}
                          />
                          {t.fields.cachingAllowed}
                        </label>
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={draft.preserveCustomConf}
                            onChange={(e) => update({ preserveCustomConf: e.target.checked })}
                          />
                          {t.fields.preserveCustomConf}
                        </label>
                      </div>

                      <div style={{ marginTop: 10 }}>
                        <div className="field-label" style={{ marginBottom: 6 }}>
                          <span>{t.fields.extraClasspath}</span>
                          <button
                            type="button"
                            className="btn sm"
                            onClick={() => update({ extraClasspath: [...draft.extraClasspath, ""] })}
                          >
                            {t.fields.addClasspath}
                          </button>
                        </div>
                        <div className="kv-list">
                          {draft.extraClasspath.map((entry, idx) => (
                            <div className="cp-row" key={idx}>
                              <input
                                type="text"
                                className="mono"
                                value={entry}
                                onChange={(e) => {
                                  const next = [...draft.extraClasspath];
                                  next[idx] = e.target.value;
                                  update({ extraClasspath: next });
                                }}
                              />
                              <button
                                type="button"
                                className="btn sm danger"
                                onClick={() =>
                                  update({
                                    extraClasspath: draft.extraClasspath.filter((_, i) => i !== idx),
                                  })
                                }
                              >
                                ✕
                              </button>
                            </div>
                          ))}
                        </div>
                      </div>
                    </div>
                  ) : null}
                </div>

                {/* Multi-Deployment Table (Directory, Exploded, WAR, Artifact) */}
                <div className="card">
                  <div className="field-label" style={{ marginBottom: 6 }}>
                    <span>{t.deploymentsSection.title}</span>
                    <span className="topbar-sub">
                      {activeDeployments.length} active / {draft.deployments.length} total
                    </span>
                  </div>

                  <div className="ide-table-wrap">
                    <div className="ide-toolbar">
                      <button
                        type="button"
                        className="btn sm primary"
                        onClick={() => openNewDeploymentModal("directory")}
                      >
                        {t.deploymentsSection.addDirectory}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        onClick={() => openNewDeploymentModal("exploded")}
                      >
                        {t.deploymentsSection.addExploded}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        onClick={() => openNewDeploymentModal("war")}
                      >
                        {t.deploymentsSection.addWar}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        onClick={() => openNewDeploymentModal("artifact")}
                      >
                        {t.deploymentsSection.addArtifact}
                      </button>
                      <span className="spacer" />
                      <button
                        type="button"
                        className="btn sm"
                        disabled={!draft.deployments[selectedDepIdx]}
                        onClick={() => {
                          const d = draft.deployments[selectedDepIdx];
                          if (d) setDepModal({ index: selectedDepIdx, dep: { ...d } });
                        }}
                      >
                        ✎ {t.deploymentsSection.edit}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        disabled={selectedDepIdx <= 0}
                        onClick={() => moveDeployment(selectedDepIdx, -1)}
                      >
                        ▲
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        disabled={
                          selectedDepIdx < 0 || selectedDepIdx >= draft.deployments.length - 1
                        }
                        onClick={() => moveDeployment(selectedDepIdx, 1)}
                      >
                        ▼
                      </button>
                      <button
                        type="button"
                        className="btn sm danger"
                        disabled={!draft.deployments[selectedDepIdx]}
                        onClick={() => {
                          const next = draft.deployments.filter((_, i) => i !== selectedDepIdx);
                          update({ deployments: next });
                          setSelectedDepIdx(Math.max(0, selectedDepIdx - 1));
                        }}
                      >
                        -
                      </button>
                    </div>

                    {draft.deployments.length === 0 ? (
                      <div className="empty-state" style={{ border: "none" }}>
                        {t.deploymentsSection.empty}
                      </div>
                    ) : (
                      <table className="ide-table">
                        <thead>
                          <tr>
                            <th style={{ width: 52 }}>{t.deploymentsSection.colActive}</th>
                            <th>{t.deploymentsSection.colName}</th>
                            <th style={{ width: 90 }}>{t.deploymentsSection.colType}</th>
                            <th>{t.deploymentsSection.colContextPath}</th>
                          </tr>
                        </thead>
                        <tbody>
                          {draft.deployments.map((dep, idx) => (
                            <tr
                              key={dep.id}
                              className={selectedDepIdx === idx ? "selected" : ""}
                              style={{ cursor: "pointer" }}
                              onClick={() => setSelectedDepIdx(idx)}
                              onDoubleClick={() => setDepModal({ index: idx, dep: { ...dep } })}
                            >
                              <td>
                                <input
                                  type="checkbox"
                                  checked={dep.active}
                                  onChange={(e) => {
                                    const next = [...draft.deployments];
                                    next[idx] = { ...dep, active: e.target.checked };
                                    update({ deployments: next });
                                  }}
                                />
                              </td>
                              <td>
                                <div>
                                  <strong>{dep.name || dep.sourcePath}</strong>
                                </div>
                                <div className="topbar-sub mono">{dep.sourcePath}</div>
                              </td>
                              <td>
                                <span className="badge pro">{dep.kind}</span>
                              </td>
                              <td className="mono">{dep.contextPath}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                  </div>
                </div>

                {/* Before Launch Task List */}
                <div className="card">
                  <div className="field-label" style={{ marginBottom: 6 }}>
                    <span>{t.beforeLaunchSection.title}</span>
                  </div>
                  <div className="ide-table-wrap">
                    <div className="ide-toolbar">
                      <button
                        type="button"
                        className="btn sm"
                        onClick={() =>
                          setTaskModal({
                            index: -1,
                            task: {
                              id: `task-${Date.now()}`,
                              enabled: true,
                              kind: "auto-build",
                              label: "Build",
                              modulePath: draft.deployments[0]?.modulePath ?? ".",
                              goalOrTask: "",
                            },
                          })
                        }
                      >
                        {t.beforeLaunchSection.addTask}
                      </button>
                      <span className="spacer" />
                      <button
                        type="button"
                        className="btn sm"
                        disabled={!draft.beforeLaunchTasks[selectedTaskIdx]}
                        onClick={() => {
                          const task = draft.beforeLaunchTasks[selectedTaskIdx];
                          if (task) setTaskModal({ index: selectedTaskIdx, task: { ...task } });
                        }}
                      >
                        ✎ {t.beforeLaunchSection.edit}
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        disabled={selectedTaskIdx <= 0}
                        onClick={() => moveTask(selectedTaskIdx, -1)}
                      >
                        ▲
                      </button>
                      <button
                        type="button"
                        className="btn sm"
                        disabled={
                          selectedTaskIdx < 0 ||
                          selectedTaskIdx >= draft.beforeLaunchTasks.length - 1
                        }
                        onClick={() => moveTask(selectedTaskIdx, 1)}
                      >
                        ▼
                      </button>
                      <button
                        type="button"
                        className="btn sm danger"
                        disabled={!draft.beforeLaunchTasks[selectedTaskIdx]}
                        onClick={() => {
                          const next = draft.beforeLaunchTasks.filter(
                            (_, i) => i !== selectedTaskIdx,
                          );
                          update({ beforeLaunchTasks: next });
                          setSelectedTaskIdx(Math.max(0, selectedTaskIdx - 1));
                        }}
                      >
                        -
                      </button>
                    </div>

                    {draft.beforeLaunchTasks.length === 0 ? (
                      <div className="empty-state" style={{ border: "none", padding: 12 }}>
                        {t.beforeLaunchSection.empty}
                      </div>
                    ) : (
                      <table className="ide-table">
                        <tbody>
                          {draft.beforeLaunchTasks.map((task, idx) => (
                            <tr
                              key={task.id}
                              className={selectedTaskIdx === idx ? "selected" : ""}
                              style={{ cursor: "pointer" }}
                              onClick={() => setSelectedTaskIdx(idx)}
                              onDoubleClick={() => setTaskModal({ index: idx, task: { ...task } })}
                            >
                              <td style={{ width: 32 }}>
                                <input
                                  type="checkbox"
                                  checked={task.enabled}
                                  onChange={(e) => {
                                    const next = [...draft.beforeLaunchTasks];
                                    next[idx] = { ...task, enabled: e.target.checked };
                                    update({ beforeLaunchTasks: next });
                                  }}
                                />
                              </td>
                              <td>
                                <strong>{task.label || task.kind}</strong>{" "}
                                <span className="topbar-sub mono">
                                  ({task.kind}
                                  {task.goalOrTask ? `: ${task.goalOrTask}` : ""})
                                </span>
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                  </div>
                </div>
              </>
            )}
          </>
        )}
      </div>

      {/* Add/Edit Deployment Modal */}
      {depModal && draft ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <div className="modal-header">
              <span>
                {depModal.index >= 0
                  ? t.deploymentsSection.modalEditTitle
                  : t.deploymentsSection.modalAddTitle}
              </span>
              <button type="button" className="btn sm" onClick={() => setDepModal(null)}>
                ✕
              </button>
            </div>

            {detectedArtifacts.length > 0 ? (
              <div className="field" style={{ marginBottom: 10 }}>
                <label className="field-label">{t.deploymentsSection.quickPickLabel}</label>
                <div className="chip-row">
                  {detectedArtifacts.map((art) => (
                    <button
                      key={art.id}
                      type="button"
                      className="btn sm"
                      onClick={() =>
                        setDepModal({
                          ...depModal,
                          dep: {
                            ...depModal.dep,
                            kind: art.kind,
                            name: art.name,
                            sourcePath: art.sourcePath,
                            contextPath: art.suggestedContextPath,
                            modulePath: art.modulePath,
                            moduleKey: art.moduleKey,
                            artifactId: art.id,
                          },
                        })
                      }
                    >
                      [{art.kind}] {art.name} ({art.suggestedContextPath})
                    </button>
                  ))}
                </div>
              </div>
            ) : null}

            <div className="form-grid">
              <div className="field">
                <label className="field-label">{t.deploymentsSection.colType}</label>
                <select
                  value={depModal.dep.kind}
                  onChange={(e) =>
                    setDepModal({
                      ...depModal,
                      dep: { ...depModal.dep, kind: e.target.value as DeploymentKind },
                    })
                  }
                >
                  <option value="directory">Directory (Zero-WAR)</option>
                  <option value="exploded">Exploded Directory</option>
                  <option value="war">WAR File (.war)</option>
                  <option value="artifact">IntelliJ Artifact</option>
                </select>
              </div>
              <div className="field">
                <label className="field-label">{t.deploymentsSection.colName}</label>
                <input
                  type="text"
                  value={depModal.dep.name}
                  onChange={(e) =>
                    setDepModal({ ...depModal, dep: { ...depModal.dep, name: e.target.value } })
                  }
                />
              </div>

              <div className="field full">
                <label className="field-label">{t.deploymentsSection.sourcePath}</label>
                <div className="input-row">
                  <input
                    type="text"
                    className="mono"
                    value={depModal.dep.sourcePath}
                    onChange={(e) =>
                      setDepModal({
                        ...depModal,
                        dep: { ...depModal.dep, sourcePath: e.target.value },
                      })
                    }
                  />
                  <button
                    type="button"
                    className="btn sm"
                    onClick={async () => {
                      const p = await onBrowseDir(
                        t.deploymentsSection.sourcePath,
                        draft.projectRoot,
                        true,
                      );
                      if (p) {
                        setDepModal({
                          ...depModal,
                          dep: { ...depModal.dep, sourcePath: p },
                        });
                      }
                    }}
                  >
                    {t.deploymentsSection.browseDir}
                  </button>
                  {onBrowseFile ? (
                    <button
                      type="button"
                      className="btn sm"
                      onClick={async () => {
                        const p = await onBrowseFile(
                          t.deploymentsSection.sourcePath,
                          ["war", "xml"],
                          "Webapp Archive / Context",
                          true,
                        );
                        if (p) {
                          setDepModal({
                            ...depModal,
                            dep: { ...depModal.dep, sourcePath: p },
                          });
                        }
                      }}
                    >
                      {t.browseFile}
                    </button>
                  ) : null}
                  <button
                    type="button"
                    className="btn sm"
                    onClick={async () => {
                      const startDir = draft.projectRoot || ".";
                      const listed = await onListFilesInDir(startDir, ".war,.xml");
                      setFilePicker(listed);
                    }}
                  >
                    {t.deploymentsSection.pickFileInDir}
                  </button>
                </div>
              </div>

              <div className="field">
                <label className="field-label">
                  <span>{t.deploymentsSection.colContextPath}</span>
                  <span className="topbar-sub">
                    {formatDeploymentUrl(draft, depModal.dep.contextPath)}
                  </span>
                </label>
                <input
                  type="text"
                  className="mono"
                  value={depModal.dep.contextPath}
                  onChange={(e) =>
                    setDepModal({
                      ...depModal,
                      dep: { ...depModal.dep, contextPath: e.target.value },
                    })
                  }
                />
              </div>

              <div className="field">
                <label className="field-label">{t.deploymentsSection.modulePath}</label>
                <input
                  type="text"
                  className="mono"
                  list="stp-modules"
                  value={depModal.dep.modulePath}
                  onChange={(e) =>
                    setDepModal({
                      ...depModal,
                      dep: { ...depModal.dep, modulePath: e.target.value },
                    })
                  }
                />
                <datalist id="stp-modules">
                  {modulePaths.map((m) => (
                    <option key={m} value={m} />
                  ))}
                </datalist>
              </div>

              <div className="field full">
                <label className="field-label">{t.deploymentsSection.contextXmlPath}</label>
                <div className="input-row">
                  <input
                    type="text"
                    className="mono"
                    value={depModal.dep.contextXmlPath}
                    placeholder={t.deploymentsSection.contextXmlPlaceholder}
                    onChange={(e) =>
                      setDepModal({
                        ...depModal,
                        dep: { ...depModal.dep, contextXmlPath: e.target.value },
                      })
                    }
                  />
                  {onBrowseFile ? (
                    <button
                      type="button"
                      className="btn sm"
                      onClick={async () => {
                        const picked = await onBrowseFile(
                          t.deploymentsSection.contextXmlPath,
                          ["xml"],
                          "XML",
                          true,
                        );
                        if (picked) {
                          setDepModal({
                            ...depModal,
                            dep: { ...depModal.dep, contextXmlPath: picked },
                          });
                        }
                      }}
                    >
                      {t.browse}
                    </button>
                  ) : null}
                </div>
              </div>
            </div>

            {filePicker ? (
              <div className="card" style={{ marginTop: 10 }}>
                <div className="field-label" style={{ marginBottom: 6 }}>
                  <span className="mono">{filePicker.dir}</span>
                  <button
                    type="button"
                    className="link-btn"
                    onClick={async () => {
                      const parent = filePicker.dir.replace(/[/\\][^/\\]+$/, "") || "/";
                      const listed = await onListFilesInDir(parent, ".war,.xml");
                      setFilePicker(listed);
                    }}
                  >
                    ↑ Parent
                  </button>
                </div>
                <div style={{ maxHeight: 150, overflowY: "auto" }}>
                  {filePicker.entries.map((entry) => (
                    <div
                      key={entry.path}
                      className="sidebar-item"
                      style={{ padding: "3px 6px" }}
                      onClick={async () => {
                        if (entry.isDir) {
                          const listed = await onListFilesInDir(entry.path, ".war,.xml");
                          setFilePicker(listed);
                        } else {
                          const rel =
                            draft.projectRoot && entry.path.startsWith(draft.projectRoot + "/")
                              ? entry.path.slice(draft.projectRoot.length + 1)
                              : entry.path;
                          setDepModal({
                            ...depModal,
                            dep: {
                              ...depModal.dep,
                              name: entry.name,
                              sourcePath: rel,
                              kind: entry.name.toLowerCase().endsWith(".war")
                                ? "war"
                                : depModal.dep.kind,
                            },
                          });
                          setFilePicker(null);
                        }
                      }}
                    >
                      <span className="mono">
                        {entry.isDir ? `📁 ${entry.name}` : `📦 ${entry.name}`}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            ) : null}

            <div className="modal-footer">
              <button
                type="button"
                className="btn"
                onClick={() => {
                  setDepModal(null);
                  setFilePicker(null);
                }}
              >
                {t.deploymentsSection.cancel}
              </button>
              <button
                type="button"
                className="btn primary"
                disabled={!depModal.dep.sourcePath.trim()}
                onClick={() => {
                  const next = [...draft.deployments];
                  if (depModal.index >= 0) {
                    next[depModal.index] = depModal.dep;
                  } else {
                    next.push(depModal.dep);
                    setSelectedDepIdx(next.length - 1);
                  }
                  update({ deployments: next });
                  setDepModal(null);
                  setFilePicker(null);
                }}
              >
                {t.deploymentsSection.apply}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {/* Add/Edit Before-Launch Task Modal */}
      {taskModal && draft ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <div className="modal-header">
              <span>{t.beforeLaunchSection.title}</span>
              <button type="button" className="btn sm" onClick={() => setTaskModal(null)}>
                ✕
              </button>
            </div>
            <div className="form-grid">
              <div className="field full">
                <label className="field-label">Task Type</label>
                <select
                  value={taskModal.task.kind}
                  onChange={(e) => {
                    const kind = e.target.value as BeforeLaunchTaskKind;
                    const defaultLabel =
                      kind === "auto-build"
                        ? "Build"
                        : kind === "maven-goal"
                          ? "Maven compile"
                          : kind === "gradle-task"
                            ? "Gradle classes"
                            : "Clean work/";
                    setTaskModal({
                      ...taskModal,
                      task: { ...taskModal.task, kind, label: defaultLabel },
                    });
                  }}
                >
                  <option value="auto-build">{t.beforeLaunchSection.kindAuto}</option>
                  <option value="maven-goal">{t.beforeLaunchSection.kindMaven}</option>
                  <option value="gradle-task">{t.beforeLaunchSection.kindGradle}</option>
                  <option value="clean-work">{t.beforeLaunchSection.kindClean}</option>
                </select>
              </div>
              <div className="field">
                <label className="field-label">{t.fields.name}</label>
                <input
                  type="text"
                  value={taskModal.task.label}
                  onChange={(e) =>
                    setTaskModal({ ...taskModal, task: { ...taskModal.task, label: e.target.value } })
                  }
                />
              </div>
              <div className="field">
                <label className="field-label">{t.beforeLaunchSection.moduleLabel}</label>
                <input
                  type="text"
                  className="mono"
                  value={taskModal.task.modulePath}
                  onChange={(e) =>
                    setTaskModal({
                      ...taskModal,
                      task: { ...taskModal.task, modulePath: e.target.value },
                    })
                  }
                />
              </div>
              {taskModal.task.kind === "maven-goal" || taskModal.task.kind === "gradle-task" ? (
                <div className="field full">
                  <label className="field-label">{t.beforeLaunchSection.goalLabel}</label>
                  <input
                    type="text"
                    className="mono"
                    value={taskModal.task.goalOrTask}
                    placeholder={
                      taskModal.task.kind === "maven-goal"
                        ? "compile or package -DskipTests"
                        : "classes or war"
                    }
                    onChange={(e) =>
                      setTaskModal({
                        ...taskModal,
                        task: { ...taskModal.task, goalOrTask: e.target.value },
                      })
                    }
                  />
                </div>
              ) : null}
            </div>
            <div className="modal-footer">
              <button type="button" className="btn" onClick={() => setTaskModal(null)}>
                {t.deploymentsSection.cancel}
              </button>
              <button
                type="button"
                className="btn primary"
                onClick={() => {
                  const next = [...draft.beforeLaunchTasks];
                  if (taskModal.index >= 0) {
                    next[taskModal.index] = taskModal.task;
                  } else {
                    next.push(taskModal.task);
                    setSelectedTaskIdx(next.length - 1);
                  }
                  update({ beforeLaunchTasks: next });
                  setTaskModal(null);
                }}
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

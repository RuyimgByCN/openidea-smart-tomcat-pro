import { useEffect, useState } from "react";
import { applyHostTheme, bridge } from "./bridge";
import { ConfigEditor } from "./components/ConfigEditor";
import { DownloadTomcatModal } from "./components/DownloadTomcatModal";
import { HttpsWizardModal } from "./components/HttpsWizardModal";
import { PreviewTab } from "./components/PreviewTab";
import { ServersTab } from "./components/ServersTab";
import { detectUiLocale, getMessages } from "./i18n";
import {
  DEMO_SNAPSHOT,
  type ConfigPreview,
  type FileEntryItem,
  type HttpsSetupResult,
  type HttpsStatus,
  type LogsResult,
  type MainTabKey,
  type SmartTomcatProConfig,
  type TomcatReleaseEntry,
  type TomcatUser,
  type UiSnapshot,
} from "./types";

function parseTab(raw?: string): MainTabKey {
  if (raw === "servers" || raw === "preview") {
    return raw;
  }
  return "config";
}

export function App() {
  const [viewId, setViewId] = useState<string>("smart-tomcat-pro");
  const [snapshot, setSnapshot] = useState<UiSnapshot>(DEMO_SNAPSHOT);
  const [locale, setLocale] = useState(() => detectUiLocale());
  const [tab, setTab] = useState<MainTabKey>("config");
  const [selectedConfigId, setSelectedConfigId] = useState<string>(
    DEMO_SNAPSHOT.configs[0]?.id ?? "",
  );
  const [selectedServerId, setSelectedServerId] = useState<string>(
    DEMO_SNAPSHOT.servers[0]?.id ?? "",
  );
  const [livePreviews, setLivePreviews] = useState<Record<string, ConfigPreview>>({});
  const [logsByConfig, setLogsByConfig] = useState<Record<string, LogsResult>>({});
  const [busy, setBusy] = useState(false);
  const [banner, setBanner] = useState<{ kind: "error" | "info"; text: string } | null>(null);
  const [downloadModalOpen, setDownloadModalOpen] = useState(false);
  const [httpsWizardCtx, setHttpsWizardCtx] = useState<{
    keystorePath: string;
    keystorePass: string;
    keystoreAlias: string;
    onApply: (patch: Partial<SmartTomcatProConfig>) => void;
  } | null>(null);

  const t = getMessages(locale);

  const applyPendingAction = (
    extra: Record<string, unknown> | undefined,
    snap: UiSnapshot,
  ) => {
    if (!extra) return;
    if (typeof extra.configId === "string") {
      setSelectedConfigId(extra.configId);
    }
    if (typeof extra.serverId === "string") {
      setSelectedServerId(extra.serverId);
    }
    if (extra.openDownloadModal === true) {
      setTab("servers");
      setDownloadModalOpen(true);
    }
    if (extra.openHttpsWizard === true) {
      const targetCfg =
        snap.configs.find((c) => c.id === selectedConfigId) ?? snap.configs[0] ?? null;
      if (targetCfg) {
        setHttpsWizardCtx({
          keystorePath: targetCfg.sslKeystorePath,
          keystorePass: targetCfg.sslKeystorePass,
          keystoreAlias: targetCfg.sslKeystoreAlias,
          onApply: (patch) => {
            void handleSaveConfig({ ...targetCfg, ...patch });
          },
        });
      }
    }
  };

  useEffect(() => {
    const hostApi = typeof window !== "undefined" ? window.openidea : undefined;
    applyHostTheme(hostApi?.theme);
    hostApi?.onThemeChange?.((theme) => applyHostTheme(theme));

    const off = bridge.onPush((msg) => {
      if (msg.op === "snapshot" || msg.op === "open-tab") {
        if (typeof msg.locale === "string") {
          setLocale(detectUiLocale(msg.locale));
        }
        if (msg.snapshot && typeof msg.snapshot === "object") {
          const next = msg.snapshot as UiSnapshot;
          setSnapshot(next);
          setSelectedConfigId((cur) =>
            next.configs.some((c) => c.id === cur) ? cur : (next.configs[0]?.id ?? ""),
          );
          setSelectedServerId((cur) =>
            next.servers.some((s) => s.id === cur) ? cur : (next.servers[0]?.id ?? ""),
          );
          if (msg.op === "open-tab") {
            setTab(parseTab(typeof msg.tab === "string" ? msg.tab : undefined));
            applyPendingAction(msg.extra as Record<string, unknown> | undefined, next);
          }
        }
      }
    });

    void bridge
      .requestInit()
      .then((init) => {
        if (typeof init.view === "string" && init.view) {
          setViewId(init.view);
        }
        setLocale(detectUiLocale(init.locale));
        setSnapshot(init.snapshot);
        const firstCfg = init.snapshot.configs[0]?.id ?? "";
        const firstSrv = init.snapshot.servers[0]?.id ?? "";
        const extraCfg = init.pending?.extra?.configId;
        const extraSrv = init.pending?.extra?.serverId;
        setSelectedConfigId(typeof extraCfg === "string" ? extraCfg : firstCfg);
        setSelectedServerId(typeof extraSrv === "string" ? extraSrv : firstSrv);
        if (init.pending?.tab) {
          setTab(parseTab(init.pending.tab));
        }
        applyPendingAction(init.pending?.extra, init.snapshot);
      })
      .catch((err: unknown) => {
        setBanner({
          kind: "error",
          text: err instanceof Error ? err.message : String(err),
        });
      });

    return () => {
      off();
    };
  }, []);

  const activeConfig =
    snapshot.configs.find((c) => c.id === selectedConfigId) ?? snapshot.configs[0] ?? null;
  const activePreview = activeConfig
    ? (livePreviews[activeConfig.id] ?? snapshot.previews[activeConfig.id] ?? null)
    : null;
  const activeLogs = activeConfig ? (logsByConfig[activeConfig.id] ?? null) : null;

  const runRpc = async <T,>(fn: () => Promise<T>): Promise<T | null> => {
    setBusy(true);
    setBanner(null);
    try {
      return await fn();
    } catch (err: unknown) {
      setBanner({
        kind: "error",
        text: err instanceof Error ? err.message : String(err),
      });
      return null;
    } finally {
      setBusy(false);
    }
  };

  const applySnapshot = (next: UiSnapshot) => {
    setSnapshot(next);
    setSelectedConfigId((cur) =>
      next.configs.some((c) => c.id === cur) ? cur : (next.configs[0]?.id ?? ""),
    );
    setSelectedServerId((cur) =>
      next.servers.some((s) => s.id === cur) ? cur : (next.servers[0]?.id ?? ""),
    );
  };

  const handleRefreshAll = async () => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("refreshAll"));
    if (next) applySnapshot(next);
  };

  const handleCreateConfig = async () => {
    const res = await runRpc(() =>
      bridge.rpc<{ config: SmartTomcatProConfig; snapshot: UiSnapshot }>("createConfig"),
    );
    if (res) {
      applySnapshot(res.snapshot);
      setSelectedConfigId(res.config.id);
    }
  };

  const handleImportIdeaConfigs = async () => {
    const res = await runRpc(() =>
      bridge.rpc<{ imported: number; snapshot: UiSnapshot }>("importIdeaConfigs"),
    );
    if (res) {
      applySnapshot(res.snapshot);
      setBanner({
        kind: "info",
        text: res.imported > 0 ? `${t.importedCount} ${res.imported}` : t.importedNone,
      });
    }
  };

  const handleSaveConfig = async (cfg: SmartTomcatProConfig) => {
    const res = await runRpc(() =>
      bridge.rpc<{ config: SmartTomcatProConfig; snapshot: UiSnapshot }>("saveConfig", {
        config: cfg,
      }),
    );
    if (res) {
      applySnapshot(res.snapshot);
      setSelectedConfigId(res.config.id);
      setBanner({ kind: "info", text: t.saved });
    }
  };

  const handleDuplicateConfig = async (configId: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ config: SmartTomcatProConfig; snapshot: UiSnapshot }>("duplicateConfig", {
        configId,
      }),
    );
    if (res) {
      applySnapshot(res.snapshot);
      setSelectedConfigId(res.config.id);
    }
  };

  const handleDeleteConfig = async (configId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("deleteConfig", { configId }));
    if (next) applySnapshot(next);
  };

  const handleRunConfig = async (configId: string, debug: boolean) => {
    const res = await runRpc(() =>
      bridge.rpc<{ operationId: string; snapshot: UiSnapshot }>("runConfig", {
        configId,
        debug,
      }),
    );
    if (res) applySnapshot(res.snapshot);
  };

  const handleStopConfig = async (configId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("stopConfig", { configId }));
    if (next) applySnapshot(next);
  };

  const handleRestartConfig = async (configId: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ operationId: string; snapshot: UiSnapshot }>("restartConfig", { configId }),
    );
    if (res) applySnapshot(res.snapshot);
  };

  const handleBuildBeforeLaunch = async (configId: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ build: { ok: boolean; command: string } }>("buildBeforeLaunch", { configId }),
    );
    if (res) {
      setBanner({
        kind: "info",
        text: res.build.command ? `${t.buildSuccess} (${res.build.command})` : t.buildSuccess,
      });
    }
  };

  const handleOpenBrowser = async (configId: string, contextPath?: string) => {
    await runRpc(() => bridge.rpc("openBrowser", { configId, contextPath }));
  };

  const handleBrowseDir = async (
    title: string,
    initial: string,
    relative: boolean,
  ): Promise<string | null> => {
    const res = await runRpc(() =>
      bridge.rpc<{ path: string | null }>("browseDirectory", { title, initial, relative }),
    );
    return res?.path ?? null;
  };

  const handleBrowseFile = async (
    title: string,
    extensions: string[],
    filterName: string,
    relative: boolean,
  ): Promise<string | null> => {
    const res = await runRpc(() =>
      bridge.rpc<{ path: string | null }>("browseFile", {
        title,
        extensions,
        filterName,
        relative,
      }),
    );
    return res?.path ?? null;
  };

  const handleOpenInRunConfigs = async (configId: string) => {
    await runRpc(() => bridge.rpc("openInRunConfigs", { configId }));
  };

  const handleOpenSettings = async () => {
    await runRpc(() => bridge.rpc("openSettings", {}));
  };

  const handleListFilesInDir = async (
    dir: string,
    ext?: string,
  ): Promise<{ dir: string; entries: FileEntryItem[] }> => {
    const res = await runRpc(() =>
      bridge.rpc<{ dir: string; entries: FileEntryItem[] }>("listFilesInDir", { dir, ext }),
    );
    return res ?? { dir, entries: [] };
  };

  const handleDetectServers = async () => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("detectServers"));
    if (next) applySnapshot(next);
  };

  const handleDetectJdks = async () => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("detectJdks"));
    if (next) applySnapshot(next);
  };

  const handleAddServer = async (path?: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ server: { id: string }; snapshot: UiSnapshot }>(
        "addServer",
        path ? { path } : {},
      ),
    );
    if (res) {
      applySnapshot(res.snapshot);
      setSelectedServerId(res.server.id);
    }
  };

  const handleUpdateServerName = async (serverId: string, name: string) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("updateServer", { serverId, name }),
    );
    if (next) applySnapshot(next);
  };

  const handleSetDefaultServer = async (serverId: string) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("setDefaultServer", { serverId }),
    );
    if (next) applySnapshot(next);
  };

  const handleDeleteServer = async (serverId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("deleteServer", { serverId }));
    if (next) applySnapshot(next);
  };

  const handleReloadUsers = async (serverId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("reloadServerUsers", { serverId }));
    if (next) applySnapshot(next);
  };

  const handleSaveManagedUsers = async (serverId: string, managedUsers: TomcatUser[]) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("saveServerUsers", { serverId, managedUsers }),
    );
    if (next) applySnapshot(next);
  };

  const handleListTomcatVersions = async (): Promise<TomcatReleaseEntry[]> => {
    const res = await bridge.rpc<{ versions: TomcatReleaseEntry[] }>("listTomcatVersions");
    return res.versions;
  };

  const handleDownloadTomcat = async (version: string, installDir: string) => {
    const res = await bridge.rpc<{
      server: { id: string; name: string };
      snapshot: UiSnapshot;
    }>("downloadTomcat", { version, installDir }, 120000);
    applySnapshot(res.snapshot);
    setSelectedServerId(res.server.id);
    setBanner({ kind: "info", text: `Installed ${res.server.name}` });
  };

  const handleInspectHttpsStatus = async (keystorePath: string): Promise<HttpsStatus> => {
    const res = await bridge.rpc<{ status: HttpsStatus }>("httpsStatus", { keystorePath });
    return res.status;
  };

  const handleSetupHttps = async (
    mode: "mkcert" | "local-ca",
    keystorePath: string,
    password: string,
  ): Promise<HttpsSetupResult> => {
    const res = await bridge.rpc<{ setup: HttpsSetupResult }>("httpsSetup", {
      mode,
      keystorePath,
      password,
    });
    return res.setup;
  };

  const handleDismissTip = async () => {
    await runRpc(() => bridge.rpc("dismissConfigureTip"));
    setSnapshot((prev) => ({ ...prev, configureTipDismissed: true }));
  };

  const handleRefreshPreview = async (configId: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ preview: ConfigPreview; portsSummary: string }>("previewConfig", {
        configId,
      }),
    );
    if (res) {
      setLivePreviews((prev) => ({
        ...prev,
        [configId]: { ...res.preview, portsSummary: res.portsSummary },
      }));
    }
  };

  const handleOpenConfigFile = async (
    configId: string,
    target: "server.xml" | "context.xml" | "tomcat-users.xml",
    contextFileName?: string,
  ) => {
    await runRpc(() =>
      bridge.rpc("openConfigFile", { configId, target, contextFileName }),
    );
  };

  const handleCleanCache = async (configId: string) => {
    const res = await runRpc(() => bridge.rpc("cleanCache", { configId }));
    if (res) {
      setLogsByConfig((prev) => {
        const next = { ...prev };
        delete next[configId];
        return next;
      });
      setBanner({ kind: "info", text: t.previewTab.cleanCache });
    }
  };

  const handleReadLogs = async (
    configId: string,
    file: string,
    tail: number,
    clear: boolean,
  ) => {
    const res = await runRpc(() =>
      bridge.rpc<{ logs: LogsResult }>("readLogs", { configId, file, tail, clear }),
    );
    if (res) {
      setLogsByConfig((prev) => ({ ...prev, [configId]: res.logs }));
    }
  };

  const handleOpenLogFile = async (path: string) => {
    await runRpc(() => bridge.rpc("openLogFile", { path }));
  };

  const handleCopyText = async (text: string) => {
    await runRpc(() => bridge.rpc("copyText", { text }));
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-title">
          <span>{t.appTitle}</span>
          <span className="pro-pill">{t.proBadge}</span>
          {snapshot.projectName ? (
            <span className="topbar-sub">
              {snapshot.projectName} · {snapshot.buildTool}
            </span>
          ) : null}
        </div>
        <button type="button" className="btn sm" onClick={() => void handleRefreshAll()} disabled={busy}>
          ↻ {t.refresh}
        </button>
        <button type="button" className="btn sm" onClick={() => void handleOpenSettings()} disabled={busy}>
          ⚙ {t.settings}
        </button>
      </header>

      <nav className="tabs">
        {(["config", "servers", "preview"] as MainTabKey[]).map((key) => (
          <button
            type="button"
            key={key}
            className={`tab-btn ${tab === key ? "active" : ""}`}
            onClick={() => setTab(key)}
          >
            {t.tabs[key]}
          </button>
        ))}
      </nav>

      <main className="content">
        {banner ? (
          <div className={`banner ${banner.kind}`}>
            <span>{banner.text}</span>
            <button type="button" className="link-btn" onClick={() => setBanner(null)}>
              ✕
            </button>
          </div>
        ) : null}

        {viewId === "server-manager" ? (
          <ServersTab
            t={t}
            servers={snapshot.servers}
            selectedServerId={selectedServerId}
            onSelectServer={setSelectedServerId}
            busy={busy}
            onDetectServers={handleDetectServers}
            onAddServer={handleAddServer}
            onOpenDownloadModal={() => setDownloadModalOpen(true)}
            onUpdateServerName={handleUpdateServerName}
            onSetDefault={handleSetDefaultServer}
            onDeleteServer={handleDeleteServer}
            onReloadUsers={handleReloadUsers}
            onSaveManagedUsers={handleSaveManagedUsers}
          />
        ) : viewId === "https-wizard" ? (
          <HttpsWizardModal
            t={t}
            initialKeystorePath={activeConfig?.sslKeystorePath ?? ""}
            initialKeystorePass={activeConfig?.sslKeystorePass ?? "changeit"}
            initialKeystoreAlias={activeConfig?.sslKeystoreAlias ?? "tomcat"}
            busy={busy}
            onInspectStatus={handleInspectHttpsStatus}
            onSetupHttps={handleSetupHttps}
            onCopyText={handleCopyText}
            onApply={(patch) => {
              if (activeConfig) {
                void handleSaveConfig({ ...activeConfig, ...patch });
              }
            }}
            onClose={() => setViewId("smart-tomcat-pro")}
          />
        ) : null}

        {viewId !== "server-manager" && viewId !== "https-wizard" ? (
        <>
        {tab === "config" ? (
          <ConfigEditor
            t={t}
            configs={snapshot.configs}
            selectedId={selectedConfigId}
            onSelectConfig={setSelectedConfigId}
            servers={snapshot.servers}
            jdks={snapshot.jdks}
            sessions={snapshot.sessions}
            detectedArtifacts={snapshot.detectedArtifacts}
            modulePaths={snapshot.modulePaths}
            configureTipDismissed={snapshot.configureTipDismissed}
            activeLogs={activeLogs}
            busy={busy}
            onCreateConfig={handleCreateConfig}
            onImportIdeaConfigs={handleImportIdeaConfigs}
            onSaveConfig={handleSaveConfig}
            onDuplicateConfig={handleDuplicateConfig}
            onDeleteConfig={handleDeleteConfig}
            onRunConfig={handleRunConfig}
            onStopConfig={handleStopConfig}
            onRestartConfig={handleRestartConfig}
            onBuildBeforeLaunch={handleBuildBeforeLaunch}
            onOpenBrowser={handleOpenBrowser}
            onBrowseDir={handleBrowseDir}
            onBrowseFile={handleBrowseFile}
            onOpenInRunConfigs={handleOpenInRunConfigs}
            onListFilesInDir={handleListFilesInDir}
            onAddServerByBrowse={() => handleAddServer()}
            onDetectJdks={handleDetectJdks}
            onConfigureServer={(srvId) => {
              if (srvId) setSelectedServerId(srvId);
              setTab("servers");
            }}
            onDismissTip={handleDismissTip}
            onOpenHttpsWizard={(draftCfg, applyCb) =>
              setHttpsWizardCtx({
                keystorePath: draftCfg.sslKeystorePath,
                keystorePass: draftCfg.sslKeystorePass,
                keystoreAlias: draftCfg.sslKeystoreAlias,
                onApply: applyCb,
              })
            }
            onReadLogs={handleReadLogs}
            onOpenLogFile={handleOpenLogFile}
            onCopyText={handleCopyText}
          />
        ) : null}

        {tab === "servers" ? (
          <ServersTab
            t={t}
            servers={snapshot.servers}
            selectedServerId={selectedServerId}
            onSelectServer={setSelectedServerId}
            busy={busy}
            onDetectServers={handleDetectServers}
            onAddServer={handleAddServer}
            onOpenDownloadModal={() => setDownloadModalOpen(true)}
            onUpdateServerName={handleUpdateServerName}
            onSetDefault={handleSetDefaultServer}
            onDeleteServer={handleDeleteServer}
            onReloadUsers={handleReloadUsers}
            onSaveManagedUsers={handleSaveManagedUsers}
          />
        ) : null}

        {tab === "preview" ? (
          <PreviewTab
            t={t}
            config={activeConfig}
            preview={activePreview}
            busy={busy}
            onRefreshPreview={handleRefreshPreview}
            onCleanCache={handleCleanCache}
            onOpenConfigFile={handleOpenConfigFile}
            onCopyText={handleCopyText}
          />
        ) : null}
        </>
        ) : null}
      </main>

      {downloadModalOpen ? (
        <DownloadTomcatModal
          t={t}
          defaultInstallDir={snapshot.tomcatInstallDir}
          busy={busy}
          onListVersions={handleListTomcatVersions}
          onDownload={handleDownloadTomcat}
          onBrowseDir={handleBrowseDir}
          onClose={() => setDownloadModalOpen(false)}
        />
      ) : null}

      {httpsWizardCtx ? (
        <HttpsWizardModal
          t={t}
          initialKeystorePath={httpsWizardCtx.keystorePath}
          initialKeystorePass={httpsWizardCtx.keystorePass}
          initialKeystoreAlias={httpsWizardCtx.keystoreAlias}
          busy={busy}
          onInspectStatus={handleInspectHttpsStatus}
          onSetupHttps={handleSetupHttps}
          onCopyText={handleCopyText}
          onApply={(patch) => httpsWizardCtx.onApply(patch)}
          onClose={() => setHttpsWizardCtx(null)}
        />
      ) : null}
    </div>
  );
}

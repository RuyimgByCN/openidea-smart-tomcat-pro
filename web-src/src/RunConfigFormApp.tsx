import { useEffect, useRef, useState } from "react";
import {
  applyHostTheme,
  bridge,
  type RunConfigFormSnapshot,
  validateConfigFormErrors,
} from "./bridge";
import { ConfigEditor } from "./components/ConfigEditor";
import { DownloadTomcatModal } from "./components/DownloadTomcatModal";
import { HttpsWizardModal } from "./components/HttpsWizardModal";
import { ServersTab } from "./components/ServersTab";
import { detectUiLocale, getMessages } from "./i18n";
import { buildRunConfigPatch, hydrateConfigFromSnapshot } from "./runConfigCodec";
import {
  DEMO_SNAPSHOT,
  type FileEntryItem,
  type HttpsSetupResult,
  type HttpsStatus,
  type LogsResult,
  type SmartTomcatProConfig,
  type TomcatReleaseEntry,
  type TomcatUser,
  type UiSnapshot,
} from "./types";

const DEMO_RUN_CONFIG_SNAPSHOT: RunConfigFormSnapshot = {
  id: "user:demo-smart-tomcat-pro",
  name: "SmartTomcat Pro",
  kind: "plugin:ruyimg.smart-tomcat-pro:smart-tomcat-pro-config",
  typeId: "smart-tomcat-pro-config",
  command: "java",
  args: [],
  cwd: null,
  env: {},
  params: {},
  debugAdapter: "java-debug",
  isTest: false,
  allowParallel: false,
  emulateTerminal: false,
  stopCommand: null,
  detected: false,
  template: false,
  projectRoot: DEMO_SNAPSHOT.projectRoot,
};

export function RunConfigFormApp() {
  const [ui, setUi] = useState<UiSnapshot>(DEMO_SNAPSHOT);
  const [locale, setLocale] = useState(() => detectUiLocale());
  const [runSnap, setRunSnap] = useState<RunConfigFormSnapshot | null>(null);
  const [draft, setDraft] = useState<SmartTomcatProConfig | null>(null);
  const [formErrors, setFormErrors] = useState<Record<string, string>>({});
  const [logs, setLogs] = useState<LogsResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [banner, setBanner] = useState<{ kind: "error" | "info"; text: string } | null>(null);
  const [serversModalOpen, setServersModalOpen] = useState(false);
  const [selectedServerId, setSelectedServerId] = useState(
    () => DEMO_SNAPSHOT.servers[0]?.id ?? "",
  );
  const [downloadModalOpen, setDownloadModalOpen] = useState(false);
  const [httpsWizardCtx, setHttpsWizardCtx] = useState<{
    keystorePath: string;
    keystorePass: string;
    keystoreAlias: string;
    onApply: (patch: Partial<SmartTomcatProConfig>) => void;
  } | null>(null);

  const uiRef = useRef(ui);
  const runSnapRef = useRef<RunConfigFormSnapshot | null>(runSnap);
  const draftRef = useRef<SmartTomcatProConfig | null>(draft);
  const lastPatchedJsonRef = useRef<string>("");

  uiRef.current = ui;
  runSnapRef.current = runSnap;
  draftRef.current = draft;

  const t = getMessages(locale);

  const publishValidation = (
    cfg: SmartTomcatProConfig,
    snapshot: UiSnapshot,
    isTemplate: boolean,
  ) => {
    const errs = validateConfigFormErrors(cfg, snapshot.servers, isTemplate);
    setFormErrors(errs);
    const runConfigApi = window.openidea?.runConfig;
    if (runConfigApi) {
      void runConfigApi.setErrors(errs).catch(() => undefined);
    }
  };

  const emitDraftChange = (next: SmartTomcatProConfig) => {
    draftRef.current = next;
    setDraft(next);
    const isTemplate = Boolean(runSnapRef.current?.template);
    publishValidation(next, uiRef.current, isTemplate);
    const patch = buildRunConfigPatch(next);
    const serialized = (patch.params as Record<string, string>).configJson ?? "";
    lastPatchedJsonRef.current = serialized;
    const runConfigApi = window.openidea?.runConfig;
    if (runConfigApi) {
      void runConfigApi.patch(patch).catch((err: unknown) => {
        setBanner({
          kind: "error",
          text: err instanceof Error ? err.message : String(err),
        });
      });
    }
  };

  useEffect(() => {
    const hostApi = typeof window !== "undefined" ? window.openidea : undefined;
    applyHostTheme(hostApi?.theme);
    hostApi?.onThemeChange?.((theme) => applyHostTheme(theme));

    const offPush = bridge.onPush((msg) => {
      if (msg.op === "snapshot" || msg.op === "open-tab") {
        if (typeof msg.locale === "string") {
          setLocale(detectUiLocale(msg.locale));
        }
        if (msg.snapshot && typeof msg.snapshot === "object") {
          const nextUi = msg.snapshot as UiSnapshot;
          uiRef.current = nextUi;
          setUi(nextUi);
          const curDraft = draftRef.current;
          const curSnap = runSnapRef.current;
          if (curDraft && curSnap) {
            if (!curDraft.serverId && nextUi.servers.length > 0) {
              const defSrv = nextUi.servers.find((s) => s.isDefault) ?? nextUi.servers[0];
              emitDraftChange({ ...curDraft, serverId: defSrv.id });
            } else {
              publishValidation(curDraft, nextUi, Boolean(curSnap.template));
            }
          }
        }
      }
    });

    const offRunConfig =
      hostApi?.runConfig?.onChange((nextSnap) => {
        const prevSnap = runSnapRef.current;
        runSnapRef.current = nextSnap;
        setRunSnap(nextSnap);
        const curDraft = draftRef.current;
        const incomingJson = nextSnap.params?.configJson ?? "";
        const switchedConfig = !prevSnap || prevSnap.id !== nextSnap.id || prevSnap.template !== nextSnap.template;
        const isEchoFromSelf =
          !switchedConfig &&
          incomingJson !== "" &&
          incomingJson === lastPatchedJsonRef.current &&
          curDraft !== null &&
          (nextSnap.template || nextSnap.name === curDraft.name) &&
          nextSnap.allowParallel === curDraft.allowMultipleInstances;
        if (isEchoFromSelf) return;

        const hydrated = hydrateConfigFromSnapshot(nextSnap, uiRef.current);
        draftRef.current = hydrated;
        setDraft(hydrated);
        publishValidation(hydrated, uiRef.current, Boolean(nextSnap.template));
      }) ?? (() => {});

    const loadInitial = async () => {
      const snapPromise = hostApi?.runConfig
        ? hostApi.runConfig.get()
        : Promise.resolve(DEMO_RUN_CONFIG_SNAPSHOT);
      const initPromise = bridge.requestInit().catch(() => null);
      const [initialSnap, initPayload] = await Promise.all([snapPromise, initPromise]);

      let nextUi = uiRef.current;
      if (initPayload) {
        setLocale(detectUiLocale(initPayload.locale));
        nextUi = initPayload.snapshot;
        uiRef.current = nextUi;
        setUi(nextUi);
      }

      runSnapRef.current = initialSnap;
      setRunSnap(initialSnap);
      const hydrated = hydrateConfigFromSnapshot(initialSnap, nextUi);
      draftRef.current = hydrated;
      setDraft(hydrated);
      publishValidation(hydrated, nextUi, Boolean(initialSnap.template));
    };

    void loadInitial().catch((err: unknown) => {
      setBanner({
        kind: "error",
        text: err instanceof Error ? err.message : String(err),
      });
    });

    return () => {
      offPush();
      offRunConfig();
    };
  }, []);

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

  const applyUiSnapshot = (nextUi: UiSnapshot, preferServerId?: string) => {
    uiRef.current = nextUi;
    setUi(nextUi);
    const curDraft = draftRef.current;
    if (!curDraft) return;
    if (preferServerId && (!curDraft.serverId || curDraft.serverId !== preferServerId)) {
      emitDraftChange({ ...curDraft, serverId: preferServerId });
    } else if (!curDraft.serverId && nextUi.servers.length > 0) {
      const defSrv = nextUi.servers.find((s) => s.isDefault) ?? nextUi.servers[0];
      emitDraftChange({ ...curDraft, serverId: defSrv.id });
    } else {
      publishValidation(curDraft, nextUi, Boolean(runSnapRef.current?.template));
    }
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

  const handleListFilesInDir = async (
    dir: string,
    ext?: string,
  ): Promise<{ dir: string; entries: FileEntryItem[] }> => {
    const res = await runRpc(() =>
      bridge.rpc<{ dir: string; entries: FileEntryItem[] }>("listFilesInDir", { dir, ext }),
    );
    return res ?? { dir, entries: [] };
  };

  const handleAddServer = async (path?: string) => {
    const res = await runRpc(() =>
      bridge.rpc<{ server: { id: string }; snapshot: UiSnapshot }>(
        "addServer",
        path ? { path } : {},
      ),
    );
    if (res) {
      setSelectedServerId(res.server.id);
      applyUiSnapshot(res.snapshot, res.server.id);
    }
  };

  const handleDetectServers = async () => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("detectServers"));
    if (next) applyUiSnapshot(next);
  };

  const handleUpdateServerName = async (serverId: string, name: string) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("updateServer", { serverId, name }),
    );
    if (next) applyUiSnapshot(next);
  };

  const handleSetDefaultServer = async (serverId: string) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("setDefaultServer", { serverId }),
    );
    if (next) applyUiSnapshot(next);
  };

  const handleDeleteServer = async (serverId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("deleteServer", { serverId }));
    if (next) {
      setSelectedServerId((cur) =>
        next.servers.some((s) => s.id === cur) ? cur : (next.servers[0]?.id ?? ""),
      );
      applyUiSnapshot(next);
    }
  };

  const handleReloadUsers = async (serverId: string) => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("reloadServerUsers", { serverId }));
    if (next) applyUiSnapshot(next);
  };

  const handleSaveManagedUsers = async (serverId: string, managedUsers: TomcatUser[]) => {
    const next = await runRpc(() =>
      bridge.rpc<UiSnapshot>("saveServerUsers", { serverId, managedUsers }),
    );
    if (next) applyUiSnapshot(next);
  };

  const handleDetectJdks = async () => {
    const next = await runRpc(() => bridge.rpc<UiSnapshot>("detectJdks"));
    if (next) applyUiSnapshot(next);
  };

  const handleConfigureServer = (srvId: string) => {
    const targetId =
      srvId && ui.servers.some((s) => s.id === srvId)
        ? srvId
        : (ui.servers.find((s) => s.isDefault)?.id ?? ui.servers[0]?.id ?? "");
    setSelectedServerId(targetId);
    setServersModalOpen(true);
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
    applyUiSnapshot(res.snapshot, res.server.id);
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
    setUi((prev) => ({ ...prev, configureTipDismissed: true }));
  };

  const handleReadLogs = async (
    configId: string,
    file: string,
    tail: number,
    clear: boolean,
  ) => {
    const res = await runRpc(() =>
      bridge.rpc<{ logs: LogsResult }>("readLogs", {
        configId,
        file,
        tail,
        clear,
        config: draftRef.current ?? undefined,
      }),
    );
    if (res) setLogs(res.logs);
  };

  const handleOpenLogFile = async (path: string) => {
    await runRpc(() => bridge.rpc("openLogFile", { path }));
  };

  const handleCopyText = async (text: string) => {
    await runRpc(() => bridge.rpc("copyText", { text }));
  };

  const noopAsync = async () => {};

  return (
    <div className="app-shell run-config-shell">
      <main className="content run-config-content">
        {banner ? (
          <div className={`banner ${banner.kind}`}>
            <span>{banner.text}</span>
            <button type="button" className="link-btn" onClick={() => setBanner(null)}>
              ✕
            </button>
          </div>
        ) : null}

        <ConfigEditor
          t={t}
          mode="run-config"
          controlledDraft={draft}
          onDraftChange={emitDraftChange}
          formErrors={formErrors}
          configs={ui.configs}
          selectedId={draft?.id ?? ""}
          onSelectConfig={() => {}}
          servers={ui.servers}
          jdks={ui.jdks}
          sessions={ui.sessions}
          detectedArtifacts={ui.detectedArtifacts}
          modulePaths={ui.modulePaths}
          configureTipDismissed={ui.configureTipDismissed}
          activeLogs={logs}
          busy={busy}
          onCreateConfig={noopAsync}
          onImportIdeaConfigs={noopAsync}
          onSaveConfig={noopAsync}
          onDuplicateConfig={noopAsync}
          onDeleteConfig={noopAsync}
          onRunConfig={noopAsync}
          onStopConfig={noopAsync}
          onRestartConfig={noopAsync}
          onBuildBeforeLaunch={noopAsync}
          onOpenBrowser={noopAsync}
          onBrowseDir={handleBrowseDir}
          onBrowseFile={handleBrowseFile}
          onListFilesInDir={handleListFilesInDir}
          onAddServerByBrowse={handleAddServer}
          onDetectJdks={handleDetectJdks}
          onConfigureServer={handleConfigureServer}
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
      </main>

      {serversModalOpen ? (
        <div className="modal-backdrop">
          <div className="modal-card modal-card-wide">
            <div className="modal-header">
              <span>{t.tabs.servers}</span>
              <button
                type="button"
                className="btn sm"
                onClick={() => setServersModalOpen(false)}
              >
                ✕
              </button>
            </div>
            <ServersTab
              t={t}
              servers={ui.servers}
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
            <div className="modal-footer">
              <button
                type="button"
                className="btn primary"
                onClick={() => setServersModalOpen(false)}
              >
                {t.deploymentsSection.apply}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {downloadModalOpen ? (
        <DownloadTomcatModal
          t={t}
          defaultInstallDir={ui.tomcatInstallDir}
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

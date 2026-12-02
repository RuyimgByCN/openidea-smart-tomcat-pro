import { useState } from "react";
import type { I18nStrings } from "../i18n";
import type { ConfigPreview, SmartTomcatProConfig } from "../types";

interface Props {
  t: I18nStrings;
  config: SmartTomcatProConfig | null;
  preview: ConfigPreview | null;
  busy: boolean;
  onRefreshPreview: (configId: string) => Promise<void>;
  onCleanCache: (configId: string) => Promise<void>;
  onOpenConfigFile: (
    configId: string,
    target: "server.xml" | "context.xml" | "tomcat-users.xml",
    contextFileName?: string,
  ) => Promise<void>;
  onCopyText: (text: string) => Promise<void>;
}

export function PreviewTab({
  t,
  config,
  preview,
  busy,
  onRefreshPreview,
  onCleanCache,
  onOpenConfigFile,
  onCopyText,
}: Props) {
  const [filter, setFilter] = useState("");
  const [xmlView, setXmlView] = useState<"context" | "server" | "users">("context");
  const [selectedDepId, setSelectedDepId] = useState("");

  if (!config) {
    return <div className="empty-state">{t.previewTab.noConfig}</div>;
  }

  const depPreviews = preview?.deployments ?? [];
  const activeDep =
    depPreviews.find((d) => d.id === selectedDepId) ?? depPreviews[0] ?? null;

  const q = filter.trim().toLowerCase();
  const classesDirs = (activeDep?.classesDirs ?? preview?.classesDirs ?? []).filter(
    (x) => !q || x.toLowerCase().includes(q),
  );
  const jarFiles = (activeDep?.jarFiles ?? preview?.jarFiles ?? []).filter(
    (x) => !q || x.toLowerCase().includes(q),
  );
  const missing = activeDep?.missingArtifacts ?? preview?.missingArtifacts ?? [];

  const activeXml =
    xmlView === "server"
      ? (preview?.serverXml ?? "")
      : xmlView === "users"
        ? (preview?.tomcatUsersXml ?? "")
        : (activeDep?.contextXml ?? preview?.contextXml ?? "");

  const contextFileName = activeDep?.contextFileName ?? preview?.contextFileName ?? "ROOT.xml";

  return (
    <div>
      <div className="action-bar">
        <button
          type="button"
          className="btn primary"
          onClick={() => void onRefreshPreview(config.id)}
          disabled={busy}
        >
          ↻ {t.previewTab.refreshPreview}
        </button>
        <button
          type="button"
          className="btn"
          onClick={() => void onOpenConfigFile(config.id, "server.xml")}
          disabled={busy}
        >
          ✎ {t.previewTab.openServerXml}
        </button>
        <button
          type="button"
          className="btn"
          onClick={() => void onOpenConfigFile(config.id, "context.xml", contextFileName)}
          disabled={busy}
        >
          ✎ {t.previewTab.openContextXml}
        </button>
        <button
          type="button"
          className="btn"
          onClick={() => void onOpenConfigFile(config.id, "tomcat-users.xml")}
          disabled={busy}
        >
          ✎ {t.previewTab.openUsersXml}
        </button>
        <button
          type="button"
          className="btn"
          onClick={() => void onCleanCache(config.id)}
          disabled={busy}
        >
          🧹 {t.previewTab.cleanCache}
        </button>
        {activeXml ? (
          <button
            type="button"
            className="btn"
            onClick={() => void onCopyText(activeXml)}
            disabled={busy}
          >
            {t.previewTab.copyActive}
          </button>
        ) : null}
      </div>

      {preview ? (
        <>
          <div className="card">
            <div className="field-label" style={{ marginBottom: 6 }}>
              <div className="input-row">
                <button
                  type="button"
                  className={`btn sm ${xmlView === "context" ? "primary" : ""}`}
                  onClick={() => setXmlView("context")}
                >
                  {t.previewTab.contextXmlTab} ({contextFileName})
                </button>
                <button
                  type="button"
                  className={`btn sm ${xmlView === "server" ? "primary" : ""}`}
                  onClick={() => setXmlView("server")}
                >
                  {t.previewTab.serverXmlTab}
                </button>
                <button
                  type="button"
                  className={`btn sm ${xmlView === "users" ? "primary" : ""}`}
                  onClick={() => setXmlView("users")}
                >
                  {t.previewTab.usersXmlTab}
                </button>
              </div>
              <span className="topbar-sub">{preview.catalinaBase}</span>
            </div>

            {xmlView === "context" && depPreviews.length > 1 ? (
              <div className="input-row" style={{ marginBottom: 6 }}>
                <span className="topbar-sub">{t.previewTab.deploymentSelect}</span>
                <select
                  style={{ width: "auto" }}
                  value={activeDep?.id ?? ""}
                  onChange={(e) => setSelectedDepId(e.target.value)}
                >
                  {depPreviews.map((dp) => (
                    <option key={dp.id} value={dp.id}>
                      {dp.name} ({dp.contextPath}) — {dp.contextFileName}
                    </option>
                  ))}
                </select>
              </div>
            ) : null}

            <pre className="code-box">
              {activeXml || (xmlView === "server" ? t.previewTab.serverXmlEmptyHint : "")}
            </pre>
          </div>

          <div className="card">
            <div className="field-label" style={{ marginBottom: 6 }}>
              {t.previewTab.serverPortsTitle}
            </div>
            <pre className="code-box">{preview.portsSummary}</pre>
          </div>

          <div className="card">
            <div className="input-row" style={{ marginBottom: 8 }}>
              <input
                type="text"
                placeholder={t.previewTab.filterPlaceholder}
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
              />
            </div>

            <div className="field-label" style={{ marginBottom: 4 }}>
              {t.previewTab.classesTitle} ({classesDirs.length})
            </div>
            <pre className="code-box" style={{ marginBottom: 10 }}>
              {classesDirs.length ? classesDirs.join("\n") : "(empty)"}
            </pre>

            <div className="field-label" style={{ marginBottom: 4 }}>
              {t.previewTab.jarsTitle} ({jarFiles.length})
            </div>
            <pre className="code-box">
              {jarFiles.length ? jarFiles.join("\n") : "(empty)"}
            </pre>

            {missing.length > 0 ? (
              <>
                <div className="field-label" style={{ marginTop: 10, marginBottom: 4 }}>
                  <span className="badge warn">
                    {t.previewTab.missingTitle} ({missing.length})
                  </span>
                </div>
                <pre className="code-box">{missing.join("\n")}</pre>
              </>
            ) : null}
          </div>
        </>
      ) : null}
    </div>
  );
}

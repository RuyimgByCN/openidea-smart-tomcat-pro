import { useEffect, useState } from "react";
import type { I18nStrings } from "../i18n";
import type { LogsResult, SmartTomcatProConfig } from "../types";

interface Props {
  t: I18nStrings;
  config: SmartTomcatProConfig | null;
  logs: LogsResult | null;
  busy: boolean;
  onReadLogs: (configId: string, file: string, tail: number, clear: boolean) => Promise<void>;
  onOpenLogFile: (path: string) => Promise<void>;
  onCopyText: (text: string) => Promise<void>;
}

export function LogsTab({
  t,
  config,
  logs,
  busy,
  onReadLogs,
  onOpenLogFile,
  onCopyText,
}: Props) {
  const [tail, setTail] = useState(300);
  const [selectedFile, setSelectedFile] = useState("");
  const [levelFilter, setLevelFilter] = useState<"ALL" | "ERROR" | "WARN" | "INFO">("ALL");
  const [query, setQuery] = useState("");
  const [autoRefresh, setAutoRefresh] = useState(false);

  const files = logs?.files ?? [];
  const activeFile = selectedFile && files.includes(selectedFile) ? selectedFile : (logs?.selectedFile ?? "");

  useEffect(() => {
    if (!autoRefresh || !config) return;
    const id = setInterval(() => {
      void onReadLogs(config.id, activeFile, tail, false);
    }, 2500);
    return () => clearInterval(id);
  }, [autoRefresh, config?.id, activeFile, tail]);

  if (!config) {
    return <div className="empty-state">{t.logsTab.noConfig}</div>;
  }

  const q = query.trim().toLowerCase();
  const rawLines = (logs?.content ?? "").split("\n");
  const filteredLines = rawLines.filter((line) => {
    if (levelFilter === "ERROR" && !/\b(SEVERE|ERROR)\b/.test(line)) return false;
    if (levelFilter === "WARN" && !/\b(WARNING|WARN|SEVERE|ERROR)\b/.test(line)) return false;
    if (levelFilter === "INFO" && !/\b(INFO|WARNING|WARN|SEVERE|ERROR)\b/.test(line)) return false;
    if (q && !line.toLowerCase().includes(q)) return false;
    return true;
  });

  return (
    <div>
      <div className="action-bar">
        <select
          style={{ width: "auto", minWidth: 160 }}
          value={activeFile}
          onChange={(e) => {
            setSelectedFile(e.target.value);
            void onReadLogs(config.id, e.target.value, tail, false);
          }}
        >
          {files.length === 0 ? <option value="">—</option> : null}
          {files.map((f) => (
            <option key={f} value={f}>
              {f}
            </option>
          ))}
        </select>

        <select
          style={{ width: "auto" }}
          value={tail}
          onChange={(e) => {
            const next = Number(e.target.value) || 300;
            setTail(next);
            void onReadLogs(config.id, activeFile, next, false);
          }}
        >
          <option value={100}>{t.logsTab.tailLines}: 100</option>
          <option value={300}>{t.logsTab.tailLines}: 300</option>
          <option value={1000}>{t.logsTab.tailLines}: 1000</option>
        </select>

        <select
          style={{ width: "auto" }}
          value={levelFilter}
          onChange={(e) => setLevelFilter(e.target.value as "ALL" | "ERROR" | "WARN" | "INFO")}
        >
          <option value="ALL">{t.logsTab.levelAll}</option>
          <option value="ERROR">SEVERE / ERROR</option>
          <option value="WARN">WARNING+</option>
          <option value="INFO">INFO+</option>
        </select>

        <button
          type="button"
          className="btn primary"
          onClick={() => void onReadLogs(config.id, activeFile, tail, false)}
          disabled={busy}
        >
          ↻ {t.logsTab.refreshLogs}
        </button>

        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={autoRefresh}
            onChange={(e) => setAutoRefresh(e.target.checked)}
          />
          {t.logsTab.autoRefresh}
        </label>

        {logs?.selectedFilePath ? (
          <button
            type="button"
            className="btn"
            onClick={() => void onOpenLogFile(logs.selectedFilePath)}
            disabled={busy}
          >
            ✎ {t.logsTab.openInEditor}
          </button>
        ) : null}

        <button
          type="button"
          className="btn"
          onClick={() => void onCopyText(filteredLines.join("\n"))}
          disabled={busy || !logs?.content}
        >
          {t.logsTab.copyLogs}
        </button>

        <button
          type="button"
          className="btn danger"
          onClick={() => void onReadLogs(config.id, activeFile, tail, true)}
          disabled={busy}
        >
          {t.logsTab.clearLogs}
        </button>
      </div>

      <div className="input-row" style={{ marginBottom: 8 }}>
        <input
          type="text"
          placeholder={t.logsTab.searchPlaceholder}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
      </div>

      {!logs || !logs.content ? (
        <div className="empty-state">{t.logsTab.noLogs}</div>
      ) : (
        <div className="log-box">
          {filteredLines.map((line, i) => {
            const cls = /\b(SEVERE|ERROR)\b/.test(line)
              ? "log-line-err"
              : /\b(WARNING|WARN)\b/.test(line)
                ? "log-line-warn"
                : /Server startup in/.test(line)
                  ? "log-line-ok"
                  : "";
            return (
              <div key={i} className={cls}>
                {line || " "}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

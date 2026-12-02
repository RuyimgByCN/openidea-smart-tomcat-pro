import { useEffect, useState } from "react";
import type { I18nStrings } from "../i18n";
import type { TomcatReleaseEntry } from "../types";

interface Props {
  t: I18nStrings;
  defaultInstallDir: string;
  busy: boolean;
  onListVersions: () => Promise<TomcatReleaseEntry[]>;
  onDownload: (version: string, installDir: string) => Promise<void>;
  onBrowseDir: (title: string, initial: string, relative: boolean) => Promise<string | null>;
  onClose: () => void;
}

export function DownloadTomcatModal({
  t,
  defaultInstallDir,
  busy,
  onListVersions,
  onDownload,
  onBrowseDir,
  onClose,
}: Props) {
  const [versions, setVersions] = useState<TomcatReleaseEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [installDir, setInstallDir] = useState(defaultInstallDir);
  const [downloadingVer, setDownloadingVer] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    void onListVersions()
      .then((list) => {
        if (!cancelled) {
          setVersions(list);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleInstall = async (ver: string) => {
    setDownloadingVer(ver);
    setError(null);
    try {
      await onDownload(ver, installDir);
      const refreshed = await onListVersions();
      setVersions(refreshed);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setDownloadingVer(null);
    }
  };

  return (
    <div className="modal-backdrop">
      <div className="modal-card">
        <div className="modal-header">
          <span>{t.downloadModal.title}</span>
          <button type="button" className="btn sm" onClick={onClose} disabled={!!downloadingVer}>
            ✕
          </button>
        </div>

        <p className="topbar-sub" style={{ whiteSpace: "normal", marginTop: 0 }}>
          {t.downloadModal.subtitle}
        </p>

        {error ? (
          <div className="banner error">
            <span>{error}</span>
          </div>
        ) : null}

        <div className="field" style={{ marginBottom: 10 }}>
          <label className="field-label">{t.downloadModal.installDir}</label>
          <div className="input-row">
            <input
              type="text"
              className="mono"
              value={installDir}
              onChange={(e) => setInstallDir(e.target.value)}
            />
            <button
              type="button"
              className="btn sm"
              onClick={async () => {
                const picked = await onBrowseDir(t.downloadModal.installDir, installDir, false);
                if (picked) setInstallDir(picked);
              }}
            >
              {t.browse}
            </button>
          </div>
        </div>

        {loading ? (
          <div className="empty-state">{t.downloadModal.loading}</div>
        ) : (
          <div className="ide-table-wrap" style={{ maxHeight: 300, overflowY: "auto" }}>
            <table className="ide-table">
              <thead>
                <tr>
                  <th>Version</th>
                  <th>Branch</th>
                  <th>Status</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {versions.map((v) => (
                  <tr key={v.version}>
                    <td>
                      <strong>{v.label}</strong>
                    </td>
                    <td>Tomcat {v.major}</td>
                    <td>
                      {v.installed ? (
                        <span className="badge running">{t.downloadModal.installedBadge}</span>
                      ) : (
                        <span className="topbar-sub">ZIP + SHA-512</span>
                      )}
                    </td>
                    <td style={{ textAlign: "right" }}>
                      <button
                        type="button"
                        className={`btn sm ${v.installed ? "" : "primary"}`}
                        disabled={busy || !!downloadingVer}
                        onClick={() => void handleInstall(v.version)}
                      >
                        {downloadingVer === v.version
                          ? t.downloadModal.downloading
                          : v.installed
                            ? "Re-register"
                            : t.downloadModal.downloadInstall}
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose} disabled={!!downloadingVer}>
            {t.downloadModal.close}
          </button>
        </div>
      </div>
    </div>
  );
}

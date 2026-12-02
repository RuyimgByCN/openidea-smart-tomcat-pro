import { useEffect, useState } from "react";
import type { I18nStrings } from "../i18n";
import type { HttpsSetupResult, HttpsStatus } from "../types";

interface Props {
  t: I18nStrings;
  initialKeystorePath: string;
  initialKeystorePass: string;
  initialKeystoreAlias: string;
  busy: boolean;
  onInspectStatus: (keystorePath: string) => Promise<HttpsStatus>;
  onSetupHttps: (
    mode: "mkcert" | "local-ca",
    keystorePath: string,
    password: string,
  ) => Promise<HttpsSetupResult>;
  onCopyText: (text: string) => Promise<void>;
  onApply: (patch: {
    sslEnabled: boolean;
    sslKeystorePath: string;
    sslKeystorePass: string;
    sslKeystoreAlias: string;
  }) => void;
  onClose: () => void;
}

export function HttpsWizardModal({
  t,
  initialKeystorePath,
  initialKeystorePass,
  initialKeystoreAlias,
  busy,
  onInspectStatus,
  onSetupHttps,
  onCopyText,
  onApply,
  onClose,
}: Props) {
  const [mode, setMode] = useState<"mkcert" | "local-ca" | "custom">("local-ca");
  const [keystorePath, setKeystorePath] = useState(initialKeystorePath);
  const [keystorePass, setKeystorePass] = useState(initialKeystorePass || "changeit");
  const [keystoreAlias, setKeystoreAlias] = useState(initialKeystoreAlias);
  const [status, setStatus] = useState<HttpsStatus | null>(null);
  const [setupResult, setSetupResult] = useState<HttpsSetupResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [working, setWorking] = useState(false);

  const refreshStatus = async (ksPath: string) => {
    try {
      const s = await onInspectStatus(ksPath);
      setStatus(s);
      if (s.mkcertAvailable && !ksPath) {
        setMode("mkcert");
      }
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  useEffect(() => {
    void refreshStatus(keystorePath);
  }, []);

  const handleGenerate = async () => {
    if (mode === "custom") return;
    setWorking(true);
    setError(null);
    try {
      const res = await onSetupHttps(mode, keystorePath, keystorePass);
      setSetupResult(res);
      setKeystorePath(res.keystorePath);
      setKeystorePass(res.keystorePass);
      setKeystoreAlias(res.keystoreAlias);
      await refreshStatus(res.keystorePath);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setWorking(false);
    }
  };

  const trustCmd = setupResult?.trustCommand || status?.trustCommand || "";
  const caTrusted = setupResult?.caTrusted ?? status?.caTrusted ?? false;

  return (
    <div className="modal-backdrop">
      <div className="modal-card">
        <div className="modal-header">
          <span>{t.httpsModal.title}</span>
          <button type="button" className="btn sm" onClick={onClose}>
            ✕
          </button>
        </div>
        <p className="topbar-sub" style={{ whiteSpace: "normal", marginTop: 0 }}>
          {t.httpsModal.subtitle}
        </p>

        {error ? (
          <div className="banner error">
            <span>{error}</span>
          </div>
        ) : null}

        {status ? (
          <div className="card">
            <div className="field-label" style={{ marginBottom: 6 }}>
              <span>{t.httpsModal.statusTitle}</span>
              <button
                type="button"
                className="btn sm"
                onClick={() => void refreshStatus(keystorePath)}
                disabled={working}
              >
                ↻ {t.httpsModal.verifyTrustBtn}
              </button>
            </div>
            <div className="chip-row">
              <span className={`badge ${status.mkcertAvailable ? "running" : "muted"}`}>
                {t.httpsModal.mkcertStatus}{" "}
                {status.mkcertAvailable ? t.httpsModal.available : t.httpsModal.notFound}
              </span>
              <span
                className={`badge ${
                  caTrusted ? "running" : status.caExists ? "warn" : "muted"
                }`}
              >
                {t.httpsModal.caStatus}{" "}
                {caTrusted
                  ? t.httpsModal.trusted
                  : status.caExists
                    ? t.httpsModal.untrusted
                    : t.httpsModal.notCreated}
              </span>
            </div>
          </div>
        ) : null}

        <div className="sub-tabs">
          <button
            type="button"
            className={`tab-btn ${mode === "mkcert" ? "active" : ""}`}
            onClick={() => setMode("mkcert")}
          >
            {t.httpsModal.modeMkcert}
          </button>
          <button
            type="button"
            className={`tab-btn ${mode === "local-ca" ? "active" : ""}`}
            onClick={() => setMode("local-ca")}
          >
            {t.httpsModal.modeLocalCa}
          </button>
          <button
            type="button"
            className={`tab-btn ${mode === "custom" ? "active" : ""}`}
            onClick={() => setMode("custom")}
          >
            {t.httpsModal.modeCustom}
          </button>
        </div>

        <div className="form-grid">
          <div className="field full">
            <label className="field-label">{t.httpsModal.keystorePath}</label>
            <input
              type="text"
              className="mono"
              value={keystorePath}
              placeholder="(auto-placed in plugin https-ca/ directory when generating)"
              onChange={(e) => setKeystorePath(e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label">{t.httpsModal.keystorePass}</label>
            <input
              type="text"
              className="mono"
              value={keystorePass}
              onChange={(e) => setKeystorePass(e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label">{t.httpsModal.keystoreAlias}</label>
            <input
              type="text"
              className="mono"
              value={keystoreAlias}
              onChange={(e) => setKeystoreAlias(e.target.value)}
            />
          </div>
        </div>

        {mode !== "custom" ? (
          <div style={{ marginTop: 10 }}>
            <button
              type="button"
              className="btn primary"
              disabled={busy || working || (mode === "mkcert" && !status?.mkcertAvailable)}
              onClick={() => void handleGenerate()}
            >
              {t.httpsModal.generateBtn}
            </button>
          </div>
        ) : null}

        {setupResult ? (
          <div className="banner info" style={{ marginTop: 10, flexDirection: "column", alignItems: "flex-start" }}>
            {setupResult.steps.map((s, idx) => (
              <span key={idx}>{s}</span>
            ))}
          </div>
        ) : null}

        {trustCmd && !caTrusted && mode !== "custom" ? (
          <div className="card" style={{ marginTop: 10 }}>
            <div className="field-label" style={{ marginBottom: 6 }}>
              <span>{t.httpsModal.trustCmdLabel}</span>
              <button
                type="button"
                className="btn sm"
                onClick={() => void onCopyText(trustCmd)}
              >
                {t.httpsModal.copyCmd}
              </button>
            </div>
            <pre className="code-box">{trustCmd}</pre>
          </div>
        ) : null}

        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose}>
            {t.httpsModal.close}
          </button>
          <button
            type="button"
            className="btn ok"
            onClick={() => {
              onApply({
                sslEnabled: true,
                sslKeystorePath: keystorePath,
                sslKeystorePass: keystorePass,
                sslKeystoreAlias: keystoreAlias,
              });
              onClose();
            }}
          >
            {t.httpsModal.applyToConfig}
          </button>
        </div>
      </div>
    </div>
  );
}

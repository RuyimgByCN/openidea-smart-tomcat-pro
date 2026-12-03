import {
  DEMO_SNAPSHOT,
  type InitPayload,
  type SmartTomcatProConfig,
  type TomcatServer,
} from "./types";

export interface OpenIdeaTheme {
  dark: boolean;
  vars: Record<string, string>;
}

export interface RunConfigFormSnapshot {
  id: string;
  name: string;
  kind: string;
  typeId: string;
  command: string;
  args: string[];
  cwd: string | null;
  env: Record<string, string>;
  params: Record<string, string>;
  debugAdapter: string | null;
  isTest: boolean;
  allowParallel: boolean;
  emulateTerminal: boolean;
  stopCommand: string | null;
  detected: boolean;
  template: boolean;
  projectRoot: string | null;
}

export interface OpenIdeaRunConfigApi {
  get: () => Promise<RunConfigFormSnapshot>;
  patch: (patch: Record<string, unknown>) => Promise<RunConfigFormSnapshot>;
  setErrors: (errors: Record<string, string> | null) => Promise<void>;
  setHeight: (height: number) => Promise<void>;
  onChange: (fn: (state: RunConfigFormSnapshot) => void) => () => void;
}

export interface OpenIdeaApi {
  postMessage: (text: string) => void;
  onMessage: (fn: (text: string) => void) => void;
  theme?: OpenIdeaTheme | null;
  onThemeChange?: (fn: (theme: OpenIdeaTheme) => void) => void;
  runConfig?: OpenIdeaRunConfigApi;
}

declare global {
  interface Window {
    openidea?: OpenIdeaApi;
  }
}

export type PushListener = (msg: Record<string, unknown>) => void;

export class BridgeClient {
  private nextId = 1;
  private pending = new Map<
    number,
    { resolve: (v: unknown) => void; reject: (e: Error) => void; timer: ReturnType<typeof setTimeout> }
  >();
  private pushListeners = new Set<PushListener>();
  private postFn: (text: string) => void;
  private hasHost: boolean;

  constructor(host?: Pick<OpenIdeaApi, "postMessage" | "onMessage"> | null) {
    if (host) {
      this.hasHost = true;
      this.postFn = (text) => host.postMessage(text);
      host.onMessage((raw) => this.handleIncoming(raw));
    } else {
      this.hasHost = false;
      this.postFn = () => {};
    }
  }

  get isHosted(): boolean {
    return this.hasHost;
  }

  handleIncoming(raw: string): void {
    let msg: Record<string, unknown>;
    try {
      msg = JSON.parse(raw) as Record<string, unknown>;
    } catch {
      return;
    }
    if (!msg || typeof msg !== "object") return;
    if (msg.op === "rpc-result" && typeof msg.id === "number") {
      const entry = this.pending.get(msg.id);
      if (!entry) return;
      this.pending.delete(msg.id);
      clearTimeout(entry.timer);
      if (msg.ok) {
        entry.resolve(msg.data);
      } else {
        entry.reject(new Error(typeof msg.error === "string" ? msg.error : "RPC failed"));
      }
      return;
    }
    for (const fn of this.pushListeners) {
      fn(msg);
    }
  }

  onPush(fn: PushListener): () => void {
    this.pushListeners.add(fn);
    return () => {
      this.pushListeners.delete(fn);
    };
  }

  rpc<T = unknown>(method: string, params: Record<string, unknown> = {}, timeoutMs = 20000): Promise<T> {
    if (!this.hasHost) {
      return Promise.reject(new Error(`Host unavailable in standalone preview (${method})`));
    }
    const id = this.nextId++;
    return new Promise<T>((resolve, reject) => {
      const timer = setTimeout(() => {
        if (this.pending.delete(id)) {
          reject(new Error(`RPC timeout: ${method}`));
        }
      }, timeoutMs);
      this.pending.set(id, {
        resolve: resolve as (v: unknown) => void,
        reject,
        timer,
      });
      try {
        this.postFn(JSON.stringify({ op: "rpc", id, method, params }));
      } catch (err) {
        const entry = this.pending.get(id);
        if (entry) {
          this.pending.delete(id);
          clearTimeout(entry.timer);
          reject(err instanceof Error ? err : new Error(String(err)));
        }
      }
    });
  }

  requestInit(timeoutMs = 5000): Promise<InitPayload> {
    if (!this.hasHost) {
      return Promise.resolve({
        op: "init",
        locale: "en",
        pending: null,
        snapshot: DEMO_SNAPSHOT,
      });
    }
    return new Promise<InitPayload>((resolve, reject) => {
      let settled = false;
      const off = this.onPush((msg) => {
        if (msg.op === "init" && !settled) {
          settled = true;
          clearTimeout(timer);
          off();
          resolve(msg as unknown as InitPayload);
        }
      });
      const timer = setTimeout(() => {
        if (!settled) {
          settled = true;
          off();
          reject(new Error("Init timeout"));
        }
      }, timeoutMs);
      try {
        this.postFn(JSON.stringify({ op: "ready" }));
      } catch (err) {
        if (!settled) {
          settled = true;
          clearTimeout(timer);
          off();
          reject(err instanceof Error ? err : new Error(String(err)));
        }
      }
    });
  }
}

const hostApi = typeof window !== "undefined" ? window.openidea : undefined;
export const bridge = new BridgeClient(hostApi);

export function applyHostTheme(theme?: OpenIdeaTheme | null): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  if (!theme) return;
  root.dataset.theme = theme.dark ? "dark" : "light";
  if (theme.vars) {
    for (const [key, value] of Object.entries(theme.vars)) {
      if (key.startsWith("--") && typeof value === "string") {
        root.style.setProperty(key, value);
      }
    }
  }
}

export function normalizeContextPath(raw: string): string {
  let trimmed = raw.trim();
  if (!trimmed || trimmed === "/") return "/";
  while (trimmed.endsWith("/") && trimmed.length > 1) {
    trimmed = trimmed.slice(0, -1);
  }
  if (!trimmed.startsWith("/")) {
    trimmed = "/" + trimmed;
  }
  return trimmed;
}

export function minJdkForTomcat(tomcatMajor: number): number {
  switch (tomcatMajor) {
    case 11:
      return 17;
    case 10:
      return 11;
    case 9:
      return 8;
    case 8:
      return 8;
    case 7:
      return 7;
    default:
      return 8;
  }
}

export function validateConfigFormErrors(
  cfg: SmartTomcatProConfig,
  servers: TomcatServer[] = [],
  isTemplate = false,
): Record<string, string> {
  const errors: Record<string, string> = {};
  if (!isTemplate && !cfg.name.trim()) {
    errors.name = "Configuration name is required";
  }

  const selectedServer = cfg.serverId
    ? (servers.find((s) => s.id === cfg.serverId) ?? null)
    : null;
  if (!isTemplate) {
    if (!cfg.serverId.trim()) {
      errors.serverId = "Configure and select a Tomcat Server";
    } else if (servers.length > 0 && !selectedServer) {
      errors.serverId = "Selected Tomcat Server is no longer configured";
    }
  }

  if (!Number.isInteger(cfg.httpPort) || cfg.httpPort < 1 || cfg.httpPort > 65535) {
    errors.httpPort = "HTTP port must be between 1 and 65535";
  }
  if (!Number.isInteger(cfg.adminPort) || cfg.adminPort < 0 || cfg.adminPort > 65535) {
    errors.adminPort = "Admin port must be 0 (disabled) or between 1 and 65535";
  }
  if (cfg.ajpEnabled && (!Number.isInteger(cfg.ajpPort) || cfg.ajpPort < 1 || cfg.ajpPort > 65535)) {
    errors.ajpPort = "AJP port must be between 1 and 65535";
  }
  if (cfg.sslEnabled && (!Number.isInteger(cfg.sslPort) || cfg.sslPort < 1 || cfg.sslPort > 65535)) {
    errors.sslPort = "HTTPs port must be between 1 and 65535";
  }

  const usedPorts = new Set<number>();
  const portCandidates: number[] = [];
  if (Number.isInteger(cfg.httpPort) && cfg.httpPort > 0) portCandidates.push(cfg.httpPort);
  if (Number.isInteger(cfg.adminPort) && cfg.adminPort > 0) portCandidates.push(cfg.adminPort);
  if (cfg.ajpEnabled && Number.isInteger(cfg.ajpPort) && cfg.ajpPort > 0) {
    portCandidates.push(cfg.ajpPort);
  }
  if (cfg.sslEnabled && Number.isInteger(cfg.sslPort) && cfg.sslPort > 0) {
    portCandidates.push(cfg.sslPort);
  }
  for (const port of portCandidates) {
    if (usedPorts.has(port)) {
      errors.ports = `Port ${port} is assigned more than once across HTTP/Admin/AJP/HTTPs`;
      break;
    }
    usedPorts.add(port);
  }

  const normBase = cfg.catalinaBase.trim().replace(/[/\\]+$/, "");
  const normHome = selectedServer?.tomcatHome.trim().replace(/[/\\]+$/, "") ?? "";
  if (normBase && normHome && normBase === normHome) {
    errors.catalinaBase =
      "CATALINA_BASE cannot be the same as CATALINA_HOME. Choose an isolated directory or leave it blank.";
  }

  if (!Number.isInteger(cfg.cacheMaxSize) || cfg.cacheMaxSize < 1024) {
    errors.cacheMaxSize = "Cache max size must be at least 1024 KB";
  }

  const active = cfg.deployments.filter((d) => d.active);
  if (!isTemplate && active.length === 0 && !cfg.deployTomcatApps) {
    errors.deployments =
      "Add and enable at least one deployment (or enable 'Deploy applications configured in Tomcat instance')";
  } else {
    const seen = new Set<string>();
    for (const dep of active) {
      if (!dep.sourcePath.trim()) {
        errors.deployments = `Deployment '${dep.name || dep.id}' requires a source path`;
        break;
      }
      const norm = normalizeContextPath(dep.contextPath);
      if (seen.has(norm)) {
        errors.deployments = `Duplicate active context path: ${norm}`;
        break;
      }
      seen.add(norm);
    }
  }
  return errors;
}

export function validateConfigForm(cfg: SmartTomcatProConfig): string | null {
  if (!cfg.name.trim()) return "Configuration name is required";
  if (!Number.isInteger(cfg.httpPort) || cfg.httpPort < 1 || cfg.httpPort > 65535) {
    return "HTTP port must be between 1 and 65535";
  }
  if (!Number.isInteger(cfg.adminPort) || cfg.adminPort < 0 || cfg.adminPort > 65535) {
    return "Admin port must be 0 (disabled) or between 1 and 65535";
  }
  if (cfg.ajpEnabled && (!Number.isInteger(cfg.ajpPort) || cfg.ajpPort < 1 || cfg.ajpPort > 65535)) {
    return "AJP port must be between 1 and 65535";
  }
  if (cfg.sslEnabled && (!Number.isInteger(cfg.sslPort) || cfg.sslPort < 1 || cfg.sslPort > 65535)) {
    return "HTTPs port must be between 1 and 65535";
  }
  if (!Number.isInteger(cfg.cacheMaxSize) || cfg.cacheMaxSize < 1024) {
    return "Cache max size must be at least 1024 KB";
  }
  const active = cfg.deployments.filter((d) => d.active);
  if (active.length === 0 && !cfg.deployTomcatApps) {
    return "Add and enable at least one deployment (or enable 'Deploy applications configured in Tomcat instance')";
  }
  const seen = new Set<string>();
  for (const dep of active) {
    if (!dep.sourcePath.trim()) {
      return `Deployment '${dep.name || dep.id}' requires a source path`;
    }
    const norm = normalizeContextPath(dep.contextPath);
    if (seen.has(norm)) {
      return `Duplicate active context path: ${norm}`;
    }
    seen.add(norm);
  }
  return null;
}

export function formatDeploymentUrl(cfg: SmartTomcatProConfig, contextPath: string): string {
  const ctx = normalizeContextPath(contextPath);
  const suffix = ctx === "/" ? "/" : `${ctx}/`;
  return cfg.sslEnabled
    ? `https://localhost:${cfg.sslPort}${suffix}`
    : `http://localhost:${cfg.httpPort}${suffix}`;
}

export function formatAppUrl(cfg: SmartTomcatProConfig): string {
  const primary = cfg.deployments.find((d) => d.active) ?? cfg.deployments[0];
  return formatDeploymentUrl(cfg, primary?.contextPath ?? "/");
}

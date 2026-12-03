import { normalizeContextPath, type RunConfigFormSnapshot } from "./bridge";
import type {
  BeforeLaunchTask,
  BeforeLaunchTaskKind,
  DeploymentSpec,
  SmartTomcatProConfig,
  UiSnapshot,
} from "./types";

export function isRunConfigMode(): boolean {
  if (typeof window === "undefined") return false;
  if (window.openidea?.runConfig) return true;
  return new URLSearchParams(window.location.search).get("openidea") === "run-config";
}

export function sanitizeConfigIdForMatch(raw: string): string {
  let out = "";
  for (const ch of raw) {
    const lower = ch.toLowerCase();
    if (/^[a-z0-9._-]$/.test(lower)) {
      out += lower;
    } else if (!out.endsWith("-")) {
      out += "-";
    }
    if (out.length >= 48) break;
  }
  const trimmed = out.replace(/^[-._]+|[-._]+$/g, "");
  if (!trimmed) return "default";
  if (!/^[a-z0-9]/.test(trimmed)) return `c${trimmed}`;
  return trimmed;
}

export function extractDetectedConfigKey(snapId: string): string | null {
  const stripped = snapId.replace(/^workspace:[^:]+:/, "");
  const match = /^(?:plugin:ruyimg\.smart-tomcat-pro:)?cfg-(.+)$/.exec(stripped);
  return match ? match[1] : null;
}

function defaultBeforeLaunchTask(
  buildMode: string,
  modulePath: string,
): BeforeLaunchTask[] {
  const normalized = buildMode.trim().toLowerCase();
  if (!normalized || normalized === "none") return [];
  let kind: BeforeLaunchTaskKind = "auto-build";
  let label = "Build";
  let goalOrTask = "";
  if (normalized === "maven-compile" || normalized === "maven") {
    kind = "maven-goal";
    label = "Maven compile";
    goalOrTask = "compile";
  } else if (normalized === "gradle-classes" || normalized === "gradle") {
    kind = "gradle-task";
    label = "Gradle classes";
    goalOrTask = "classes";
  } else if (normalized === "clean-work") {
    kind = "clean-work";
    label = "Clean work dir";
  }
  return [
    {
      id: "task-1",
      enabled: true,
      kind,
      label,
      modulePath: modulePath || ".",
      goalOrTask,
    },
  ];
}

export function createDefaultConfigFromSnapshot(
  snap: RunConfigFormSnapshot,
  ui: UiSnapshot,
): SmartTomcatProConfig {
  const defaultServer =
    ui.servers.find((s) => s.isDefault) ?? ui.servers[0] ?? null;
  const artifact =
    ui.detectedArtifacts.find((a) => a.kind === "directory") ??
    ui.detectedArtifacts[0] ??
    null;

  const deployments: DeploymentSpec[] = snap.template
    ? []
    : [
        artifact
          ? {
              id: "dep-1",
              active: true,
              kind: artifact.kind,
              name: artifact.name,
              sourcePath: artifact.sourcePath,
              contextPath: normalizeContextPath(artifact.suggestedContextPath),
              modulePath: artifact.modulePath,
              moduleKey: artifact.moduleKey,
              artifactId: artifact.id,
              contextXmlPath: "",
            }
          : {
              id: "dep-1",
              active: true,
              kind: "directory",
              name: "webapp",
              sourcePath: "src/main/webapp",
              contextPath: "/",
              modulePath: ".",
              moduleKey: "",
              artifactId: "",
              contextXmlPath: "",
            },
      ];

  const primaryModule = deployments[0]?.modulePath ?? ".";

  return {
    id: snap.id || "cfg-native",
    name: snap.template ? "SmartTomcat Pro" : snap.name || "SmartTomcat Pro",
    projectRoot: snap.projectRoot || ui.projectRoot || "",
    serverId: snap.params?.serverId || defaultServer?.id || "",
    jreHome: "",
    catalinaBase: "",
    httpPort:
      Number(snap.params?.httpPort) || ui.defaults?.httpPort || 8080,
    adminPort:
      snap.params?.adminPort !== undefined
        ? Number(snap.params.adminPort)
        : (ui.defaults?.adminPort ?? 8005),
    ajpEnabled: false,
    ajpPort: 8009,
    sslEnabled: snap.params?.sslEnabled === "true",
    sslPort: Number(snap.params?.sslPort) || 8443,
    sslKeystorePath: "",
    sslKeystorePass: "",
    sslKeystoreAlias: "",
    uriEncoding: "UTF-8",
    vmOptions: ui.defaults?.vmOptions ?? "-Dfile.encoding=UTF-8",
    envVars: { ...snap.env },
    passParentEnvs: true,
    extraClasspath: [],
    reloadable: true,
    allowLinking: false,
    cachingAllowed: true,
    cacheMaxSize: 102400,
    openBrowser: ui.defaults?.openBrowser ?? false,
    deployTomcatApps: false,
    preserveSessions: false,
    allowMultipleInstances: snap.allowParallel,
    cleanWorkDir: false,
    includeProvided: false,
    preserveCustomConf: false,
    deployments,
    beforeLaunchTasks: defaultBeforeLaunchTask(
      ui.defaults?.beforeLaunchBuild ?? "auto",
      primaryModule,
    ),
  };
}

function mergeParsedConfig(
  base: SmartTomcatProConfig,
  parsed: Record<string, unknown>,
  snap: RunConfigFormSnapshot,
  ui: UiSnapshot,
): SmartTomcatProConfig {
  const envVars: Record<string, string> =
    parsed.envVars && typeof parsed.envVars === "object" && !Array.isArray(parsed.envVars)
      ? Object.fromEntries(
          Object.entries(parsed.envVars as Record<string, unknown>).map(([k, v]) => [
            k,
            String(v ?? ""),
          ]),
        )
      : base.envVars;

  return {
    ...base,
    ...(parsed as Partial<SmartTomcatProConfig>),
    id:
      typeof parsed.id === "string" && parsed.id.trim()
        ? parsed.id
        : base.id,
    name: snap.template
      ? typeof parsed.name === "string" && parsed.name.trim()
        ? parsed.name
        : base.name
      : snap.name ||
        (typeof parsed.name === "string" ? parsed.name : base.name),
    projectRoot:
      snap.projectRoot ||
      (typeof parsed.projectRoot === "string" ? parsed.projectRoot : "") ||
      ui.projectRoot ||
      "",
    serverId:
      typeof parsed.serverId === "string" && parsed.serverId
        ? parsed.serverId
        : base.serverId,
    envVars,
    extraClasspath: Array.isArray(parsed.extraClasspath)
      ? parsed.extraClasspath.map((x) => String(x))
      : base.extraClasspath,
    deployments: Array.isArray(parsed.deployments)
      ? (parsed.deployments as DeploymentSpec[])
      : base.deployments,
    beforeLaunchTasks: Array.isArray(parsed.beforeLaunchTasks)
      ? (parsed.beforeLaunchTasks as BeforeLaunchTask[])
      : base.beforeLaunchTasks,
    allowMultipleInstances:
      typeof snap.allowParallel === "boolean"
        ? snap.allowParallel
        : Boolean(parsed.allowMultipleInstances),
  };
}

export function hydrateConfigFromSnapshot(
  snap: RunConfigFormSnapshot,
  ui: UiSnapshot,
): SmartTomcatProConfig {
  const base = createDefaultConfigFromSnapshot(snap, ui);

  const rawJson = snap.params?.configJson;
  if (typeof rawJson === "string" && rawJson.trim()) {
    try {
      const parsed = JSON.parse(rawJson) as unknown;
      if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
        return mergeParsedConfig(
          base,
          parsed as Record<string, unknown>,
          snap,
          ui,
        );
      }
    } catch {
      // Fall through to ID lookup / defaults on corrupt JSON.
    }
  }

  const paramCfgId = snap.params?.configId?.trim();
  const detectedKey = extractDetectedConfigKey(snap.id);
  const matched = ui.configs.find(
    (c) =>
      (paramCfgId && c.id === paramCfgId) ||
      (detectedKey &&
        (c.id === detectedKey || sanitizeConfigIdForMatch(c.id) === detectedKey)),
  );
  if (matched) {
    return mergeParsedConfig(
      base,
      matched as unknown as Record<string, unknown>,
      snap,
      ui,
    );
  }

  return base;
}

export function buildRunConfigPatch(
  cfg: SmartTomcatProConfig,
): Record<string, unknown> {
  const primary = cfg.deployments.find((d) => d.active) ?? cfg.deployments[0];
  const primaryContext = normalizeContextPath(primary?.contextPath ?? "/");
  return {
    command: "java",
    debugAdapter: "java-debug",
    allowParallel: cfg.allowMultipleInstances,
    params: {
      configJson: JSON.stringify(cfg),
      configId: cfg.id,
      serverId: cfg.serverId,
      httpPort: String(cfg.httpPort),
      adminPort: String(cfg.adminPort),
      sslEnabled: String(cfg.sslEnabled),
      sslPort: String(cfg.sslPort),
      contextPath: primaryContext,
    },
  };
}

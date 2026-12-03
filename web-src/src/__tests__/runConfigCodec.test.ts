import { describe, expect, it } from "vitest";
import { validateConfigFormErrors, type RunConfigFormSnapshot } from "../bridge";
import {
  buildRunConfigPatch,
  extractDetectedConfigKey,
  hydrateConfigFromSnapshot,
} from "../runConfigCodec";
import { DEMO_SNAPSHOT, type SmartTomcatProConfig } from "../types";

function makeRunSnap(overrides: Partial<RunConfigFormSnapshot> = {}): RunConfigFormSnapshot {
  return {
    id: "user:smart-tomcat-1",
    name: "Shop Tomcat",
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
    ...overrides,
  };
}

describe("runConfigCodec", () => {
  it("extracts cfg keys from plugin and workspace-prefixed ids", () => {
    expect(extractDetectedConfigKey("plugin:ruyimg.smart-tomcat-pro:cfg-cfg-1")).toBe("cfg-1");
    expect(extractDetectedConfigKey("workspace:w1:plugin:ruyimg.smart-tomcat-pro:cfg-alpha")).toBe(
      "alpha",
    );
    expect(extractDetectedConfigKey("user:abc")).toBeNull();
  });

  it("hydrates from params.configJson and preserves custom fields", () => {
    const custom: SmartTomcatProConfig = {
      ...(JSON.parse(JSON.stringify(DEMO_SNAPSHOT.configs[0])) as SmartTomcatProConfig),
      id: "cfg-custom",
      httpPort: 9090,
      sslEnabled: true,
      sslPort: 9443,
      envVars: { APP_MODE: "staging" },
    };
    const snap = makeRunSnap({
      name: "Renamed In Dialog",
      allowParallel: true,
      params: { configJson: JSON.stringify(custom) },
    });

    const hydrated = hydrateConfigFromSnapshot(snap, DEMO_SNAPSHOT);
    expect(hydrated.id).toBe("cfg-custom");
    expect(hydrated.name).toBe("Renamed In Dialog");
    expect(hydrated.httpPort).toBe(9090);
    expect(hydrated.sslEnabled).toBe(true);
    expect(hydrated.sslPort).toBe(9443);
    expect(hydrated.allowMultipleInstances).toBe(true);
    expect(hydrated.envVars.APP_MODE).toBe("staging");
  });

  it("hydrates detected cfg-* entries from UiSnapshot configs", () => {
    const snap = makeRunSnap({
      id: "plugin:ruyimg.smart-tomcat-pro:cfg-cfg-1",
      name: "Tomcat 10",
      detected: true,
    });
    const hydrated = hydrateConfigFromSnapshot(snap, DEMO_SNAPSHOT);
    expect(hydrated.id).toBe("cfg-1");
    expect(hydrated.serverId).toBe("srv-demo-10");
    expect(hydrated.deployments[0]?.contextPath).toBe("/shop");
  });

  it("falls back to defaults when neither configJson nor stored config matches", () => {
    const snap = makeRunSnap({
      id: "user:brand-new",
      name: "Fresh Config",
    });
    const hydrated = hydrateConfigFromSnapshot(snap, DEMO_SNAPSHOT);
    expect(hydrated.name).toBe("Fresh Config");
    expect(hydrated.serverId).toBe("srv-demo-10");
    expect(hydrated.deployments).toHaveLength(1);
    expect(hydrated.deployments[0]?.sourcePath).toBe("src/main/webapp");

    const patch = buildRunConfigPatch(hydrated);
    expect(patch.command).toBe("java");
    expect(patch.debugAdapter).toBe("java-debug");
    expect(patch.allowParallel).toBe(false);
    expect("name" in patch).toBe(false);
    const params = patch.params as Record<string, string>;
    expect(params.configId).toBe(hydrated.id);
    expect(params.httpPort).toBe("8080");
    expect(params.contextPath).toBe("/shop");
  });

  it("validates server, ports, catalinaBase != catalinaHome, and deployments", () => {
    const base = JSON.parse(JSON.stringify(DEMO_SNAPSHOT.configs[0])) as SmartTomcatProConfig;
    expect(validateConfigFormErrors(base, DEMO_SNAPSHOT.servers, false)).toEqual({});

    const missingServer = { ...base, serverId: "" };
    expect(validateConfigFormErrors(missingServer, DEMO_SNAPSHOT.servers, false).serverId).toBeTruthy();

    const sameBase = {
      ...base,
      catalinaBase: `${DEMO_SNAPSHOT.servers[0].tomcatHome}/`,
    };
    expect(validateConfigFormErrors(sameBase, DEMO_SNAPSHOT.servers, false).catalinaBase).toContain(
      "CATALINA_HOME",
    );

    const dupPorts = { ...base, httpPort: 8005, adminPort: 8005 };
    expect(validateConfigFormErrors(dupPorts, DEMO_SNAPSHOT.servers, false).ports).toContain("8005");

    // Templates are allowed to have empty serverId and zero deployments.
    const templateDraft = { ...base, serverId: "", deployments: [] };
    expect(validateConfigFormErrors(templateDraft, [], true)).toEqual({});
  });
});

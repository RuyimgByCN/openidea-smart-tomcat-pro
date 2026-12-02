import { describe, expect, it } from "vitest";
import {
  formatAppUrl,
  formatDeploymentUrl,
  minJdkForTomcat,
  normalizeContextPath,
  validateConfigForm,
} from "../bridge";
import { DEMO_SNAPSHOT, type SmartTomcatProConfig } from "../types";

function cloneDemoConfig(): SmartTomcatProConfig {
  return JSON.parse(JSON.stringify(DEMO_SNAPSHOT.configs[0])) as SmartTomcatProConfig;
}

describe("SmartTomcat Pro validation and URL formatting", () => {
  it("normalizes context paths and formats HTTP/HTTPS URLs", () => {
    expect(normalizeContextPath("")).toBe("/");
    expect(normalizeContextPath("shop/")).toBe("/shop");
    expect(normalizeContextPath("/api/v1/")).toBe("/api/v1");

    const cfg = cloneDemoConfig();
    expect(formatAppUrl(cfg)).toBe("http://localhost:8080/shop/");
    cfg.sslEnabled = true;
    cfg.sslPort = 8443;
    expect(formatDeploymentUrl(cfg, "/admin")).toBe("https://localhost:8443/admin/");
  });

  it("allows adminPort 0 (disabled) and rejects duplicate active context paths", () => {
    const cfg = cloneDemoConfig();
    cfg.adminPort = 0;
    expect(validateConfigForm(cfg)).toBeNull();

    cfg.deployments.push({
      id: "dep-2",
      active: true,
      kind: "war",
      name: "shop.war",
      sourcePath: "target/shop.war",
      contextPath: "shop/",
      modulePath: ".",
      moduleKey: "",
      artifactId: "",
      contextXmlPath: "",
    });
    expect(validateConfigForm(cfg)).toContain("Duplicate active context path");

    cfg.deployments[1].contextPath = "/admin";
    expect(validateConfigForm(cfg)).toBeNull();
  });

  it("allows zero active deployments only when deployTomcatApps is enabled", () => {
    const cfg = cloneDemoConfig();
    cfg.deployments[0].active = false;
    cfg.deployTomcatApps = false;
    expect(validateConfigForm(cfg)).toContain("at least one deployment");

    cfg.deployTomcatApps = true;
    expect(validateConfigForm(cfg)).toBeNull();
  });

  it("computes minimum JDK requirements per Tomcat major version", () => {
    expect(minJdkForTomcat(11)).toBe(17);
    expect(minJdkForTomcat(10)).toBe(11);
    expect(minJdkForTomcat(9)).toBe(8);
  });
});

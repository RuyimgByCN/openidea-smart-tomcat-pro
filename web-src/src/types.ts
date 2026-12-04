export type DeploymentKind = "directory" | "exploded" | "war" | "artifact";
export type BeforeLaunchTaskKind = "auto-build" | "maven-goal" | "gradle-task" | "clean-work";

export interface TomcatUser {
  username: string;
  password: string;
  roles: string;
}

export interface TomcatServer {
  id: string;
  name: string;
  tomcatHome: string;
  version: string;
  majorVersion: number;
  isTomee: boolean;
  defaultHttpPort: number;
  defaultAdminPort: number;
  isDefault: boolean;
  managedInstall: boolean;
  importedUsers: TomcatUser[];
  managedUsers: TomcatUser[];
}

export interface JdkInfo {
  id: string;
  name: string;
  home: string;
  version: string;
  majorVersion: number;
  vendor: string;
}

export interface DeploymentSpec {
  id: string;
  active: boolean;
  kind: DeploymentKind;
  name: string;
  sourcePath: string;
  contextPath: string;
  modulePath: string;
  moduleKey: string;
  artifactId: string;
  contextXmlPath: string;
}

export interface BeforeLaunchTask {
  id: string;
  enabled: boolean;
  kind: BeforeLaunchTaskKind;
  label: string;
  modulePath: string;
  goalOrTask: string;
}

export interface SmartTomcatProConfig {
  id: string;
  name: string;
  projectRoot: string;
  serverId: string;
  jreHome: string;
  catalinaBase: string;
  httpPort: number;
  adminPort: number;
  ajpEnabled: boolean;
  ajpPort: number;
  sslEnabled: boolean;
  sslPort: number;
  sslKeystorePath: string;
  sslKeystorePass: string;
  sslKeystoreAlias: string;
  uriEncoding: string;
  vmOptions: string;
  envVars: Record<string, string>;
  passParentEnvs: boolean;
  extraClasspath: string[];
  reloadable: boolean;
  allowLinking: boolean;
  cachingAllowed: boolean;
  cacheMaxSize: number;
  openBrowser: boolean;
  deployTomcatApps: boolean;
  preserveSessions: boolean;
  allowMultipleInstances: boolean;
  cleanWorkDir: boolean;
  includeProvided: boolean;
  preserveCustomConf: boolean;
  deployments: DeploymentSpec[];
  beforeLaunchTasks: BeforeLaunchTask[];
}

export interface DetectedArtifact {
  id: string;
  kind: DeploymentKind;
  name: string;
  sourcePath: string;
  modulePath: string;
  moduleKey: string;
  suggestedContextPath: string;
  buildTool: string;
  hasWebXml: boolean;
  packaging: string;
}

export interface RunningSession {
  operationId: string;
  configId: string;
  configName: string;
  instanceIndex: number;
  projectRoot: string;
  httpPort: number;
  adminPort: number;
  sslEnabled: boolean;
  sslPort: number;
  contextPath: string;
  urls: string[];
  debug: boolean;
  url: string;
}

export interface DeploymentPreview {
  id: string;
  name: string;
  kind: string;
  contextPath: string;
  contextFileName: string;
  docBase: string;
  contextXml: string;
  classesDirs: string[];
  jarFiles: string[];
  missingArtifacts: string[];
}

export interface ConfigPreview {
  serverXml: string;
  tomcatUsersXml: string;
  contextXml: string;
  contextFileName: string;
  catalinaBase: string;
  deployments: DeploymentPreview[];
  classesDirs: string[];
  jarFiles: string[];
  missingArtifacts: string[];
  portsSummary: string;
}

export interface LogsResult {
  files: string[];
  selectedFile: string;
  selectedFilePath: string;
  content: string;
}

export interface TomcatReleaseEntry {
  major: number;
  version: string;
  label: string;
  downloadUrl: string;
  archiveUrl: string;
  installed: boolean;
  installedPath: string;
}

export interface HttpsStatus {
  os: string;
  mkcertAvailable: boolean;
  mkcertPath: string;
  caCertPath: string;
  caExists: boolean;
  caTrusted: boolean;
  keystorePath: string;
  keystoreExists: boolean;
  trustCommand: string;
}

export interface HttpsSetupResult {
  ok: boolean;
  mode: string;
  keystorePath: string;
  keystorePass: string;
  keystoreAlias: string;
  caCertPath: string;
  caTrusted: boolean;
  trustCommand: string;
  steps: string[];
}

export interface FileEntryItem {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
}

export interface UiSnapshot {
  projectRoot: string;
  projectName: string;
  buildTool: string;
  servers: TomcatServer[];
  jdks: JdkInfo[];
  configs: SmartTomcatProConfig[];
  sessions: RunningSession[];
  detectedArtifacts: DetectedArtifact[];
  modulePaths: string[];
  previews: Record<string, ConfigPreview>;
  pluginDir: string;
  tomcatInstallDir: string;
  configureTipDismissed: boolean;
  defaults: {
    httpPort: number;
    adminPort: number;
    vmOptions: string;
    openBrowser: boolean;
    beforeLaunchBuild: string;
  };
}

export interface InitPayload {
  op: "init";
  view?: string;
  locale: string;
  pending: { tab?: string; extra?: Record<string, unknown> } | null;
  snapshot: UiSnapshot;
}

export type MainTabKey = "config" | "servers" | "preview";

export const DEMO_SNAPSHOT: UiSnapshot = {
  projectRoot: "/workspace/shop-web",
  projectName: "shop-web",
  buildTool: "maven",
  servers: [
    {
      id: "srv-demo-10",
      name: "Tomcat 10.1.52",
      tomcatHome: "/opt/homebrew/opt/tomcat/libexec",
      version: "10.1.52",
      majorVersion: 10,
      isTomee: false,
      defaultHttpPort: 8080,
      defaultAdminPort: 8005,
      isDefault: true,
      managedInstall: false,
      importedUsers: [
        { username: "admin", password: "******", roles: "admin,tomcat,manager-gui" },
      ],
      managedUsers: [
        { username: "tomcat", password: "changeit", roles: "manager-gui,manager-jmx" },
      ],
    },
  ],
  jdks: [
    {
      id: "/Library/Java/JavaVirtualMachines/zulu-17.jdk/Contents/Home",
      name: "Azul Zulu 17.0.12",
      home: "/Library/Java/JavaVirtualMachines/zulu-17.jdk/Contents/Home",
      version: "17.0.12",
      majorVersion: 17,
      vendor: "Azul Systems, Inc.",
    },
  ],
  configs: [
    {
      id: "cfg-1",
      name: "Tomcat 10",
      projectRoot: "/workspace/shop-web",
      serverId: "srv-demo-10",
      jreHome: "",
      catalinaBase: "",
      httpPort: 8080,
      adminPort: 8005,
      ajpEnabled: false,
      ajpPort: 8009,
      sslEnabled: false,
      sslPort: 8443,
      sslKeystorePath: "",
      sslKeystorePass: "",
      sslKeystoreAlias: "",
      uriEncoding: "UTF-8",
      vmOptions: "-Dfile.encoding=UTF-8 -Xmx512m",
      envVars: { SPRING_PROFILES_ACTIVE: "dev" },
      passParentEnvs: true,
      extraClasspath: [],
      reloadable: true,
      allowLinking: false,
      cachingAllowed: true,
      cacheMaxSize: 102400,
      openBrowser: true,
      deployTomcatApps: false,
      preserveSessions: false,
      allowMultipleInstances: false,
      cleanWorkDir: false,
      includeProvided: false,
      preserveCustomConf: false,
      deployments: [
        {
          id: "dep-1",
          active: true,
          kind: "directory",
          name: "shop-web",
          sourcePath: "src/main/webapp",
          contextPath: "/shop",
          modulePath: ".",
          moduleKey: "com.example:shop-web",
          artifactId: "art-dir-demo",
          contextXmlPath: "",
        },
      ],
      beforeLaunchTasks: [
        {
          id: "task-1",
          enabled: true,
          kind: "auto-build",
          label: "Build",
          modulePath: ".",
          goalOrTask: "",
        },
      ],
    },
  ],
  sessions: [],
  detectedArtifacts: [
    {
      id: "art-dir-demo",
      kind: "directory",
      name: "shop-web",
      sourcePath: "src/main/webapp",
      modulePath: ".",
      moduleKey: "com.example:shop-web",
      suggestedContextPath: "/shop",
      buildTool: "maven",
      hasWebXml: true,
      packaging: "war",
    },
  ],
  modulePaths: ["."],
  previews: {},
  pluginDir: "/Users/demo/.openidea/plugins/ruyimg.smart-tomcat-pro",
  tomcatInstallDir: "/Users/demo/.openidea/plugins/ruyimg.smart-tomcat-pro/tomcats",
  configureTipDismissed: false,
  defaults: {
    httpPort: 8080,
    adminPort: 8005,
    vmOptions: "-Dfile.encoding=UTF-8",
    openBrowser: false,
    beforeLaunchBuild: "auto",
  },
};

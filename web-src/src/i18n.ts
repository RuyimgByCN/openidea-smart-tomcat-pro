export interface I18nStrings {
  appTitle: string;
  proBadge: string;
  refresh: string;
  settings: string;
  editInRunConfigs: string;
  browseFile: string;
  tabs: {
    config: string;
    servers: string;
    preview: string;
  };
  configSubTabs: {
    configuration: string;
    logs: string;
  };
  newConfig: string;
  importIdea: string;
  noConfigs: string;
  run: string;
  debug: string;
  restart: string;
  stop: string;
  build: string;
  openBrowser: string;
  save: string;
  saved: string;
  duplicate: string;
  delete: string;
  runningBadge: string;
  debugBadge: string;
  browse: string;
  configure: string;
  allowMultipleInstances: string;
  configureTip: string;
  dismissTip: string;
  jdkCompatWarn: string;
  fields: {
    name: string;
    server: string;
    selectServer: string;
    manageServers: string;
    jdk: string;
    projectSdk: string;
    detectJdks: string;
    httpPort: string;
    sslPort: string;
    sslEnabled: string;
    guidedHttps: string;
    advancedSettings: string;
    vmOptions: string;
    envVars: string;
    addEnv: string;
    passParentEnvs: string;
    catalinaBase: string;
    catalinaBasePlaceholder: string;
    adminPort: string;
    adminPortPlaceholder: string;
    ajpPort: string;
    ajpEnabled: string;
    deployTomcatApps: string;
    preserveSessions: string;
    sslKeystorePath: string;
    sslKeystorePlaceholder: string;
    sslKeystorePass: string;
    sslKeystoreAlias: string;
    uriEncoding: string;
    cacheMaxSize: string;
    extraClasspath: string;
    addClasspath: string;
    flagsTitle: string;
    reloadable: string;
    allowLinking: string;
    cachingAllowed: string;
    openBrowserOpt: string;
    cleanWorkDir: string;
    includeProvided: string;
    preserveCustomConf: string;
  };
  deploymentsSection: {
    title: string;
    addDirectory: string;
    addExploded: string;
    addWar: string;
    addArtifact: string;
    edit: string;
    remove: string;
    moveUp: string;
    moveDown: string;
    colActive: string;
    colName: string;
    colType: string;
    colContextPath: string;
    empty: string;
    modalAddTitle: string;
    modalEditTitle: string;
    quickPickLabel: string;
    sourcePath: string;
    modulePath: string;
    contextXmlPath: string;
    contextXmlPlaceholder: string;
    browseDir: string;
    pickFileInDir: string;
    apply: string;
    cancel: string;
  };
  beforeLaunchSection: {
    title: string;
    addTask: string;
    edit: string;
    remove: string;
    moveUp: string;
    moveDown: string;
    empty: string;
    kindAuto: string;
    kindMaven: string;
    kindGradle: string;
    kindClean: string;
    goalLabel: string;
    moduleLabel: string;
  };
  serversTab: {
    title: string;
    autoDetect: string;
    addLocal: string;
    downloadTomcat: string;
    addByPath: string;
    add: string;
    setDefault: string;
    remove: string;
    defaultBadge: string;
    tomeeBadge: string;
    managedBadge: string;
    empty: string;
    selectServerHint: string;
    generalTab: string;
    usersTab: string;
    serverName: string;
    saveName: string;
    tomcatHome: string;
    version: string;
    type: string;
    minJdk: string;
    portsLabel: string;
    usersHelp: string;
    importedGroup: string;
    importedSub: string;
    managedGroup: string;
    managedSub: string;
    reloadUsers: string;
    addUser: string;
    editUser: string;
    removeUser: string;
    colUsername: string;
    colPassword: string;
    colRoles: string;
    noImportedUsers: string;
    noManagedUsers: string;
    rolePresets: string;
    showPassword: string;
    hidePassword: string;
  };
  downloadModal: {
    title: string;
    subtitle: string;
    installDir: string;
    loading: string;
    downloadInstall: string;
    installedBadge: string;
    downloading: string;
    close: string;
  };
  httpsModal: {
    title: string;
    subtitle: string;
    statusTitle: string;
    mkcertStatus: string;
    available: string;
    notFound: string;
    caStatus: string;
    trusted: string;
    untrusted: string;
    notCreated: string;
    modeMkcert: string;
    modeLocalCa: string;
    modeCustom: string;
    keystorePath: string;
    keystorePass: string;
    keystoreAlias: string;
    generateBtn: string;
    verifyTrustBtn: string;
    trustCmdLabel: string;
    copyCmd: string;
    applyToConfig: string;
    close: string;
  };
  previewTab: {
    noConfig: string;
    refreshPreview: string;
    openServerXml: string;
    openContextXml: string;
    openUsersXml: string;
    cleanCache: string;
    copyActive: string;
    contextXmlTab: string;
    serverXmlTab: string;
    usersXmlTab: string;
    deploymentSelect: string;
    serverXmlEmptyHint: string;
    serverPortsTitle: string;
    classesTitle: string;
    jarsTitle: string;
    missingTitle: string;
    filterPlaceholder: string;
  };
  logsTab: {
    noConfig: string;
    refreshLogs: string;
    clearLogs: string;
    copyLogs: string;
    openInEditor: string;
    autoRefresh: string;
    tailLines: string;
    levelAll: string;
    searchPlaceholder: string;
    noLogs: string;
  };
  buildSuccess: string;
  importedCount: string;
  importedNone: string;
}

const EN: I18nStrings = {
  appTitle: "SmartTomcat Pro",
  proBadge: "PRO",
  refresh: "Refresh",
  settings: "Settings...",
  editInRunConfigs: "Edit in Run Configs",
  browseFile: "Browse File...",
  tabs: {
    config: "Configurations",
    servers: "Tomcat Servers",
    preview: "Preview",
  },
  configSubTabs: {
    configuration: "Configuration",
    logs: "Logs",
  },
  newConfig: "New Config",
  importIdea: "Import IDEA",
  noConfigs: "No SmartTomcat Pro configurations yet. Create one or import from IntelliJ IDEA.",
  run: "Run",
  debug: "Debug",
  restart: "Restart",
  stop: "Stop",
  build: "Build",
  openBrowser: "Browser",
  save: "Save",
  saved: "Saved",
  duplicate: "Duplicate",
  delete: "Delete",
  runningBadge: "RUNNING",
  debugBadge: "DEBUG",
  browse: "Browse",
  configure: "Configure...",
  allowMultipleInstances: "Allow multiple instances",
  configureTip:
    "Tip: Click Configure... to edit Tomcat server settings, download Apache Tomcat, or manage Imported/Managed tomcat-users.xml accounts.",
  dismissTip: "Dismiss",
  jdkCompatWarn: "Selected JDK may be older than required for this Tomcat version",
  fields: {
    name: "Name:",
    server: "Tomcat server:",
    selectServer: "-- Select Tomcat server --",
    manageServers: "Manage Servers",
    jdk: "JDK:",
    projectSdk: "Project / Default JDK",
    detectJdks: "Rescan JDKs",
    httpPort: "HTTP port:",
    sslPort: "HTTPs port:",
    sslEnabled: "Enable HTTPs",
    guidedHttps: "Guided HTTPS Setup...",
    advancedSettings: "Advanced Settings",
    vmOptions: "VM options:",
    envVars: "Env variables:",
    addEnv: "+ Add Var",
    passParentEnvs: "Pass parent environments",
    catalinaBase: "Catalina base:",
    catalinaBasePlaceholder: "Auto-managed isolated CATALINA_BASE per configuration",
    adminPort: "Admin port:",
    adminPortPlaceholder: "8005 (0 to disable)",
    ajpPort: "AJP port:",
    ajpEnabled: "Enable AJP",
    deployTomcatApps: "Deploy applications configured in Tomcat instance",
    preserveSessions: "Preserve sessions across restarts and redeploys",
    sslKeystorePath: "SSL Keystore path:",
    sslKeystorePlaceholder: "Leave empty to auto-generate dev PKCS12 keystore",
    sslKeystorePass: "SSL Keystore password:",
    sslKeystoreAlias: "SSL Key alias:",
    uriEncoding: "URI Encoding:",
    cacheMaxSize: "Cache Max Size (KB):",
    extraClasspath: "Extra Classpath (Dirs / JARs):",
    addClasspath: "+ Add Entry",
    flagsTitle: "Runtime & Deployment Options",
    reloadable: "Reloadable Context",
    allowLinking: "Allow Symlink Linking",
    cachingAllowed: "WebResources Caching",
    openBrowserOpt: "Open browser after launch",
    cleanWorkDir: "Clean work/ directory before launch",
    includeProvided: "Include Maven/Gradle provided scope JARs",
    preserveCustomConf: "Preserve customized conf/ files in CATALINA_BASE",
  },
  deploymentsSection: {
    title: "Deployments",
    addDirectory: "+ Directory",
    addExploded: "+ Exploded",
    addWar: "+ WAR",
    addArtifact: "+ Artifact",
    edit: "Edit",
    remove: "Remove",
    moveUp: "Up",
    moveDown: "Down",
    colActive: "Active",
    colName: "Name",
    colType: "Type",
    colContextPath: "Context Path",
    empty: "No deployments configured yet. Add a Directory, Exploded dir, WAR file, or IDEA Artifact.",
    modalAddTitle: "Add Deployment",
    modalEditTitle: "Edit Deployment",
    quickPickLabel: "Quick pick detected webapp / WAR / artifact:",
    sourcePath: "Source path (Directory or .war):",
    modulePath: "Owning module path:",
    contextXmlPath: "Custom context.xml (optional):",
    contextXmlPlaceholder: "Optional custom context.xml (auto-merges META-INF/context.xml)",
    browseDir: "Browse Dir...",
    pickFileInDir: "Pick .war / File...",
    apply: "Apply",
    cancel: "Cancel",
  },
  beforeLaunchSection: {
    title: "Before launch",
    addTask: "+ Add Task",
    edit: "Edit",
    remove: "Remove",
    moveUp: "Up",
    moveDown: "Down",
    empty: "No before-launch tasks configured.",
    kindAuto: "Auto Build (Maven / Gradle)",
    kindMaven: "Maven Goal",
    kindGradle: "Gradle Task",
    kindClean: "Clean Tomcat work/",
    goalLabel: "Goal / Task:",
    moduleLabel: "Module:",
  },
  serversTab: {
    title: "Tomcat Servers",
    autoDetect: "Auto-Detect",
    addLocal: "Add Local...",
    downloadTomcat: "Download Tomcat...",
    addByPath: "Enter Tomcat home path (containing bin/bootstrap.jar)...",
    add: "Add",
    setDefault: "Set Default",
    remove: "Remove",
    defaultBadge: "Default",
    tomeeBadge: "TomEE",
    managedBadge: "Downloaded",
    empty: "No Tomcat servers configured. Click Auto-Detect, Add Local..., or Download Tomcat...",
    selectServerHint: "Select a Tomcat server on the left to inspect or configure users.",
    generalTab: "General",
    usersTab: "Tomcat Users",
    serverName: "Name:",
    saveName: "Rename",
    tomcatHome: "Tomcat home:",
    version: "Version:",
    type: "Distribution:",
    minJdk: "Minimum JDK:",
    portsLabel: "Default ports:",
    usersHelp:
      "Imported users are read from CATALINA_HOME/conf/tomcat-users.xml. Managed users are stored in SmartTomcat Pro and merged into runtime CATALINA_BASE/conf/tomcat-users.xml on launch.",
    importedGroup: "Imported",
    importedSub: "from Tomcat home",
    managedGroup: "Managed",
    managedSub: "in SmartTomcat Pro",
    reloadUsers: "Reload from Home",
    addUser: "+ Add User",
    editUser: "Edit",
    removeUser: "Remove",
    colUsername: "Username",
    colPassword: "Password",
    colRoles: "Roles",
    noImportedUsers: "No users found in CATALINA_HOME/conf/tomcat-users.xml.",
    noManagedUsers: "No managed users yet. Click + Add User to configure manager/admin accounts.",
    rolePresets: "Quick roles:",
    showPassword: "Show",
    hidePassword: "Hide",
  },
  downloadModal: {
    title: "Download Apache Tomcat",
    subtitle: "Download official Apache Tomcat binary distributions with SHA-512 verification.",
    installDir: "Install directory:",
    loading: "Fetching Apache Tomcat release index...",
    downloadInstall: "Download & Install",
    installedBadge: "Installed",
    downloading: "Downloading and verifying SHA-512...",
    close: "Close",
  },
  httpsModal: {
    title: "Trusted Localhost HTTPS Setup",
    subtitle: "Configure HTTPS on localhost with mkcert or an IDE-managed Local Dev CA.",
    statusTitle: "Current Environment Status",
    mkcertStatus: "mkcert:",
    available: "Available",
    notFound: "Not found",
    caStatus: "Local Dev CA:",
    trusted: "Trusted",
    untrusted: "Not yet trusted by OS",
    notCreated: "Not generated yet",
    modeMkcert: "mkcert (Auto-Trusted)",
    modeLocalCa: "Local Dev CA + SAN (keytool)",
    modeCustom: "Custom Keystore",
    keystorePath: "Keystore path (.p12 / .jks):",
    keystorePass: "Keystore password:",
    keystoreAlias: "Key alias (optional):",
    generateBtn: "Generate Trusted Certificate",
    verifyTrustBtn: "Re-verify Trust",
    trustCmdLabel: "Run this command once to trust the Local Dev CA in your OS keychain:",
    copyCmd: "Copy Command",
    applyToConfig: "Apply to Configuration",
    close: "Close",
  },
  previewTab: {
    noConfig: "Select or create a SmartTomcat Pro configuration first.",
    refreshPreview: "Refresh Preview",
    openServerXml: "Edit server.xml",
    openContextXml: "Edit context.xml",
    openUsersXml: "Edit tomcat-users.xml",
    cleanCache: "Clean Cache",
    copyActive: "Copy XML",
    contextXmlTab: "context.xml",
    serverXmlTab: "server.xml",
    usersXmlTab: "tomcat-users.xml",
    deploymentSelect: "Deployment:",
    serverXmlEmptyHint:
      "Click 'Refresh Preview' to render the patched server.xml from CATALINA_HOME/conf/server.xml.",
    serverPortsTitle: "Connector & Runtime Summary",
    classesTitle: "Mounted /WEB-INF/classes Directories",
    jarsTitle: "Mounted /WEB-INF/lib JARs",
    missingTitle: "Unresolved Dependencies (build or resolve Maven/Gradle)",
    filterPlaceholder: "Filter classes directories or JAR paths...",
  },
  logsTab: {
    noConfig: "Select or create a SmartTomcat Pro configuration first.",
    refreshLogs: "Refresh",
    clearLogs: "Clear Logs",
    copyLogs: "Copy",
    openInEditor: "Open in Editor",
    autoRefresh: "Auto-refresh",
    tailLines: "Tail",
    levelAll: "All Levels",
    searchPlaceholder: "Filter log lines...",
    noLogs: "No log files in CATALINA_BASE/logs yet. Start the server and click Refresh.",
  },
  buildSuccess: "Before-launch build succeeded",
  importedCount: "Imported IntelliJ IDEA configurations:",
  importedNone: "No new SmartTomcat / SmartTomcat Pro configurations found in .idea/ or .run/.",
};

const ZH_CN: I18nStrings = {
  appTitle: "SmartTomcat Pro",
  proBadge: "PRO",
  refresh: "刷新",
  settings: "插件设置...",
  editInRunConfigs: "在运行配置中编辑",
  browseFile: "浏览文件...",
  tabs: {
    config: "运行配置",
    servers: "Tomcat 服务器",
    preview: "配置预览",
  },
  configSubTabs: {
    configuration: "配置",
    logs: "日志",
  },
  newConfig: "新建配置",
  importIdea: "导入 IDEA",
  noConfigs: "尚未创建 SmartTomcat Pro 运行配置。点击新建或从 IntelliJ IDEA 导入。",
  run: "运行",
  debug: "调试",
  restart: "重启",
  stop: "停止",
  build: "构建",
  openBrowser: "浏览器",
  save: "保存",
  saved: "已保存",
  duplicate: "复制",
  delete: "删除",
  runningBadge: "运行中",
  debugBadge: "调试中",
  browse: "浏览",
  configure: "配置...",
  allowMultipleInstances: "允许运行多个实例",
  configureTip:
    "提示：点击「配置...」可管理 Tomcat 服务器、在线下载 Apache Tomcat，或配置 Imported/Managed tomcat-users.xml 用户。",
  dismissTip: "不再提示",
  jdkCompatWarn: "所选 JDK 版本可能低于当前 Tomcat 所需的最低 JDK 版本",
  fields: {
    name: "名称:",
    server: "Tomcat 服务器:",
    selectServer: "-- 选择 Tomcat 服务器 --",
    manageServers: "管理服务器",
    jdk: "JDK:",
    projectSdk: "项目 / 默认 JDK",
    detectJdks: "重新扫描 JDK",
    httpPort: "HTTP 端口:",
    sslPort: "HTTPs 端口:",
    sslEnabled: "启用 HTTPs",
    guidedHttps: "本地 HTTPS 向导...",
    advancedSettings: "高级设置",
    vmOptions: "VM 参数:",
    envVars: "环境变量:",
    addEnv: "+ 添加变量",
    passParentEnvs: "继承父进程环境变量",
    catalinaBase: "Catalina base:",
    catalinaBasePlaceholder: "留空则按配置自动分配隔离的 CATALINA_BASE",
    adminPort: "Admin 端口:",
    adminPortPlaceholder: "8005（填 0 禁用）",
    ajpPort: "AJP 端口:",
    ajpEnabled: "启用 AJP",
    deployTomcatApps: "部署 Tomcat 实例中已配置的应用 (webapps/)",
    preserveSessions: "在重启和重新部署时保留 Session",
    sslKeystorePath: "SSL 密钥库路径:",
    sslKeystorePlaceholder: "留空则自动生成开发用 PKCS12 证书",
    sslKeystorePass: "SSL 密钥库密码:",
    sslKeystoreAlias: "SSL 证书别名:",
    uriEncoding: "URI 编码:",
    cacheMaxSize: "资源缓存上限 (KB):",
    extraClasspath: "附加类路径 (目录 / JAR):",
    addClasspath: "+ 添加条目",
    flagsTitle: "运行与部署选项",
    reloadable: "热重载 Context (reloadable)",
    allowLinking: "允许符号链接 (allowLinking)",
    cachingAllowed: "启用静态资源缓存",
    openBrowserOpt: "启动就绪后自动打开浏览器",
    cleanWorkDir: "启动前清理 work/ 缓存目录",
    includeProvided: "挂载 Maven/Gradle provided 依赖 JAR",
    preserveCustomConf: "保留 CATALINA_BASE/conf 中手工修改的配置",
  },
  deploymentsSection: {
    title: "部署列表 (Deployments)",
    addDirectory: "+ 目录",
    addExploded: "+ Exploded",
    addWar: "+ WAR 包",
    addArtifact: "+ Artifact",
    edit: "编辑",
    remove: "移除",
    moveUp: "上移",
    moveDown: "下移",
    colActive: "启用",
    colName: "名称",
    colType: "类型",
    colContextPath: "上下文路径",
    empty: "尚未添加任何部署。支持同时添加 Directory、Exploded 目录、WAR 包或 IDEA Artifact。",
    modalAddTitle: "添加部署项",
    modalEditTitle: "编辑部署项",
    quickPickLabel: "快速选择探测到的 Webapp / WAR / Artifact:",
    sourcePath: "部署源路径 (目录或 .war):",
    modulePath: "所属模块路径:",
    contextXmlPath: "自定义 context.xml (可选):",
    contextXmlPlaceholder: "可选自定义 context.xml（默认自动合并 META-INF/context.xml）",
    browseDir: "浏览目录...",
    pickFileInDir: "选择 .war / 文件...",
    apply: "确定",
    cancel: "取消",
  },
  beforeLaunchSection: {
    title: "启动前任务 (Before launch)",
    addTask: "+ 添加任务",
    edit: "编辑",
    remove: "移除",
    moveUp: "上移",
    moveDown: "下移",
    empty: "未配置启动前任务。",
    kindAuto: "自动构建 (Maven / Gradle)",
    kindMaven: "Maven 目标",
    kindGradle: "Gradle 任务",
    kindClean: "清理 Tomcat work/",
    goalLabel: "目标 / 任务:",
    moduleLabel: "模块:",
  },
  serversTab: {
    title: "Tomcat 服务器",
    autoDetect: "自动探测",
    addLocal: "添加本地...",
    downloadTomcat: "下载 Tomcat...",
    addByPath: "输入 Tomcat 安装目录路径（需包含 bin/bootstrap.jar）...",
    add: "添加",
    setDefault: "设为默认",
    remove: "移除",
    defaultBadge: "默认",
    tomeeBadge: "TomEE",
    managedBadge: "IDE 下载",
    empty: "暂无 Tomcat 服务器。请点击「自动探测」、「添加本地...」或「下载 Tomcat...」。",
    selectServerHint: "请在左侧选择一个 Tomcat 服务器以查看详情或管理用户。",
    generalTab: "常规信息",
    usersTab: "Tomcat 用户",
    serverName: "名称:",
    saveName: "保存名称",
    tomcatHome: "Tomcat 目录:",
    version: "版本:",
    type: "发行版:",
    minJdk: "最低 JDK:",
    portsLabel: "默认端口:",
    usersHelp:
      "Imported 用户从 CATALINA_HOME/conf/tomcat-users.xml 只读导入；Managed 用户保存在 SmartTomcat Pro 中，启动时自动合并写入运行时 CATALINA_BASE/conf/tomcat-users.xml。",
    importedGroup: "Imported",
    importedSub: "来自 Tomcat 安装目录",
    managedGroup: "Managed",
    managedSub: "SmartTomcat Pro 托管",
    reloadUsers: "重新读取目录用户",
    addUser: "+ 添加用户",
    editUser: "编辑",
    removeUser: "删除",
    colUsername: "用户名",
    colPassword: "密码",
    colRoles: "角色 (Roles)",
    noImportedUsers: "CATALINA_HOME/conf/tomcat-users.xml 中未发现用户。",
    noManagedUsers: "暂无托管用户。点击「+ 添加用户」配置 manager-gui 等账号。",
    rolePresets: "常用角色:",
    showPassword: "显示",
    hidePassword: "隐藏",
  },
  downloadModal: {
    title: "下载 Apache Tomcat",
    subtitle: "直接从 Apache 官方镜像下载并校验 SHA-512，自动注册到服务器列表。",
    installDir: "安装存放目录:",
    loading: "正在获取 Apache Tomcat 版本列表...",
    downloadInstall: "下载并安装",
    installedBadge: "已安装",
    downloading: "正在下载并校验 SHA-512...",
    close: "关闭",
  },
  httpsModal: {
    title: "受信任本地 HTTPS 配置向导",
    subtitle: "通过 mkcert 或 IDE 托管本地开发 CA 快速配置 localhost 受信任 HTTPS 证书。",
    statusTitle: "当前环境状态",
    mkcertStatus: "mkcert 工具:",
    available: "已安装",
    notFound: "未检测到",
    caStatus: "本地开发 CA:",
    trusted: "已被系统信任",
    untrusted: "尚未导入系统信任库",
    notCreated: "尚未生成",
    modeMkcert: "mkcert (自动受信任)",
    modeLocalCa: "本地开发 CA + SAN (keytool)",
    modeCustom: "自定义密钥库",
    keystorePath: "密钥库路径 (.p12 / .jks):",
    keystorePass: "密钥库密码:",
    keystoreAlias: "证书别名 (可选):",
    generateBtn: "生成受信任本地证书",
    verifyTrustBtn: "重新检查信任状态",
    trustCmdLabel: "在终端执行一次以下命令将本地开发 CA 加入系统信任库：",
    copyCmd: "复制命令",
    applyToConfig: "应用到当前运行配置",
    close: "关闭",
  },
  previewTab: {
    noConfig: "请先选择或创建一个 SmartTomcat Pro 运行配置。",
    refreshPreview: "刷新预览",
    openServerXml: "编辑 server.xml",
    openContextXml: "编辑 context.xml",
    openUsersXml: "编辑 tomcat-users.xml",
    cleanCache: "清理缓存",
    copyActive: "复制 XML",
    contextXmlTab: "context.xml",
    serverXmlTab: "server.xml",
    usersXmlTab: "tomcat-users.xml",
    deploymentSelect: "部署项:",
    serverXmlEmptyHint: "点击「刷新预览」以基于 CATALINA_HOME/conf/server.xml 生成补丁结果。",
    serverPortsTitle: "端口与运行时摘要",
    classesTitle: "挂载的 /WEB-INF/classes 目录",
    jarsTitle: "挂载的 /WEB-INF/lib JAR 依赖",
    missingTitle: "未在本地缓存中找到的依赖（请先构建项目）",
    filterPlaceholder: "过滤 classes 目录或 JAR 路径...",
  },
  logsTab: {
    noConfig: "请先选择或创建一个 SmartTomcat Pro 运行配置。",
    refreshLogs: "刷新",
    clearLogs: "清空日志",
    copyLogs: "复制",
    openInEditor: "在编辑器打开",
    autoRefresh: "自动刷新",
    tailLines: "末尾行数",
    levelAll: "全部级别",
    searchPlaceholder: "过滤日志内容...",
    noLogs: "CATALINA_BASE/logs 下暂无日志文件。启动服务器后点击「刷新」查看。",
  },
  buildSuccess: "启动前构建完成",
  importedCount: "成功导入 IntelliJ IDEA 运行配置数量：",
  importedNone: "未在 .idea/ 或 .run/ 中发现新的 SmartTomcat / SmartTomcat Pro 配置。",
};

export function detectUiLocale(explicit?: string): string {
  const raw = (explicit ?? (typeof navigator !== "undefined" ? navigator.language : "en")).toLowerCase();
  return raw.startsWith("zh") ? "zh-CN" : "en";
}

export function getMessages(locale: string): I18nStrings {
  return locale.toLowerCase().startsWith("zh") ? ZH_CN : EN;
}

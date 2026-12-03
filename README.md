# SmartTomcat Pro for OpenIDEA (`ruyimg.smart-tomcat-pro`)

1:1 port of JetBrains **SmartTomcat Pro** (`24555-smarttomcat-pro`) to OpenIDEA (`engines.openidea = "^1.20"`): native **Run | Edit Configurations… → Servers → SmartTomcat Pro** form via `[[contributes.runConfigTypes]]`, pre-launch materialization (`prepareCommand`), graceful `DirectStop` shutdown (`stopCommand`), unlimited multi-deployment Tomcat 7–11 & TomEE runner, **Directory / Exploded / WAR / IntelliJ Artifact** deployments, Tomcat Server Manager with in-IDE **Download Apache Tomcat** and **Imported / Managed `tomcat-users.xml`**, **Guided Trusted Localhost HTTPS**, **JDK Selection**, **Before Launch** Maven/Gradle pipeline, **Preserve Sessions**, **Allow Multiple Instances**, **Deploy Tomcat `webapps/`**, Services tool window, and live Java Debug & HotSwap.

## Feature Parity with JetBrains SmartTomcat Pro

| Feature | SmartTomcat Pro (JetBrains) | `openidea-smart-tomcat-pro` (`ruyimg.smart-tomcat-pro`) |
| --- | --- | --- |
| **Native Run/Debug Config Form** | Run/Debug Configurations dialog (`Servers -> SmartTomcat Pro`) | Full-layout custom Run Configuration form (`[[contributes.runConfigTypes]]` + `openidea.runConfig`) with real-time `setErrors` gating, `prepareCommand`, and `DirectStop` |
| **Multi-Deployment** | Unlimited deployments per run config | Unlimited active/disabled deployments with context conflict validation |
| **Deployment Sources** | Directory, Exploded, WAR, IntelliJ Artifact | Directory (Zero-WAR `StandardRoot`/`VirtualWebappLoader`), Exploded, `.war`, `.idea/artifacts/*.xml` |
| **Tomcat Server Manager** | Multiple Tomcat instances (`General` + `Tomcat Users`) | Master-detail Server Manager (`General` + `Tomcat Users` tabs) |
| **Download Tomcat** | Download & manage Apache Tomcat from IDE | In-IDE Apache Tomcat 7–11 release browser, SHA-512 verification, Zip Slip-guarded install |
| **Managed Tomcat Users** | Import from `CATALINA_HOME` + Managed users merged at runtime | Read-only `Imported` users + editable `Managed` users merged into `CATALINA_BASE/conf/tomcat-users.xml` |
| **Trusted Localhost HTTPS** | Guided localhost HTTPS setup | Guided wizard supporting `mkcert`, Local Dev Root CA + SAN (`keytool`), or custom `.p12`/`.jks` |
| **JDK Selection** | Per-config JDK selector | Auto-detects local JDKs + custom browse + Tomcat/JDK version compatibility warning |
| **Advanced Settings** | HTTP, HTTPS, AJP, Admin port (`0` disables), VM options, Env vars, Catalina base | Full parity including `Deploy applications configured in Tomcat instance` and `Preserve sessions across restarts and redeploys` |
| **Multiple Instances** | `Allow multiple instances` | Tracks concurrent running/debug sessions per configuration |
| **Before Launch & Logs** | Ordered Before launch tasks + embedded `Logs` tab | Ordered `Auto Build` / `Maven Goal` / `Gradle Task` / `Clean work/` + live filtered `Logs` tab |
| **IDEA Import & IDE UI** | Reads `smartTomcatPro.xml`, `smartTomcat.xml`, `appServers.xml` | Imports SmartTomcat & SmartTomcat Pro IDEA configs, Services tree, Status Bar menu, Gutter actions, EN/zh-CN UI |

## Capabilities & Security Model

- **`process:java` (required)**: Runs the pure-Java 8 launcher (`launcher-src/src/io/openidea/smarttomcatpro/`) to probe Tomcat/TomEE homes, detect local JDKs, generate isolated `CATALINA_BASE` configs, run before-launch Maven/Gradle goals, optionally download official Apache Tomcat ZIPs with SHA-512 verification and Zip Slip-guarded extraction, generate localhost dev keystores via `keytool`/`mkcert`, boot `org.apache.catalina.startup.Bootstrap`, send loopback `SHUTDOWN`, read logs, and clean `work/`/`temp/`/`logs/`.
- **`project.read` (required)**: Scans `pom.xml`, `build.gradle*`, `WEB-INF/web.xml`, `.idea/artifacts/*.xml`, and `.idea/runConfigurations/*.xml`/`.run/*.run.xml` to auto-detect webapps, WARs, artifacts, and existing IDEA configurations.
- **`storage` (required)**: Persists configured Tomcat servers (including managed users), run configurations, and UI preferences (`consoleHighlightOverride`, `configureTipDismissed`).
- **`events` (required)**: Subscribes to `run-exited`, `settings-changed`, and `files-changed` to keep running sessions, console highlight rules, and Services UI synchronized.
- **`build.read` (optional)**: Reads OpenIDEA's resolved Maven/Gradle dependency coordinates for zero-WAR virtual classpath mounting.
- **`editor.read` (optional)**: Resolves active editor context for gutter and context-menu quick-run actions.
- **`clipboard` (optional)**: Copies generated XML, logs, or OS CA trust commands to the clipboard on user action.
- **`net:127.0.0.1` & `net:localhost` (optional)**: Loopback TCP readiness checks before opening the application URL in the browser.

### Isolation & Integrity Guarantees
- **`CATALINA_HOME` Write Protection**: Both `prepareDocuments`, `materializeCatalinaBase`, `cleanCatalinaBaseDirs`, and `beforeLaunchTasks` resolve canonical/real paths (`Path.toRealPath()`) and refuse any `CATALINA_BASE` that equals `CATALINA_HOME`, resides inside `CATALINA_HOME`, is a symlink alias to `CATALINA_HOME`, or contains `bin/bootstrap.jar`. `FileUtil.copyFile` and `FileUtil.copyDirectory` also reject self/alias/subdirectory copies so source files are never truncated.
- **Download Integrity**: Apache Tomcat downloads verify official `.sha512` checksums when available and extract entries using strict canonical path prefix validation to prevent Zip Slip.

## Reproducible Build, Test & Package

### 1. Build & Self-Test the Pure-Java 8 Launcher
```bash
bash launcher-src/build.sh
```

### 2. Test & Build the WebView UI
```bash
cd web-src
pnpm install --frozen-lockfile
pnpm test
pnpm build
```

### 3. Run Rust Unit & `MockHost` Integration Tests
```bash
cargo test
```

### 4. Compile `wasm32-wasip2` Release Component
```bash
cargo build --release --target wasm32-wasip2
mkdir -p dist
cp target/wasm32-wasip2/release/openidea_smart_tomcat_pro.wasm dist/plugin.wasm
```

### 5. Validate & Package (and Sign) `.oiplugin`
```bash
openidea-plugin check .
openidea-plugin pack . --key /path/to/publisher.key --publisher ruyimg
```

## License

Apache License 2.0 — see [LICENSE](LICENSE).

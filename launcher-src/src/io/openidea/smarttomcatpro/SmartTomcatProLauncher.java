package io.openidea.smarttomcatpro;

import java.io.BufferedReader;
import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.lang.reflect.Method;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Pure-Java 8 launcher and tooling CLI for OpenIDEA SmartTomcat Pro.
 * Supports: probe, detect, detect-jdks, read-tomcat-users, list-tomcat-versions, download-tomcat,
 * https-status, https-setup, list-files, resolve-classpath, preview, materialize, build, boot, stop, clean, read-logs.
 */
public final class SmartTomcatProLauncher {

    private SmartTomcatProLauncher() {}

    public static void main(String[] args) {
        try {
            Map<String, String> flags = parseArgs(args);
            String action = flags.get("action");
            if (action == null || action.trim().isEmpty()) {
                fail("Missing required --action flag");
                return;
            }
            switch (action) {
                case "probe":
                    handleProbe(flags);
                    break;
                case "detect":
                    handleDetect(flags);
                    break;
                case "detect-jdks":
                    handleDetectJdks();
                    break;
                case "read-tomcat-users":
                    handleReadTomcatUsers(flags);
                    break;
                case "list-tomcat-versions":
                    handleListTomcatVersions(flags);
                    break;
                case "download-tomcat":
                    handleDownloadTomcat(flags);
                    break;
                case "https-status":
                    handleHttpsStatus(flags);
                    break;
                case "https-setup":
                    handleHttpsSetup(flags);
                    break;
                case "list-files":
                    handleListFiles(flags);
                    break;
                case "resolve-classpath":
                    handleResolveClasspath(flags);
                    break;
                case "preview":
                    handlePreview(flags);
                    break;
                case "materialize":
                    handleMaterialize(flags);
                    break;
                case "build":
                    handleBuild(flags);
                    break;
                case "boot":
                    handleBoot(flags);
                    break;
                case "stop":
                    handleStop(flags);
                    break;
                case "clean":
                    handleClean(flags);
                    break;
                case "read-logs":
                    handleReadLogs(flags);
                    break;
                default:
                    fail("Unknown action: " + action);
            }
        } catch (Exception e) {
            fail(e.getMessage() != null ? e.getMessage() : e.toString());
        }
    }

    private static void handleProbe(Map<String, String> flags) throws Exception {
        String home = requireFlag(flags, "tomcat-home");
        Map<String, Object> info = ServerDetector.probe(new File(home));
        System.out.println(JsonUtil.stringify(info));
    }

    private static void handleDetect(Map<String, String> flags) {
        String managedRaw = flags.get("managed-dir");
        File managedDir = (managedRaw != null && !managedRaw.trim().isEmpty()) ? new File(managedRaw.trim()) : null;
        List<Map<String, Object>> servers = ServerDetector.detectAll(managedDir);
        System.out.println(JsonUtil.stringify(servers));
    }

    private static void handleDetectJdks() {
        List<Map<String, Object>> jdks = ServerDetector.detectJdks();
        System.out.println(JsonUtil.stringify(jdks));
    }

    private static void handleReadTomcatUsers(Map<String, String> flags) throws Exception {
        String home = requireFlag(flags, "tomcat-home");
        List<Map<String, Object>> users = ServerDetector.readTomcatUsers(new File(home));
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("users", users);
        System.out.println(JsonUtil.stringify(out));
    }

    private static void handleListTomcatVersions(Map<String, String> flags) {
        String installDir = flags.get("install-dir");
        File root = (installDir != null && !installDir.trim().isEmpty()) ? new File(installDir.trim()) : null;
        List<Map<String, Object>> list = TomcatDownloader.listAvailableVersions(root);
        System.out.println(JsonUtil.stringify(list));
    }

    private static void handleDownloadTomcat(Map<String, String> flags) throws Exception {
        String version = requireFlag(flags, "version");
        String installDir = requireFlag(flags, "install-dir");
        Map<String, Object> result = TomcatDownloader.downloadAndInstall(version, new File(installDir));
        System.out.println(JsonUtil.stringify(result));
    }

    private static void handleHttpsStatus(Map<String, String> flags) throws Exception {
        String caDir = requireFlag(flags, "ca-dir");
        String keystore = flags.get("keystore");
        Map<String, Object> status = HttpsHelper.inspectStatus(keystore, new File(caDir));
        System.out.println(JsonUtil.stringify(status));
    }

    private static void handleHttpsSetup(Map<String, String> flags) throws Exception {
        String mode = flags.containsKey("mode") ? flags.get("mode") : "local-ca";
        String caDir = requireFlag(flags, "ca-dir");
        String keystore = requireFlag(flags, "keystore");
        String password = flags.containsKey("password") ? flags.get("password") : "changeit";
        Map<String, Object> result = HttpsHelper.setupTrustedLocalhost(mode, new File(caDir), new File(keystore), password);
        System.out.println(JsonUtil.stringify(result));
    }

    private static void handleListFiles(Map<String, String> flags) throws Exception {
        File dir = new File(requireFlag(flags, "dir"));
        if (!dir.isDirectory()) {
            throw new IllegalArgumentException("Directory does not exist: " + dir);
        }
        String extRaw = flags.get("ext");
        List<String> exts = new ArrayList<String>();
        if (extRaw != null && !extRaw.trim().isEmpty()) {
            for (String p : extRaw.split(",")) {
                String e = p.trim().toLowerCase(Locale.ROOT);
                if (!e.isEmpty()) {
                    exts.add(e);
                }
            }
        }
        List<Map<String, Object>> entries = new ArrayList<Map<String, Object>>();
        File[] children = dir.listFiles();
        if (children != null) {
            Arrays.sort(children, new Comparator<File>() {
                @Override
                public int compare(File a, File b) {
                    if (a.isDirectory() != b.isDirectory()) {
                        return a.isDirectory() ? -1 : 1;
                    }
                    return a.getName().compareToIgnoreCase(b.getName());
                }
            });
            for (File f : children) {
                if (f.isHidden()) continue;
                if (f.isFile() && !exts.isEmpty()) {
                    String lower = f.getName().toLowerCase(Locale.ROOT);
                    boolean match = false;
                    for (String ext : exts) {
                        if (lower.endsWith(ext)) {
                            match = true;
                            break;
                        }
                    }
                    if (!match) continue;
                }
                Map<String, Object> item = new LinkedHashMap<String, Object>();
                item.put("name", f.getName());
                item.put("path", f.getAbsolutePath());
                item.put("isDir", Boolean.valueOf(f.isDirectory()));
                item.put("size", Long.valueOf(f.isFile() ? f.length() : 0L));
                entries.add(item);
            }
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("dir", dir.getCanonicalPath());
        out.put("entries", entries);
        System.out.println(JsonUtil.stringify(out));
    }

    private static void handleResolveClasspath(Map<String, String> flags) throws Exception {
        Map<String, Object> spec = readSpec(requireFlag(flags, "spec"));
        List<Map<String, Object>> deps = activeDeployments(spec);
        Map<String, Object> target = deps.isEmpty() ? new LinkedHashMap<String, Object>() : deps.get(0);
        ClasspathResolver.Result resolved = ClasspathResolver.resolveForDeployment(spec, target);
        System.out.println(JsonUtil.stringify(resolved.toMap()));
    }

    private static void handlePreview(Map<String, String> flags) throws Exception {
        Map<String, Object> spec = readSpec(requireFlag(flags, "spec"));
        PreparedConfig prep = prepareDocuments(spec, false, false);
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("serverXml", prep.serverXml);
        out.put("tomcatUsersXml", prep.tomcatUsersXml);
        out.put("catalinaBase", prep.catalinaBase.getAbsolutePath());

        List<Map<String, Object>> depPreviews = new ArrayList<Map<String, Object>>();
        Set<String> allClasses = new LinkedHashSet<String>();
        Set<String> allJars = new LinkedHashSet<String>();
        Set<String> allMissing = new LinkedHashSet<String>();
        for (PreparedDeployment d : prep.deployments) {
            Map<String, Object> dp = new LinkedHashMap<String, Object>();
            dp.put("id", d.id);
            dp.put("name", d.name);
            dp.put("kind", d.kind);
            dp.put("contextPath", d.contextPath);
            dp.put("contextFileName", d.contextFileName);
            dp.put("docBase", d.docBase);
            dp.put("contextXml", d.contextXml);
            dp.put("classesDirs", d.classpath.classesDirs);
            dp.put("jarFiles", d.classpath.jarFiles);
            dp.put("missingArtifacts", d.classpath.missingArtifacts);
            depPreviews.add(dp);
            allClasses.addAll(d.classpath.classesDirs);
            allJars.addAll(d.classpath.jarFiles);
            allMissing.addAll(d.classpath.missingArtifacts);
        }
        out.put("deployments", depPreviews);
        out.put("contextXml", prep.deployments.isEmpty() ? "" : prep.deployments.get(0).contextXml);
        out.put("contextFileName", prep.deployments.isEmpty() ? "ROOT.xml" : prep.deployments.get(0).contextFileName);
        out.put("classesDirs", new ArrayList<String>(allClasses));
        out.put("jarFiles", new ArrayList<String>(allJars));
        out.put("missingArtifacts", new ArrayList<String>(allMissing));
        System.out.println(JsonUtil.stringify(out));
    }

    private static void handleMaterialize(Map<String, String> flags) throws Exception {
        Map<String, Object> spec = readSpec(requireFlag(flags, "spec"));
        PreparedConfig prep = prepareDocuments(spec, true, false);
        materializeCatalinaBase(spec, prep);
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("catalinaBase", prep.catalinaBase.getAbsolutePath());
        out.put("serverXmlPath", new File(prep.catalinaBase, "conf/server.xml").getAbsolutePath());
        out.put("tomcatUsersXmlPath", new File(prep.catalinaBase, "conf/tomcat-users.xml").getAbsolutePath());
        String firstCtx = prep.deployments.isEmpty() ? "ROOT.xml" : prep.deployments.get(0).contextFileName;
        out.put("contextXmlPath", new File(prep.catalinaBase, "conf/Catalina/localhost/" + firstCtx).getAbsolutePath());
        System.out.println(JsonUtil.stringify(out));
    }

    private static void handleBuild(Map<String, String> flags) throws Exception {
        Map<String, Object> spec = readSpec(requireFlag(flags, "spec"));
        StringBuilder outputBuf = new StringBuilder();
        List<String> executed = runBeforeLaunchTasks(spec, outputBuf);
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("ok", Boolean.TRUE);
        out.put("command", executed.isEmpty() ? "" : joinStrings(executed, " && "));
        out.put("output", outputBuf.toString());
        System.out.println(JsonUtil.stringify(out));
    }

    private static void handleBoot(Map<String, String> flags) throws Exception {
        Map<String, Object> spec = readSpec(requireFlag(flags, "spec"));
        String configName = JsonUtil.str(spec, "configName", "SmartTomcat Pro");
        int httpPort = JsonUtil.integer(spec, "httpPort", 8080);
        int sslPort = JsonUtil.integer(spec, "sslPort", 8443);
        boolean sslEnabled = JsonUtil.bool(spec, "sslEnabled", false);
        final int adminPort = JsonUtil.integer(spec, "adminPort", 8005);

        System.out.println("[SmartTomcat Pro] Configuration: " + configName);
        System.out.println("[SmartTomcat Pro] Server Home:   " + JsonUtil.str(spec, "tomcatHome", ""));

        runBeforeLaunchTasks(spec, null);

        PreparedConfig prep = prepareDocuments(spec, true, true);
        System.out.println("[SmartTomcat Pro] CATALINA_BASE: " + prep.catalinaBase.getAbsolutePath());
        for (PreparedDeployment dep : prep.deployments) {
            String url = (sslEnabled && sslPort > 0 ? "https://localhost:" + sslPort : "http://localhost:" + httpPort)
                    + ("/".equals(dep.contextPath) ? "/" : dep.contextPath + "/");
            System.out.println("[SmartTomcat Pro] Deployment (" + dep.kind + "): " + dep.contextPath + " -> " + url
                    + " (classes=" + dep.classpath.classesDirs.size() + ", jars=" + dep.classpath.jarFiles.size() + ")");
        }
        List<Map<String, Object>> managedUsers = JsonUtil.objectList(spec, "managedUsers");
        if (!managedUsers.isEmpty()) {
            System.out.println("[SmartTomcat Pro] Applied " + managedUsers.size() + " managed user(s) to conf/tomcat-users.xml");
        }

        materializeCatalinaBase(spec, prep);

        boolean openBrowser = JsonUtil.bool(spec, "openBrowser", false);
        int probePort = sslEnabled && sslPort > 0 ? sslPort : httpPort;
        String appUrl = JsonUtil.str(spec, "appUrl", "").trim();
        if (appUrl.isEmpty() && !prep.deployments.isEmpty()) {
            String firstCtx = prep.deployments.get(0).contextPath;
            appUrl = (sslEnabled && sslPort > 0 ? "https://localhost:" + sslPort : "http://localhost:" + httpPort)
                    + ("/".equals(firstCtx) ? "/" : firstCtx + "/");
        }
        if (openBrowser && probePort > 0 && !appUrl.isEmpty()) {
            startBrowserOpenerWhenReady(probePort, appUrl);
        }

        String jreHome = JsonUtil.str(spec, "jreHome", "").trim();
        Map<String, String> envVars = JsonUtil.stringMap(spec, "envVars");
        Map<String, String> childEnvOverrides = JsonUtil.stringMap(spec, "childEnvOverrides");
        boolean passParentEnvs = JsonUtil.bool(spec, "passParentEnvs", true);
        boolean applyEnvInChild = JsonUtil.bool(spec, "applyEnvInChild", false);

        String currentJavaHome = canonicalOrRaw(System.getProperty("java.home", ""));
        boolean customJre = !jreHome.isEmpty() && !canonicalOrRaw(jreHome).equals(currentJavaHome);
        boolean jdwpActive = isJdwpActive();
        boolean debugChild = JsonUtil.bool(spec, "debugChild", false);

        boolean needsChildProcess = customJre
                || debugChild
                || (!jdwpActive && (!passParentEnvs || !childEnvOverrides.isEmpty()
                        || (applyEnvInChild && !envVars.isEmpty())));

        if (needsChildProcess) {
            runTomcatInChildProcess(spec, prep, jreHome, passParentEnvs, envVars, childEnvOverrides);
            return;
        }

        for (Map.Entry<String, String> e : envVars.entrySet()) {
            if (System.getenv(e.getKey()) == null && System.getProperty(e.getKey()) == null) {
                System.setProperty(e.getKey(), e.getValue());
            }
        }
        System.setProperty("catalina.home", prep.tomcatHome.getAbsolutePath());
        System.setProperty("catalina.base", prep.catalinaBase.getAbsolutePath());
        System.setProperty("java.io.tmpdir", new File(prep.catalinaBase, "temp").getAbsolutePath());
        File loggingProps = new File(prep.catalinaBase, "conf/logging.properties");
        if (loggingProps.isFile()) {
            System.setProperty("java.util.logging.config.file", loggingProps.getAbsolutePath());
            System.setProperty("java.util.logging.manager", "org.apache.juli.ClassLoaderLogManager");
        }

        if (adminPort > 0) {
            Runtime.getRuntime().addShutdownHook(new Thread("smart-tomcat-pro-shutdown") {
                @Override
                public void run() {
                    sendShutdownQuietly("127.0.0.1", adminPort, "SHUTDOWN");
                }
            });
        }

        Class<?> bootstrapClass = Class.forName("org.apache.catalina.startup.Bootstrap");
        Method mainMethod = bootstrapClass.getMethod("main", String[].class);
        mainMethod.invoke(null, (Object) new String[]{"start"});
    }

    private static boolean isJdwpActive() {
        String toolOpts = System.getenv("JAVA_TOOL_OPTIONS");
        if (toolOpts != null && toolOpts.toLowerCase(Locale.ROOT).contains("jdwp")) {
            return true;
        }
        try {
            for (String arg : java.lang.management.ManagementFactory.getRuntimeMXBean().getInputArguments()) {
                if (arg.toLowerCase(Locale.ROOT).contains("jdwp")) {
                    return true;
                }
            }
        } catch (Throwable ignored) {
        }
        return false;
    }

    private static void startBrowserOpenerWhenReady(final int port, final String url) {
        Thread opener = new Thread("smart-tomcat-pro-browser-opener") {
            @Override
            public void run() {
                long deadline = System.currentTimeMillis() + 60000L;
                while (System.currentTimeMillis() < deadline) {
                    if (isTcpListening("127.0.0.1", port, 300)) {
                        try {
                            Thread.sleep(350L);
                        } catch (InterruptedException ignored) {
                            return;
                        }
                        openSystemBrowser(url);
                        return;
                    }
                    try {
                        Thread.sleep(400L);
                    } catch (InterruptedException ignored) {
                        return;
                    }
                }
            }
        };
        opener.setDaemon(true);
        opener.start();
    }

    private static void openSystemBrowser(String url) {
        try {
            String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
            if (os.contains("mac")) {
                new ProcessBuilder("open", url).start();
            } else if (os.contains("win")) {
                new ProcessBuilder("cmd", "/c", "start", "", url).start();
            } else {
                new ProcessBuilder("xdg-open", url).start();
            }
        } catch (Exception e) {
            System.err.println("[SmartTomcat Pro] Failed to open browser: " + e.getMessage());
        }
    }

    static List<String> buildChildTomcatCommand(
            Map<String, Object> spec,
            PreparedConfig prep,
            String jreHome) {
        String javaBin = findJavaBinary(jreHome);
        boolean childIsJava9Plus = isJava9OrNewer(javaBin);
        List<String> cmd = new ArrayList<String>();
        cmd.add(javaBin);
        cmd.add("-XX:+IgnoreUnrecognizedVMOptions");
        if (JsonUtil.bool(spec, "debugChild", false)) {
            cmd.add(childIsJava9Plus
                    ? "-agentlib:jdwp=transport=dt_socket,server=y,suspend=y,address=127.0.0.1:0"
                    : "-agentlib:jdwp=transport=dt_socket,server=y,suspend=y,address=0");
        }
        if (childIsJava9Plus) {
            cmd.add("--add-opens=java.base/java.lang=ALL-UNNAMED");
            cmd.add("--add-opens=java.base/java.io=ALL-UNNAMED");
            cmd.add("--add-opens=java.base/java.util=ALL-UNNAMED");
            cmd.add("--add-opens=java.base/java.util.concurrent=ALL-UNNAMED");
            cmd.add("--add-opens=java.rmi/sun.rmi.transport=ALL-UNNAMED");
        }
        for (String opt : JsonUtil.stringList(spec, "vmOptionsList")) {
            if (!opt.trim().isEmpty()) {
                cmd.add(opt.trim());
            }
        }
        cmd.add("-Dcatalina.home=" + prep.tomcatHome.getAbsolutePath());
        cmd.add("-Dcatalina.base=" + prep.catalinaBase.getAbsolutePath());
        cmd.add("-Djava.io.tmpdir=" + new File(prep.catalinaBase, "temp").getAbsolutePath());
        File loggingProps = new File(prep.catalinaBase, "conf/logging.properties");
        if (loggingProps.isFile()) {
            cmd.add("-Djava.util.logging.config.file=" + loggingProps.getAbsolutePath());
            cmd.add("-Djava.util.logging.manager=org.apache.juli.ClassLoaderLogManager");
        }
        String cp = new File(prep.tomcatHome, "bin/bootstrap.jar").getAbsolutePath()
                + File.pathSeparator
                + new File(prep.tomcatHome, "bin/tomcat-juli.jar").getAbsolutePath();
        cmd.add("-cp");
        cmd.add(cp);
        cmd.add("org.apache.catalina.startup.Bootstrap");
        cmd.add("start");
        return cmd;
    }

    private static void runTomcatInChildProcess(
            Map<String, Object> spec,
            PreparedConfig prep,
            String jreHome,
            boolean passParentEnvs,
            Map<String, String> envVars,
            Map<String, String> envOverrides) throws Exception {
        List<String> cmd = buildChildTomcatCommand(spec, prep, jreHome);

        ProcessBuilder pb = new ProcessBuilder(cmd);
        pb.directory(prep.catalinaBase);
        pb.redirectErrorStream(true);
        if (!passParentEnvs) {
            String path = pb.environment().get("PATH");
            String sysRoot = pb.environment().get("SystemRoot");
            pb.environment().clear();
            if (path != null) {
                pb.environment().put("PATH", path);
            }
            if (sysRoot != null) {
                pb.environment().put("SystemRoot", sysRoot);
            }
        }
        if (!envVars.isEmpty()) {
            pb.environment().putAll(envVars);
        }
        if (!envOverrides.isEmpty()) {
            pb.environment().putAll(envOverrides);
        }
        final Process proc = pb.start();
        final int adminPort = JsonUtil.integer(spec, "adminPort", 8005);
        Thread hook = new Thread("smart-tomcat-pro-child-shutdown") {
            @Override
            public void run() {
                if (adminPort > 0) {
                    sendShutdownQuietly("127.0.0.1", adminPort, "SHUTDOWN");
                }
                proc.destroy();
            }
        };
        Runtime.getRuntime().addShutdownHook(hook);

        try (BufferedReader reader = new BufferedReader(new InputStreamReader(proc.getInputStream(), StandardCharsets.UTF_8))) {
            String line;
            while ((line = reader.readLine()) != null) {
                System.out.println(line);
            }
        }
        int code = proc.waitFor();
        try {
            Runtime.getRuntime().removeShutdownHook(hook);
        } catch (IllegalStateException ignored) {
        }
        if (code != 0) {
            System.exit(code);
        }
    }

    private static void handleStop(Map<String, String> flags) throws Exception {
        int port = Integer.parseInt(requireFlag(flags, "admin-port"));
        String cmd = flags.containsKey("shutdown-cmd") ? flags.get("shutdown-cmd") : "SHUTDOWN";
        int waitPort = flags.containsKey("wait-port") ? Integer.parseInt(flags.get("wait-port")) : 0;
        long timeoutMs = flags.containsKey("timeout-ms") ? Long.parseLong(flags.get("timeout-ms")) : 20000L;

        if (port > 0) {
            sendShutdownWithRetry("127.0.0.1", port, cmd, 2500L);
        }
        boolean released = true;
        if (waitPort > 0) {
            released = waitForPortRelease("127.0.0.1", waitPort, timeoutMs);
        }
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("stopped", Boolean.TRUE);
        out.put("adminPort", Integer.valueOf(port));
        out.put("portReleased", Boolean.valueOf(released));
        System.out.println(JsonUtil.stringify(out));
    }

    static boolean waitForPortRelease(String host, int port, long timeoutMs) {
        long deadline = System.currentTimeMillis() + Math.max(500L, timeoutMs);
        while (System.currentTimeMillis() < deadline) {
            if (!isTcpListening(host, port, 250)) {
                return true;
            }
            try {
                Thread.sleep(200L);
            } catch (InterruptedException ignored) {
                return false;
            }
        }
        return !isTcpListening(host, port, 200);
    }

    static boolean isTcpListening(String host, int port, int timeoutMs) {
        try (Socket socket = new Socket()) {
            socket.connect(new InetSocketAddress(host, port), timeoutMs);
            return true;
        } catch (IOException ignored) {
            return false;
        }
    }

    private static void handleClean(Map<String, String> flags) throws Exception {
        File base = new File(requireFlag(flags, "catalina-base"));
        cleanCatalinaBaseDirs(base);
        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("cleaned", Boolean.TRUE);
        out.put("catalinaBase", base.getAbsolutePath());
        System.out.println(JsonUtil.stringify(out));
    }

    static void validateSafeCatalinaBase(File tomcatHome, File catalinaBase) throws IOException {
        if (catalinaBase == null) {
            throw new IllegalArgumentException("Missing catalina-base directory");
        }
        Path baseReal = FileUtil.resolveRealPath(catalinaBase);
        if (new File(catalinaBase, "bin/bootstrap.jar").exists()
                || new File(baseReal.toFile(), "bin/bootstrap.jar").exists()) {
            throw new IllegalArgumentException(
                    "Refusing to use CATALINA_HOME directory containing bin/bootstrap.jar as CATALINA_BASE: "
                            + catalinaBase);
        }
        if (tomcatHome != null) {
            Path homeReal = FileUtil.resolveRealPath(tomcatHome);
            if (baseReal.equals(homeReal) || baseReal.startsWith(homeReal)) {
                throw new IllegalArgumentException(
                        "CATALINA_BASE cannot be identical to or inside CATALINA_HOME (" + tomcatHome + "): "
                                + catalinaBase);
            }
        }
    }

    static void cleanCatalinaBaseDirs(File base) throws IOException {
        validateSafeCatalinaBase(null, base);
        for (String sub : Arrays.asList("work", "temp", "logs")) {
            File dir = new File(base, sub);
            if (dir.isDirectory()) {
                FileUtil.deleteContents(dir);
            }
        }
    }

    private static void handleReadLogs(Map<String, String> flags) throws Exception {
        File base = new File(requireFlag(flags, "catalina-base"));
        File logsDir = new File(base, "logs");
        boolean clear = "true".equalsIgnoreCase(flags.get("clear"));
        String requestedFile = flags.get("file");
        int tail = flags.containsKey("tail") ? Math.max(1, Integer.parseInt(flags.get("tail"))) : 300;

        if (clear) {
            if (logsDir.isDirectory()) {
                FileUtil.deleteContents(logsDir);
            }
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("files", Collections.emptyList());
            out.put("selectedFile", "");
            out.put("selectedFilePath", "");
            out.put("content", "");
            System.out.println(JsonUtil.stringify(out));
            return;
        }

        List<String> files = listLogFiles(logsDir);
        String selected = (requestedFile != null && files.contains(requestedFile))
                ? requestedFile
                : (files.isEmpty() ? "" : files.get(0));
        String content = "";
        String selectedPath = "";
        if (!selected.isEmpty()) {
            File target = new File(logsDir, selected);
            if (target.isFile()) {
                selectedPath = target.getAbsolutePath();
                content = readTailLines(target, tail);
            }
        }

        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("files", files);
        out.put("selectedFile", selected);
        out.put("selectedFilePath", selectedPath);
        out.put("content", content);
        System.out.println(JsonUtil.stringify(out));
    }

    static List<String> listLogFiles(File logsDir) {
        if (!logsDir.isDirectory()) {
            return Collections.emptyList();
        }
        File[] children = logsDir.listFiles();
        if (children == null) {
            return Collections.emptyList();
        }
        List<File> files = new ArrayList<File>();
        for (File f : children) {
            if (f.isFile()) {
                files.add(f);
            }
        }
        Collections.sort(files, new Comparator<File>() {
            @Override
            public int compare(File a, File b) {
                int cmp = Long.compare(b.lastModified(), a.lastModified());
                return cmp != 0 ? cmp : a.getName().compareTo(b.getName());
            }
        });
        List<String> names = new ArrayList<String>(files.size());
        for (File f : files) {
            names.add(f.getName());
        }
        return names;
    }

    static String readTailLines(File file, int maxLines) throws IOException {
        String text = FileUtil.readText(file);
        String[] lines = text.split("\r?\n", -1);
        int start = Math.max(0, lines.length - maxLines);
        StringBuilder sb = new StringBuilder();
        for (int i = start; i < lines.length; i++) {
            if (i > start) {
                sb.append('\n');
            }
            sb.append(lines[i]);
        }
        return sb.toString();
    }

    private static List<Map<String, Object>> activeDeployments(Map<String, Object> spec) {
        List<Map<String, Object>> all = JsonUtil.objectList(spec, "deployments");
        List<Map<String, Object>> active = new ArrayList<Map<String, Object>>();
        for (Map<String, Object> d : all) {
            if (JsonUtil.bool(d, "active", true)) {
                active.add(d);
            }
        }
        if (active.isEmpty() && !JsonUtil.str(spec, "deploymentDir", "").isEmpty()) {
            Map<String, Object> legacy = new LinkedHashMap<String, Object>();
            legacy.put("id", "dep-default");
            legacy.put("active", Boolean.TRUE);
            legacy.put("kind", "directory");
            legacy.put("name", JsonUtil.str(spec, "configName", "Webapp"));
            legacy.put("sourcePath", JsonUtil.str(spec, "deploymentDir", ""));
            legacy.put("contextPath", JsonUtil.str(spec, "contextPath", "/"));
            legacy.put("modulePath", JsonUtil.str(spec, "modulePath", "."));
            legacy.put("contextXmlPath", JsonUtil.str(spec, "contextXmlPath", ""));
            active.add(legacy);
        }
        return active;
    }

    static PreparedConfig prepareDocuments(
            Map<String, Object> spec,
            boolean materializeCert,
            boolean validateDocBaseExists) throws Exception {
        File tomcatHome = new File(requireStr(spec, "tomcatHome"));
        if (!new File(tomcatHome, "bin/bootstrap.jar").isFile()) {
            throw new IllegalArgumentException("Invalid Tomcat Home (missing bin/bootstrap.jar): " + tomcatHome);
        }

        String rawCatalinaBase = JsonUtil.str(spec, "catalinaBase", "").trim();
        if (rawCatalinaBase.isEmpty()) {
            throw new IllegalArgumentException("Missing catalinaBase in SmartTomcat Pro launch spec");
        }
        File catalinaBase = new File(rawCatalinaBase);
        validateSafeCatalinaBase(tomcatHome, catalinaBase);

        String projectRoot = JsonUtil.str(spec, "projectRoot", "");
        File rootDir = projectRoot.isEmpty() ? null : new File(projectRoot);

        int majorVersion = JsonUtil.integer(spec, "majorVersion", 0);
        if (majorVersion <= 0) {
            try {
                Map<String, Object> probed = ServerDetector.probe(tomcatHome);
                majorVersion = JsonUtil.integer(probed, "majorVersion", 9);
            } catch (Exception ignored) {
                majorVersion = 9;
            }
        }

        int httpPort = JsonUtil.integer(spec, "httpPort", 8080);
        int adminPort = JsonUtil.integer(spec, "adminPort", 8005);
        boolean ajpEnabled = JsonUtil.bool(spec, "ajpEnabled", false);
        int ajpPort = JsonUtil.integer(spec, "ajpPort", 8009);
        boolean sslEnabled = JsonUtil.bool(spec, "sslEnabled", false);
        int sslPort = JsonUtil.integer(spec, "sslPort", 8443);
        String sslKeystorePath = JsonUtil.str(spec, "sslKeystorePath", "").trim();
        String sslKeystorePass = JsonUtil.str(spec, "sslKeystorePass", "");
        String sslKeystoreAlias = JsonUtil.str(spec, "sslKeystoreAlias", "").trim();
        String sslKeystoreType = "PKCS12";

        if (sslEnabled) {
            if (!sslKeystorePath.isEmpty()) {
                File ksFile = new File(sslKeystorePath);
                if (!ksFile.isAbsolute() && !projectRoot.isEmpty()) {
                    ksFile = new File(projectRoot, sslKeystorePath);
                }
                sslKeystorePath = ksFile.getAbsolutePath();
                if (sslKeystorePath.toLowerCase(Locale.ROOT).endsWith(".jks")) {
                    sslKeystoreType = "JKS";
                }
                if (sslKeystorePass.isEmpty()) {
                    sslKeystorePass = "changeit";
                }
            } else {
                File devKeystore = new File(catalinaBase, "conf/smarttomcat-pro-dev.p12");
                sslKeystorePath = devKeystore.getAbsolutePath();
                if (sslKeystorePass.isEmpty()) {
                    sslKeystorePass = "changeit";
                }
                if (materializeCert && !devKeystore.isFile()) {
                    generateDevKeystore(devKeystore, sslKeystorePass);
                }
            }
        }

        String uriEncoding = JsonUtil.str(spec, "uriEncoding", "UTF-8");
        boolean reloadable = JsonUtil.bool(spec, "reloadable", true);
        boolean allowLinking = JsonUtil.bool(spec, "allowLinking", false);
        boolean cachingAllowed = JsonUtil.bool(spec, "cachingAllowed", true);
        int cacheMaxSize = JsonUtil.integer(spec, "cacheMaxSize", 102400);
        boolean preserveSessions = JsonUtil.bool(spec, "preserveSessions", false);

        File sourceServerXml = new File(catalinaBase, "conf/server.xml");
        boolean preserveCustomConf = JsonUtil.bool(spec, "preserveCustomConf", false);
        if (!preserveCustomConf || !sourceServerXml.isFile()) {
            sourceServerXml = new File(tomcatHome, "conf/server.xml");
        }
        if (!sourceServerXml.isFile()) {
            throw new IllegalArgumentException("Missing conf/server.xml in " + tomcatHome);
        }
        String patchedServerXml = TomcatXmlUtil.patchServerXml(
                FileUtil.readText(sourceServerXml),
                httpPort,
                adminPort,
                ajpEnabled,
                ajpPort,
                sslEnabled,
                sslPort,
                sslKeystorePath,
                sslKeystorePass,
                sslKeystoreType,
                sslKeystoreAlias,
                majorVersion,
                uriEncoding,
                !preserveCustomConf
        );

        File sourceUsersXml = new File(catalinaBase, "conf/tomcat-users.xml");
        if (!preserveCustomConf || !sourceUsersXml.isFile()) {
            sourceUsersXml = new File(tomcatHome, "conf/tomcat-users.xml");
        }
        String rawUsersXml = sourceUsersXml.isFile() ? FileUtil.readText(sourceUsersXml) : "";
        List<Map<String, Object>> managedUsers = JsonUtil.objectList(spec, "managedUsers");
        String patchedUsersXml = managedUsers.isEmpty()
                ? rawUsersXml
                : TomcatXmlUtil.patchTomcatUsersXml(rawUsersXml, managedUsers);

        List<Map<String, Object>> deployments = activeDeployments(spec);
        boolean deployTomcatApps = JsonUtil.bool(spec, "deployTomcatApps", false);
        if (deployments.isEmpty() && !deployTomcatApps && validateDocBaseExists) {
            throw new IllegalArgumentException("No active deployments configured (and 'Deploy applications configured in Tomcat instance' is off).");
        }

        Set<String> seenContexts = new LinkedHashSet<String>();
        List<PreparedDeployment> preparedDeployments = new ArrayList<PreparedDeployment>();

        for (Map<String, Object> dep : deployments) {
            String depId = JsonUtil.str(dep, "id", "dep");
            String depName = JsonUtil.str(dep, "name", "Webapp");
            String kind = JsonUtil.str(dep, "kind", "directory").trim().toLowerCase(Locale.ROOT);
            String contextPath = TomcatXmlUtil.normalizeContextPath(JsonUtil.str(dep, "contextPath", "/"));
            if (!seenContexts.add(contextPath)) {
                throw new IllegalArgumentException("Duplicate active context path: " + contextPath);
            }
            String contextBaseName = TomcatXmlUtil.contextXmlBaseName(contextPath);
            String contextFileName = contextBaseName + ".xml";

            File resolvedSource = ClasspathResolver.resolveArtifactSource(rootDir, dep);
            if (resolvedSource == null) {
                throw new IllegalArgumentException("Deployment source path is empty for " + depName);
            }
            if (validateDocBaseExists) {
                if ("war".equals(kind)) {
                    if (!resolvedSource.isFile()) {
                        throw new IllegalArgumentException("WAR file does not exist: " + resolvedSource);
                    }
                } else if ("artifact".equals(kind)) {
                    if (!resolvedSource.exists()) {
                        throw new IllegalArgumentException("Artifact output does not exist (run build first): " + resolvedSource);
                    }
                } else {
                    if (!resolvedSource.isDirectory()) {
                        throw new IllegalArgumentException("Deployment directory does not exist: " + resolvedSource);
                    }
                }
            }
            String docBase = canonicalOrRaw(resolvedSource.getAbsolutePath());
            String effectiveKind = kind;
            if ("artifact".equals(kind)) {
                effectiveKind = (resolvedSource.isFile() || docBase.toLowerCase(Locale.ROOT).endsWith(".war"))
                        ? "war"
                        : "exploded";
            }

            File customContextXml = null;
            String customCtxPath = JsonUtil.str(dep, "contextXmlPath", "").trim();
            if (!customCtxPath.isEmpty()) {
                File f = ClasspathResolver.resolveAgainst(rootDir, customCtxPath);
                if (f != null && f.isFile()) {
                    customContextXml = f;
                }
            } else if (resolvedSource.isDirectory()) {
                File metaInfContext = new File(resolvedSource, "META-INF/context.xml");
                if (metaInfContext.isFile()) {
                    customContextXml = metaInfContext;
                }
            }

            ClasspathResolver.Result classpath = ClasspathResolver.resolveForDeployment(spec, dep);
            String contextXml = TomcatXmlUtil.buildContextXml(
                    majorVersion,
                    effectiveKind,
                    contextPath,
                    docBase,
                    reloadable,
                    allowLinking,
                    cachingAllowed,
                    cacheMaxSize,
                    preserveSessions,
                    classpath.classesDirs,
                    classpath.jarFiles,
                    customContextXml
            );

            PreparedDeployment pd = new PreparedDeployment();
            pd.id = depId;
            pd.name = depName;
            pd.kind = kind;
            pd.contextPath = contextPath;
            pd.contextBaseName = contextBaseName;
            pd.contextFileName = contextFileName;
            pd.docBase = docBase;
            pd.contextXml = contextXml;
            pd.classpath = classpath;
            preparedDeployments.add(pd);
        }

        PreparedConfig prep = new PreparedConfig();
        prep.tomcatHome = tomcatHome;
        prep.catalinaBase = catalinaBase;
        prep.serverXml = patchedServerXml;
        prep.tomcatUsersXml = patchedUsersXml;
        prep.hasManagedUsers = !managedUsers.isEmpty();
        prep.deployments = preparedDeployments;
        return prep;
    }

    private static void generateDevKeystore(File target, String password) {
        try {
            File parent = target.getParentFile();
            if (parent != null && !parent.exists()) {
                parent.mkdirs();
            }
            String bin = HttpsHelper.findKeytoolBinary();
            Process p = new ProcessBuilder(
                    bin,
                    "-genkeypair",
                    "-alias", "tomcat",
                    "-keyalg", "RSA",
                    "-keysize", "2048",
                    "-storetype", "PKCS12",
                    "-keystore", target.getAbsolutePath(),
                    "-storepass", password,
                    "-keypass", password,
                    "-ext", "SAN=dns:localhost,ip:127.0.0.1,ip:::1",
                    "-dname", "CN=localhost, OU=SmartTomcat Pro, O=OpenIDEA, L=Local, ST=Local, C=US",
                    "-validity", "3650"
            ).redirectErrorStream(true).start();
            try (BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream(), StandardCharsets.UTF_8))) {
                while (r.readLine() != null) {
                }
            }
            p.waitFor();
        } catch (Exception e) {
            System.err.println("[SmartTomcat Pro] Warning: could not auto-generate dev keystore: " + e.getMessage());
        }
    }

    static void materializeCatalinaBase(Map<String, Object> spec, PreparedConfig prep) throws IOException {
        File base = prep.catalinaBase;
        validateSafeCatalinaBase(prep.tomcatHome, base);
        boolean preserveCustomConf = JsonUtil.bool(spec, "preserveCustomConf", false);
        boolean deployTomcatApps = JsonUtil.bool(spec, "deployTomcatApps", false);
        boolean cleanWorkDir = JsonUtil.bool(spec, "cleanWorkDir", false);

        for (String sub : Arrays.asList("conf", "conf/Catalina/localhost", "logs", "temp", "work", "webapps")) {
            File d = new File(base, sub);
            if (!d.exists() && !d.mkdirs()) {
                throw new IOException("Failed to create CATALINA_BASE directory: " + d);
            }
        }

        File targetConf = new File(base, "conf");
        if (!preserveCustomConf || !new File(targetConf, "server.xml").isFile()) {
            FileUtil.copyDirectory(new File(prep.tomcatHome, "conf"), targetConf);
        }

        File localhostDir = new File(base, "conf/Catalina/localhost");
        if (!deployTomcatApps && localhostDir.isDirectory()) {
            File[] existing = localhostDir.listFiles();
            if (existing != null) {
                for (File f : existing) {
                    if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".xml")) {
                        f.delete();
                    }
                }
            }
        }

        Set<String> activeBaseNames = new LinkedHashSet<String>();
        for (PreparedDeployment dep : prep.deployments) {
            activeBaseNames.add(dep.contextBaseName);
        }

        File targetWebapps = new File(base, "webapps");
        if (deployTomcatApps) {
            File srcWebapps = new File(prep.tomcatHome, "webapps");
            if (srcWebapps.isDirectory()) {
                File[] items = srcWebapps.listFiles();
                if (items != null) {
                    for (File item : items) {
                        String appName = item.getName();
                        if (item.isFile() && appName.toLowerCase(Locale.ROOT).endsWith(".war")) {
                            appName = appName.substring(0, appName.length() - 4);
                        }
                        if (activeBaseNames.contains(appName)) {
                            continue;
                        }
                        File dst = new File(targetWebapps, item.getName());
                        if (item.isDirectory()) {
                            FileUtil.copyDirectory(item, dst);
                        } else if (item.isFile()) {
                            FileUtil.copyFile(item, dst);
                        }
                    }
                }
            }
        } else {
            FileUtil.deleteContents(targetWebapps);
        }

        if (cleanWorkDir) {
            FileUtil.deleteContents(new File(base, "work"));
        }

        FileUtil.writeText(new File(base, "conf/server.xml"), prep.serverXml);
        if (prep.hasManagedUsers && !prep.tomcatUsersXml.isEmpty()) {
            FileUtil.writeText(new File(base, "conf/tomcat-users.xml"), prep.tomcatUsersXml);
        }
        for (PreparedDeployment dep : prep.deployments) {
            FileUtil.writeText(new File(localhostDir, dep.contextFileName), dep.contextXml);
        }
    }

    private static List<String> runBeforeLaunchTasks(Map<String, Object> spec, StringBuilder captured) throws Exception {
        String projectRoot = JsonUtil.str(spec, "projectRoot", "");
        String defaultModulePath = JsonUtil.str(spec, "modulePath", ".");
        List<Map<String, Object>> tasks = JsonUtil.objectList(spec, "beforeLaunchTasks");
        List<String> executed = new ArrayList<String>();

        if (tasks.isEmpty()) {
            String legacyMode = JsonUtil.str(spec, "beforeLaunchBuild", "auto");
            String resolved = resolveAutoBuildMode(legacyMode, projectRoot, spec);
            if (!"none".equals(resolved)) {
                String cmdStr = runBuildGoal(resolved, projectRoot, defaultModulePath, null, captured);
                if (!cmdStr.isEmpty()) executed.add(cmdStr);
            }
            return executed;
        }

        for (Map<String, Object> task : tasks) {
            if (!JsonUtil.bool(task, "enabled", true)) {
                continue;
            }
            String kind = JsonUtil.str(task, "kind", "auto-build").trim().toLowerCase(Locale.ROOT);
            String modPath = JsonUtil.str(task, "modulePath", defaultModulePath);
            String goal = JsonUtil.str(task, "goalOrTask", "").trim();

            if ("clean-work".equals(kind)) {
                String basePath = JsonUtil.str(spec, "catalinaBase", "").trim();
                String homePath = JsonUtil.str(spec, "tomcatHome", "").trim();
                if (!basePath.isEmpty()) {
                    File baseFile = new File(basePath);
                    File homeFile = homePath.isEmpty() ? null : new File(homePath);
                    validateSafeCatalinaBase(homeFile, baseFile);
                    File workDir = new File(baseFile, "work");
                    if (workDir.isDirectory()) {
                        FileUtil.deleteContents(workDir);
                    }
                }
                executed.add("clean-work");
            } else if ("maven-goal".equals(kind)) {
                String g = goal.isEmpty() ? "compile" : goal;
                String cmdStr = runBuildGoal("maven", projectRoot, modPath, g, captured);
                if (!cmdStr.isEmpty()) executed.add(cmdStr);
            } else if ("gradle-task".equals(kind)) {
                String t = goal.isEmpty() ? "classes" : goal;
                String cmdStr = runBuildGoal("gradle", projectRoot, modPath, t, captured);
                if (!cmdStr.isEmpty()) executed.add(cmdStr);
            } else if ("auto-build".equals(kind)) {
                String mode = resolveAutoBuildMode("auto", projectRoot, spec);
                if (!"none".equals(mode)) {
                    String cmdStr = runBuildGoal(mode, projectRoot, modPath, null, captured);
                    if (!cmdStr.isEmpty()) executed.add(cmdStr);
                }
            }
        }
        return executed;
    }

    private static String resolveAutoBuildMode(String mode, String projectRoot, Map<String, Object> spec) {
        if ("none".equals(mode)) return "none";
        boolean needsWarPackaging = false;
        for (Map<String, Object> dep : activeDeployments(spec)) {
            String k = JsonUtil.str(dep, "kind", "directory").trim().toLowerCase(Locale.ROOT);
            if ("war".equals(k) || "exploded".equals(k) || "artifact".equals(k)) {
                needsWarPackaging = true;
                break;
            }
        }
        if ("maven-compile".equals(mode)) {
            return needsWarPackaging ? "maven-package" : "maven-compile";
        }
        if ("gradle-classes".equals(mode)) {
            return needsWarPackaging ? "gradle-war" : "gradle-classes";
        }
        if ("auto".equals(mode) && projectRoot != null && !projectRoot.isEmpty()) {
            File root = new File(projectRoot);
            if (new File(root, "pom.xml").isFile()) {
                return needsWarPackaging ? "maven-package" : "maven-compile";
            }
            if (new File(root, "build.gradle").isFile() || new File(root, "build.gradle.kts").isFile()) {
                return needsWarPackaging ? "gradle-war" : "gradle-classes";
            }
        }
        return "none";
    }

    private static String runBuildGoal(
            String mode,
            String projectRoot,
            String modulePath,
            String customGoal,
            StringBuilder captured) throws Exception {
        if (projectRoot == null || projectRoot.isEmpty()) {
            return "";
        }
        File root = new File(projectRoot);
        if (!root.isDirectory()) {
            return "";
        }
        boolean windows = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).contains("win");
        List<String> cmd = new ArrayList<String>();
        boolean isMaven = mode.startsWith("maven");
        boolean isGradle = mode.startsWith("gradle");

        if (isMaven) {
            File wrapper = new File(root, windows ? "mvnw.cmd" : "mvnw");
            if (wrapper.isFile()) {
                if (windows) {
                    cmd.add("cmd");
                    cmd.add("/c");
                    cmd.add(wrapper.getAbsolutePath());
                } else {
                    cmd.add(wrapper.canExecute() ? wrapper.getAbsolutePath() : "sh");
                    if (!wrapper.canExecute()) {
                        cmd.add(wrapper.getAbsolutePath());
                    }
                }
            } else {
                cmd.add(windows ? "mvn.cmd" : "mvn");
            }
            if (modulePath != null && !modulePath.isEmpty() && !".".equals(modulePath)) {
                cmd.add("-pl");
                cmd.add(modulePath);
                cmd.add("-am");
            }
            if (customGoal != null && !customGoal.isEmpty()) {
                for (String token : customGoal.split("\\s+")) {
                    if (!token.isEmpty()) cmd.add(token);
                }
            } else if ("maven-package".equals(mode)) {
                cmd.add("package");
                cmd.add("-DskipTests");
            } else {
                cmd.add("compile");
            }
        } else if (isGradle) {
            File wrapper = new File(root, windows ? "gradlew.bat" : "gradlew");
            if (wrapper.isFile()) {
                if (windows) {
                    cmd.add("cmd");
                    cmd.add("/c");
                    cmd.add(wrapper.getAbsolutePath());
                } else {
                    cmd.add(wrapper.canExecute() ? wrapper.getAbsolutePath() : "sh");
                    if (!wrapper.canExecute()) {
                        cmd.add(wrapper.getAbsolutePath());
                    }
                }
            } else {
                cmd.add(windows ? "gradle.bat" : "gradle");
            }
            String taskName = (customGoal != null && !customGoal.isEmpty())
                    ? customGoal
                    : ("gradle-war".equals(mode) ? "war" : "classes");
            if (modulePath != null && !modulePath.isEmpty() && !".".equals(modulePath) && !taskName.startsWith(":")) {
                String gradlePrefix = ":" + modulePath.replace('\\', '/').replace('/', ':');
                cmd.add(gradlePrefix + ":" + taskName);
            } else {
                cmd.add(taskName);
            }
        } else {
            return "";
        }

        String cmdDisplay = joinStrings(cmd, " ");
        System.out.println("[SmartTomcat Pro] Before-launch build: " + cmdDisplay);
        ProcessBuilder pb = new ProcessBuilder(cmd);
        pb.directory(root);
        pb.redirectErrorStream(true);
        Process proc = pb.start();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(proc.getInputStream(), StandardCharsets.UTF_8))) {
            String line;
            while ((line = reader.readLine()) != null) {
                if (captured != null) {
                    captured.append(line).append('\n');
                } else {
                    System.out.println(line);
                }
            }
        }
        int code = proc.waitFor();
        if (code != 0) {
            throw new IllegalStateException("Before-launch build exited with status " + code + ": " + cmdDisplay);
        }
        return cmdDisplay;
    }

    static boolean sendShutdownWithRetry(String host, int port, String shutdownCmd, long timeoutMs) {
        long deadline = System.currentTimeMillis() + Math.max(500L, timeoutMs);
        while (System.currentTimeMillis() < deadline) {
            if (sendShutdownOnce(host, port, shutdownCmd)) {
                return true;
            }
            try {
                Thread.sleep(200L);
            } catch (InterruptedException ignored) {
                return false;
            }
        }
        return false;
    }

    static void sendShutdownQuietly(String host, int port, String shutdownCmd) {
        sendShutdownOnce(host, port, shutdownCmd);
    }

    private static boolean sendShutdownOnce(String host, int port, String shutdownCmd) {
        if (port <= 0) {
            return false;
        }
        try (Socket socket = new Socket()) {
            socket.connect(new InetSocketAddress(host, port), 500);
            OutputStream out = socket.getOutputStream();
            out.write((shutdownCmd + "\r\n").getBytes(StandardCharsets.UTF_8));
            out.flush();
            return true;
        } catch (IOException ignored) {
            return false;
        }
    }

    private static String findJavaBinary(String jreHome) {
        boolean windows = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).contains("win");
        String exe = windows ? "java.exe" : "java";
        if (jreHome != null && !jreHome.trim().isEmpty()) {
            File bin = new File(new File(jreHome.trim(), "bin"), exe);
            if (bin.isFile()) {
                return bin.getAbsolutePath();
            }
        }
        String currentHome = System.getProperty("java.home", "");
        if (!currentHome.isEmpty()) {
            File bin = new File(new File(currentHome, "bin"), exe);
            if (bin.isFile()) {
                return bin.getAbsolutePath();
            }
        }
        return exe;
    }

    private static boolean isJava9OrNewer(String javaBin) {
        try {
            Process p = new ProcessBuilder(javaBin, "-version").redirectErrorStream(true).start();
            StringBuilder out = new StringBuilder();
            try (BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = r.readLine()) != null) {
                    out.append(line).append('\n');
                }
            }
            p.waitFor();
            String s = out.toString();
            int q1 = s.indexOf('"');
            if (q1 >= 0) {
                int q2 = s.indexOf('"', q1 + 1);
                if (q2 > q1) {
                    String ver = s.substring(q1 + 1, q2);
                    return !ver.startsWith("1.");
                }
            }
        } catch (Exception ignored) {
        }
        return true;
    }

    private static String canonicalOrRaw(String path) {
        if (path == null || path.isEmpty()) {
            return "";
        }
        try {
            return new File(path).getCanonicalPath();
        } catch (IOException ignored) {
            return path;
        }
    }

    private static Map<String, Object> readSpec(String specPath) throws IOException {
        File f = new File(specPath);
        if (!f.isFile()) {
            throw new IllegalArgumentException("Launch spec file does not exist: " + specPath);
        }
        return JsonUtil.parseObject(FileUtil.readText(f));
    }

    private static Map<String, String> parseArgs(String[] args) {
        Map<String, String> map = new LinkedHashMap<String, String>();
        for (int i = 0; i < args.length; i++) {
            String a = args[i];
            if (a.startsWith("--")) {
                String key = a.substring(2);
                String val = (i + 1 < args.length && !args[i + 1].startsWith("--")) ? args[++i] : "true";
                map.put(key, val);
            }
        }
        return map;
    }

    private static String requireFlag(Map<String, String> flags, String name) {
        String val = flags.get(name);
        if (val == null || val.trim().isEmpty()) {
            throw new IllegalArgumentException("Missing required --" + name + " flag");
        }
        return val.trim();
    }

    private static String requireStr(Map<String, Object> map, String key) {
        String val = JsonUtil.str(map, key, "").trim();
        if (val.isEmpty()) {
            throw new IllegalArgumentException("Missing required field '" + key + "' in launch spec");
        }
        return val;
    }

    private static String joinStrings(List<String> list, String sep) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < list.size(); i++) {
            if (i > 0) sb.append(sep);
            sb.append(list.get(i));
        }
        return sb.toString();
    }

    private static void fail(String message) {
        System.err.println(message);
        System.exit(1);
    }

    static final class PreparedDeployment {
        String id;
        String name;
        String kind;
        String contextPath;
        String contextBaseName;
        String contextFileName;
        String docBase;
        String contextXml;
        ClasspathResolver.Result classpath;
    }

    static final class PreparedConfig {
        File tomcatHome;
        File catalinaBase;
        String serverXml;
        String tomcatUsersXml;
        boolean hasManagedUsers;
        List<PreparedDeployment> deployments = new ArrayList<PreparedDeployment>();
    }
}

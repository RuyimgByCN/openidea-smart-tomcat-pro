package io.openidea.smarttomcatpro;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

/**
 * Self-tests for the SmartTomcat Pro pure-Java 8 launcher.
 */
public final class SmartTomcatProLauncherTest {

    public static void main(String[] args) throws Exception {
        testJsonRoundTrip();
        testServerProbeTomeeAndTomcatUsers();
        testTomcatUsersPatching();
        testXmlPatchingAdminDisableAjpSslAndMultiDeploymentContext();
        testMultiDeploymentMaterializeAndDeployTomcatAppsConflictAvoidance();
        testZipExtractionAndZipSlipGuard();
        testJdkDetection();
        testHttpsLocalCaGeneration();
        testCleanSafetyGuard();
        testCatalinaHomeProtectionAndCopyAliasGuard();
        testStripsDisabledAjpAndSslConnectors();
        testTcpShutdownAndPortRelease();
        testBuildChildTomcatCommandDebugChild();
        System.out.println("All SmartTomcatProLauncherTest assertions passed.");
    }

    private static void testJsonRoundTrip() {
        Map<String, Object> obj = new LinkedHashMap<String, Object>();
        obj.put("name", "Tomcat \"Pro\"");
        obj.put("port", Integer.valueOf(8080));
        obj.put("enabled", Boolean.TRUE);
        obj.put("list", Arrays.asList("a", "b"));
        String json = JsonUtil.stringify(obj);
        Map<String, Object> parsed = JsonUtil.parseObject(json);
        assertEq("Tomcat \"Pro\"", JsonUtil.str(parsed, "name", ""));
        assertEq(8080, JsonUtil.integer(parsed, "port", 0));
        assertTrue(JsonUtil.bool(parsed, "enabled", false));
        assertEq(Arrays.asList("a", "b"), JsonUtil.stringList(parsed, "list"));
    }

    @SuppressWarnings("unchecked")
    private static void testServerProbeTomeeAndTomcatUsers() throws Exception {
        File tmp = Files.createTempDirectory("stp-probe-test").toFile();
        try {
            File bin = new File(tmp, "bin");
            File conf = new File(tmp, "conf");
            File lib = new File(tmp, "lib");
            bin.mkdirs();
            conf.mkdirs();
            lib.mkdirs();

            FileUtil.writeText(new File(bin, "bootstrap.jar"), "stub");
            FileUtil.writeText(new File(conf, "server.xml"),
                    "<Server port=\"8005\" shutdown=\"SHUTDOWN\">"
                            + "<Service name=\"Catalina\">"
                            + "<Connector port=\"8080\" protocol=\"HTTP/1.1\"/>"
                            + "<Connector port=\"8443\" protocol=\"HTTP/1.1\" SSLEnabled=\"true\" scheme=\"https\"/>"
                            + "<Connector port=\"8009\" protocol=\"AJP/1.3\"/>"
                            + "</Service></Server>");
            FileUtil.writeText(new File(conf, "tomcat-users.xml"),
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
                            + "<tomcat-users>\n"
                            + "  <!-- <user username=\"commented\" password=\"x\" roles=\"admin\"/> -->\n"
                            + "  <role rolename=\"manager-gui\"/>\n"
                            + "  <user username=\"admin\" password=\"secret\" roles=\"admin,manager-gui\"/>\n"
                            + "</tomcat-users>\n");

            try (ZipOutputStream zos = new ZipOutputStream(new FileOutputStream(new File(lib, "catalina.jar")))) {
                zos.putNextEntry(new ZipEntry("org/apache/catalina/util/ServerInfo.properties"));
                zos.write("server.info=Apache Tomcat/10.1.52\nserver.number=10.1.52.0\n".getBytes(StandardCharsets.UTF_8));
                zos.closeEntry();
            }

            Map<String, Object> info = ServerDetector.probe(tmp);
            assertEq("10.1.52", JsonUtil.str(info, "version", ""));
            assertEq("Tomcat 10.1.52", JsonUtil.str(info, "name", ""));
            assertEq(10, JsonUtil.integer(info, "majorVersion", 0));
            assertEq(false, JsonUtil.bool(info, "isTomee", true));
            List<Map<String, Object>> imported = (List<Map<String, Object>>) info.get("importedUsers");
            assertEq(1, imported.size());
            assertEq("admin", JsonUtil.str(imported.get(0), "username", ""));
            assertEq("admin,manager-gui", JsonUtil.str(imported.get(0), "roles", ""));

            FileUtil.writeText(new File(lib, "tomee-catalina-9.1.0.jar"), "stub");
            Map<String, Object> tomeeInfo = ServerDetector.probe(tmp);
            assertEq(true, JsonUtil.bool(tomeeInfo, "isTomee", false));
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testTomcatUsersPatching() throws Exception {
        String existing = "<tomcat-users>\n"
                + "  <role rolename=\"manager-gui\"/>\n"
                + "  <user username=\"admin\" password=\"old\" roles=\"manager-gui\"/>\n"
                + "</tomcat-users>\n";
        List<Map<String, Object>> managed = new ArrayList<Map<String, Object>>();
        Map<String, Object> u1 = new LinkedHashMap<String, Object>();
        u1.put("username", "admin");
        u1.put("password", "newpass");
        u1.put("roles", "manager-gui,manager-jmx");
        Map<String, Object> u2 = new LinkedHashMap<String, Object>();
        u2.put("username", "tomcat");
        u2.put("password", "s3cret");
        u2.put("roles", "manager-script,admin-gui");
        managed.add(u1);
        managed.add(u2);

        String patched = TomcatXmlUtil.patchTomcatUsersXml(existing, managed);
        assertTrue(patched.contains("rolename=\"manager-jmx\""));
        assertTrue(patched.contains("rolename=\"manager-script\""));
        assertTrue(patched.contains("rolename=\"admin-gui\""));

        List<Map<String, Object>> parsed = TomcatXmlUtil.parseTomcatUsersXml(patched);
        assertEq(2, parsed.size());
        assertEq("newpass", JsonUtil.str(parsed.get(0), "password", ""));
        assertEq("tomcat", JsonUtil.str(parsed.get(1), "username", ""));
    }

    private static void testXmlPatchingAdminDisableAjpSslAndMultiDeploymentContext() throws Exception {
        String rawServer = "<Server port=\"8005\" shutdown=\"SHUTDOWN\">"
                + "<Service name=\"Catalina\">"
                + "<Connector port=\"8080\" protocol=\"HTTP/1.1\"/>"
                + "<Engine name=\"Catalina\" defaultHost=\"localhost\"/>"
                + "</Service></Server>";

        String patchedDisabledAdmin = TomcatXmlUtil.patchServerXml(
                rawServer,
                9090,
                0,
                true,
                9009,
                true,
                9443,
                "/tmp/dev.p12",
                "secret",
                "PKCS12",
                "tomcat",
                10,
                "UTF-8"
        );
        assertTrue(patchedDisabledAdmin.contains("port=\"-1\""));
        assertTrue(patchedDisabledAdmin.contains("port=\"9090\""));
        assertTrue(patchedDisabledAdmin.contains("AJP/1.3"));
        assertTrue(patchedDisabledAdmin.contains("port=\"9009\""));
        assertTrue(patchedDisabledAdmin.contains("SSLHostConfig"));
        assertTrue(patchedDisabledAdmin.contains("certificateKeyAlias=\"tomcat\""));

        // Directory deployment with preserveSessions = false -> Manager pathname=""
        String dirCtx = TomcatXmlUtil.buildContextXml(
                10,
                "directory",
                "/app",
                "/proj/src/main/webapp",
                true,
                false,
                true,
                102400,
                false,
                Collections.singletonList("/proj/target/classes"),
                Collections.singletonList("/repo/a.jar"),
                null
        );
        assertTrue(dirCtx.contains("StandardRoot"));
        assertTrue(dirCtx.contains("PreResources"));
        assertTrue(dirCtx.contains("PostResources"));
        assertTrue(dirCtx.contains("pathname=\"\""));

        // WAR deployment with preserveSessions = true -> no StandardRoot virtual resources, no Manager pathname=""
        String warCtx = TomcatXmlUtil.buildContextXml(
                10,
                "war",
                "/shop",
                "/proj/target/shop.war",
                true,
                false,
                true,
                102400,
                true,
                Collections.<String>emptyList(),
                Collections.<String>emptyList(),
                null
        );
        assertTrue(warCtx.contains("docBase=\"/proj/target/shop.war\""));
        assertTrue(!warCtx.contains("StandardRoot"));
        assertTrue(!warCtx.contains("pathname=\"\""));
    }

    private static void testMultiDeploymentMaterializeAndDeployTomcatAppsConflictAvoidance() throws Exception {
        File tmp = Files.createTempDirectory("stp-materialize-test").toFile();
        try {
            File home = new File(tmp, "tomcat-home");
            File base = new File(tmp, "catalina-base");
            File proj = new File(tmp, "project");
            File app1 = new File(proj, "app1/src/main/webapp");
            File app2 = new File(proj, "app2/target/app2.war");

            new File(home, "bin").mkdirs();
            new File(home, "conf").mkdirs();
            new File(home, "webapps/ROOT").mkdirs();
            new File(home, "webapps/manager").mkdirs();
            app1.mkdirs();
            app2.getParentFile().mkdirs();

            FileUtil.writeText(new File(home, "bin/bootstrap.jar"), "stub");
            FileUtil.writeText(new File(home, "conf/server.xml"),
                    "<Server port=\"8005\" shutdown=\"SHUTDOWN\"><Service name=\"Catalina\"><Connector port=\"8080\" protocol=\"HTTP/1.1\"/><Engine name=\"Catalina\" defaultHost=\"localhost\"/></Service></Server>");
            FileUtil.writeText(new File(home, "conf/tomcat-users.xml"), "<tomcat-users></tomcat-users>");
            FileUtil.writeText(new File(home, "webapps/ROOT/index.html"), "default root");
            FileUtil.writeText(new File(home, "webapps/manager/index.html"), "tomcat manager");
            FileUtil.writeText(new File(app1, "index.html"), "app1");
            FileUtil.writeText(app2, "war-stub");

            Map<String, Object> spec = new LinkedHashMap<String, Object>();
            spec.put("tomcatHome", home.getAbsolutePath());
            spec.put("catalinaBase", base.getAbsolutePath());
            spec.put("projectRoot", proj.getAbsolutePath());
            spec.put("majorVersion", Integer.valueOf(10));
            spec.put("httpPort", Integer.valueOf(8080));
            spec.put("adminPort", Integer.valueOf(8005));
            spec.put("deployTomcatApps", Boolean.TRUE);
            spec.put("preserveSessions", Boolean.TRUE);

            List<Map<String, Object>> deps = new ArrayList<Map<String, Object>>();
            Map<String, Object> d1 = new LinkedHashMap<String, Object>();
            d1.put("id", "d1");
            d1.put("active", Boolean.TRUE);
            d1.put("kind", "directory");
            d1.put("name", "app1");
            d1.put("sourcePath", "app1/src/main/webapp");
            d1.put("contextPath", "/");
            d1.put("modulePath", "app1");
            deps.add(d1);

            Map<String, Object> d2 = new LinkedHashMap<String, Object>();
            d2.put("id", "d2");
            d2.put("active", Boolean.TRUE);
            d2.put("kind", "war");
            d2.put("name", "app2.war");
            d2.put("sourcePath", "app2/target/app2.war");
            d2.put("contextPath", "/shop");
            d2.put("modulePath", "app2");
            deps.add(d2);
            spec.put("deployments", deps);

            List<Map<String, Object>> users = new ArrayList<Map<String, Object>>();
            Map<String, Object> mu = new LinkedHashMap<String, Object>();
            mu.put("username", "tomcat");
            mu.put("password", "secret");
            mu.put("roles", "manager-gui,manager-jmx");
            users.add(mu);
            spec.put("managedUsers", users);

            SmartTomcatProLauncher.PreparedConfig prep = SmartTomcatProLauncher.prepareDocuments(spec, false, true);
            SmartTomcatProLauncher.materializeCatalinaBase(spec, prep);

            assertTrue(new File(base, "conf/Catalina/localhost/ROOT.xml").isFile());
            assertTrue(new File(base, "conf/Catalina/localhost/shop.xml").isFile());
            // Built-in ROOT should be skipped because explicit deployment took "/", while manager is copied
            assertTrue(!new File(base, "webapps/ROOT").exists());
            assertTrue(new File(base, "webapps/manager/index.html").isFile());
            String usersOut = FileUtil.readText(new File(base, "conf/tomcat-users.xml"));
            assertTrue(usersOut.contains("username=\"tomcat\""));
            assertTrue(usersOut.contains("rolename=\"manager-jmx\""));
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testZipExtractionAndZipSlipGuard() throws Exception {
        File tmp = Files.createTempDirectory("stp-zip-test").toFile();
        try {
            File safeZip = new File(tmp, "safe.zip");
            try (ZipOutputStream zos = new ZipOutputStream(new FileOutputStream(safeZip))) {
                zos.putNextEntry(new ZipEntry("apache-tomcat-10.1.34/bin/catalina.sh"));
                zos.write("#!/bin/sh\necho ok\n".getBytes(StandardCharsets.UTF_8));
                zos.closeEntry();
            }
            File outDir = new File(tmp, "out");
            FileUtil.extractZip(safeZip, outDir);
            assertTrue(new File(outDir, "apache-tomcat-10.1.34/bin/catalina.sh").isFile());

            File evilZip = new File(tmp, "evil.zip");
            try (ZipOutputStream zos = new ZipOutputStream(new FileOutputStream(evilZip))) {
                zos.putNextEntry(new ZipEntry("../../escape.txt"));
                zos.write("bad".getBytes(StandardCharsets.UTF_8));
                zos.closeEntry();
            }
            boolean blocked = false;
            try {
                FileUtil.extractZip(evilZip, new File(tmp, "evil-out"));
            } catch (IOException expected) {
                blocked = true;
            }
            assertTrue(blocked);
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testJdkDetection() {
        List<Map<String, Object>> jdks = ServerDetector.detectJdks();
        assertTrue(!jdks.isEmpty());
        for (Map<String, Object> j : jdks) {
            assertTrue(!JsonUtil.str(j, "home", "").isEmpty());
        }
    }

    private static void testHttpsLocalCaGeneration() throws Exception {
        File tmp = Files.createTempDirectory("stp-https-test").toFile();
        try {
            File caDir = new File(tmp, "ca");
            File ksFile = new File(tmp, "ks/localhost.p12");
            Map<String, Object> res = HttpsHelper.setupTrustedLocalhost("local-ca", caDir, ksFile, "changeit");
            assertEq(true, JsonUtil.bool(res, "ok", false));
            assertTrue(ksFile.isFile());
            assertTrue(new File(caDir, "smarttomcat-pro-ca.crt").isFile());
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testCleanSafetyGuard() throws Exception {
        File tmp = Files.createTempDirectory("stp-clean-test").toFile();
        try {
            File bin = new File(tmp, "bin");
            bin.mkdirs();
            FileUtil.writeText(new File(bin, "bootstrap.jar"), "guard");
            boolean refused = false;
            try {
                SmartTomcatProLauncher.cleanCatalinaBaseDirs(tmp);
            } catch (IllegalArgumentException expected) {
                refused = true;
            }
            assertTrue(refused);
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testCatalinaHomeProtectionAndCopyAliasGuard() throws Exception {
        File tmp = Files.createTempDirectory("stp-home-guard-test").toFile();
        try {
            File home = new File(tmp, "tomcat-home");
            File webapp = new File(tmp, "webapp");
            new File(home, "bin").mkdirs();
            new File(home, "conf/Catalina/localhost").mkdirs();
            webapp.mkdirs();

            String origServerXml = "<Server port=\"8005\" shutdown=\"SHUTDOWN\"><Service name=\"Catalina\"><Connector port=\"8080\" protocol=\"HTTP/1.1\"/><Engine name=\"Catalina\" defaultHost=\"localhost\"/></Service></Server>";
            String origWebXml = "<web-app>original-web-xml</web-app>";
            String origLogging = "handlers = java.util.logging.ConsoleHandler";
            String origKeep = "<Context docBase=\"/keep\" />";

            FileUtil.writeText(new File(home, "bin/bootstrap.jar"), "stub");
            FileUtil.writeText(new File(home, "conf/server.xml"), origServerXml);
            FileUtil.writeText(new File(home, "conf/web.xml"), origWebXml);
            FileUtil.writeText(new File(home, "conf/logging.properties"), origLogging);
            FileUtil.writeText(new File(home, "conf/Catalina/localhost/keep.xml"), origKeep);
            FileUtil.writeText(new File(webapp, "index.html"), "ok");

            // 1. Refuse same-file and symlinked alias copy
            File srcFile = new File(home, "conf/web.xml");
            boolean sameCopyRefused = false;
            try {
                FileUtil.copyFile(srcFile, srcFile);
            } catch (IOException expected) {
                sameCopyRefused = true;
            }
            assertTrue(sameCopyRefused);
            assertEq(origWebXml, FileUtil.readText(srcFile));

            // 2. Refuse catalinaBase == tomcatHome in prepareDocuments (even with sslEnabled=true)
            Map<String, Object> spec = new LinkedHashMap<String, Object>();
            spec.put("tomcatHome", home.getAbsolutePath());
            spec.put("catalinaBase", home.getAbsolutePath());
            spec.put("projectRoot", tmp.getAbsolutePath());
            spec.put("sslEnabled", Boolean.TRUE);
            Map<String, Object> dep = new LinkedHashMap<String, Object>();
            dep.put("id", "d1");
            dep.put("active", Boolean.TRUE);
            dep.put("kind", "directory");
            dep.put("name", "app");
            dep.put("sourcePath", webapp.getAbsolutePath());
            dep.put("contextPath", "/app");
            spec.put("deployments", Collections.singletonList(dep));

            boolean directHomeRefused = false;
            try {
                SmartTomcatProLauncher.prepareDocuments(spec, true, true);
            } catch (IllegalArgumentException expected) {
                directHomeRefused = true;
            }
            assertTrue(directHomeRefused);

            // 3. Refuse symlinked catalinaBase -> tomcatHome
            File symlinkBase = new File(tmp, "home-symlink");
            try {
                Files.createSymbolicLink(symlinkBase.toPath(), home.toPath());
                spec.put("catalinaBase", symlinkBase.getAbsolutePath());
                boolean symlinkRefused = false;
                try {
                    SmartTomcatProLauncher.prepareDocuments(spec, true, true);
                } catch (IllegalArgumentException expected) {
                    symlinkRefused = true;
                }
                assertTrue(symlinkRefused);
            } catch (UnsupportedOperationException | IOException ignored) {
                // Symlink creation may be restricted on some Windows setups.
            }

            // Verify all installation files remain byte-identical
            assertEq(origServerXml, FileUtil.readText(new File(home, "conf/server.xml")));
            assertEq(origWebXml, FileUtil.readText(new File(home, "conf/web.xml")));
            assertEq(origLogging, FileUtil.readText(new File(home, "conf/logging.properties")));
            assertEq(origKeep, FileUtil.readText(new File(home, "conf/Catalina/localhost/keep.xml")));
            assertTrue(!new File(home, "conf/smarttomcat-pro-dev.p12").exists());
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void testStripsDisabledAjpAndSslConnectors() throws Exception {
        String xml = "<Server port=\"8005\" shutdown=\"SHUTDOWN\">"
                + "<Service name=\"Catalina\">"
                + "<Connector port=\"8080\" protocol=\"HTTP/1.1\"/>"
                + "<Connector port=\"8009\" protocol=\"AJP/1.3\"/>"
                + "<Connector port=\"8443\" protocol=\"org.apache.coyote.http11.Http11NioProtocol\" SSLEnabled=\"true\" scheme=\"https\" secure=\"true\"/>"
                + "<Engine name=\"Catalina\" defaultHost=\"localhost\"/>"
                + "</Service></Server>";

        String stripped = TomcatXmlUtil.patchServerXml(
                xml, 9080, 9005, false, 8009, false, 8443, "", "", "PKCS12", "", 10, "UTF-8", true
        );
        assertTrue(stripped.contains("port=\"9080\""));
        assertTrue(!stripped.contains("AJP/1.3"));
        assertTrue(!stripped.contains("SSLEnabled=\"true\""));

        String kept = TomcatXmlUtil.patchServerXml(
                xml, 9080, 9005, false, 8009, false, 8443, "", "", "PKCS12", "", 10, "UTF-8", false
        );
        assertTrue(kept.contains("AJP/1.3"));
        assertTrue(kept.contains("SSLEnabled=\"true\""));
    }

    private static void testTcpShutdownAndPortRelease() throws Exception {
        final ServerSocket server = new ServerSocket(0);
        final int port = server.getLocalPort();
        final StringBuilder received = new StringBuilder();
        Thread acceptThread = new Thread(new Runnable() {
            @Override
            public void run() {
                try (Socket client = server.accept();
                     BufferedReader reader = new BufferedReader(new InputStreamReader(client.getInputStream(), StandardCharsets.UTF_8))) {
                    String line = reader.readLine();
                    if (line != null) {
                        received.append(line);
                    }
                    server.close();
                } catch (IOException ignored) {
                }
            }
        });
        acceptThread.start();
        boolean sent = SmartTomcatProLauncher.sendShutdownWithRetry("127.0.0.1", port, "SHUTDOWN", 2000L);
        assertTrue(sent);
        acceptThread.join(2000L);
        assertEq("SHUTDOWN", received.toString());
        assertTrue(SmartTomcatProLauncher.waitForPortRelease("127.0.0.1", port, 2000L));
    }

    private static void testBuildChildTomcatCommandDebugChild() throws Exception {
        File tmp = Files.createTempDirectory("stp-child-debug-test").toFile();
        try {
            SmartTomcatProLauncher.PreparedConfig prep = new SmartTomcatProLauncher.PreparedConfig();
            prep.tomcatHome = new File(tmp, "tomcat");
            prep.catalinaBase = new File(tmp, "base");
            Map<String, Object> spec = new LinkedHashMap<String, Object>();
            spec.put("debugChild", Boolean.TRUE);
            List<String> dbgCmd = SmartTomcatProLauncher.buildChildTomcatCommand(spec, prep, "");
            boolean hasJdwp = false;
            for (String arg : dbgCmd) {
                if (arg.startsWith("-agentlib:jdwp=transport=dt_socket,server=y,suspend=y,address=")) {
                    hasJdwp = true;
                    break;
                }
            }
            assertTrue(hasJdwp);

            spec.put("debugChild", Boolean.FALSE);
            List<String> runCmd = SmartTomcatProLauncher.buildChildTomcatCommand(spec, prep, "");
            for (String arg : runCmd) {
                assertTrue(!arg.startsWith("-agentlib:jdwp="));
            }
        } finally {
            FileUtil.deleteRecursively(tmp);
        }
    }

    private static void assertTrue(boolean cond) {
        if (!cond) {
            throw new AssertionError("Assertion failed");
        }
    }

    private static void assertEq(Object expected, Object actual) {
        if (expected == null ? actual != null : !expected.equals(actual)) {
            throw new AssertionError("Expected <" + expected + "> but got <" + actual + ">");
        }
    }
}

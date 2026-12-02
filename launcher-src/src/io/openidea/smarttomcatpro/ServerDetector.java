package io.openidea.smarttomcatpro;

import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;
import org.xml.sax.InputSource;

import javax.xml.parsers.DocumentBuilder;
import java.io.File;
import java.io.InputStream;
import java.io.StringReader;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Properties;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * Probes local Tomcat/TomEE installations (including tomcat-users.xml), scans common OS paths
 * & IntelliJ IDEA configs (smartTomcatPro.xml, smartTomcat.xml, appServers.xml), and detects JDKs.
 */
public final class ServerDetector {

    private ServerDetector() {}

    public static Map<String, Object> probe(File home) throws Exception {
        if (home == null || !home.isDirectory()) {
            throw new IllegalArgumentException("Tomcat directory does not exist: " + home);
        }
        File canonicalHome = home.getCanonicalFile();
        File bootstrap = new File(canonicalHome, "bin/bootstrap.jar");
        File serverXml = new File(canonicalHome, "conf/server.xml");
        if (!bootstrap.isFile()) {
            throw new IllegalArgumentException("Missing bin/bootstrap.jar in " + canonicalHome);
        }
        if (!serverXml.isFile()) {
            throw new IllegalArgumentException("Missing conf/server.xml in " + canonicalHome);
        }

        String serverInfo = "Apache Tomcat";
        String version = "";
        int majorVersion = 0;

        File catalinaJar = new File(canonicalHome, "lib/catalina.jar");
        if (catalinaJar.isFile()) {
            try (ZipFile zip = new ZipFile(catalinaJar)) {
                ZipEntry entry = zip.getEntry("org/apache/catalina/util/ServerInfo.properties");
                if (entry != null) {
                    try (InputStream in = zip.getInputStream(entry)) {
                        Properties props = new Properties();
                        props.load(in);
                        String info = props.getProperty("server.info", "").trim();
                        String number = props.getProperty("server.number", "").trim();
                        if (!info.isEmpty()) {
                            serverInfo = info;
                            int slash = info.indexOf('/');
                            if (slash >= 0 && slash + 1 < info.length()) {
                                version = info.substring(slash + 1).trim();
                            }
                        }
                        if (version.isEmpty() && !number.isEmpty()) {
                            version = stripFourPartTrailingZero(number);
                        }
                    }
                }
            } catch (Exception ignored) {
            }
        }

        if (version.isEmpty()) {
            version = guessVersionFromName(canonicalHome.getName());
        }
        majorVersion = parseMajorVersion(version);
        boolean isTomee = detectTomee(canonicalHome);

        String xmlText = FileUtil.readText(serverXml);
        TomcatXmlUtil.PortsSummary ports = TomcatXmlUtil.readServerXmlPorts(xmlText);
        List<Map<String, Object>> importedUsers = readTomcatUsers(canonicalHome);

        String displayName = isTomee
                ? ("TomEE" + (version.isEmpty() ? "" : " (" + shortVersion(version) + ")"))
                : ("Tomcat " + (version.isEmpty() ? canonicalHome.getName() : shortVersion(version)));

        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("name", displayName);
        out.put("tomcatHome", canonicalHome.getAbsolutePath());
        out.put("serverInfo", serverInfo);
        out.put("version", version);
        out.put("majorVersion", Integer.valueOf(majorVersion));
        out.put("isTomee", Boolean.valueOf(isTomee));
        out.put("defaultHttpPort", Integer.valueOf(ports.httpPort != null ? ports.httpPort.intValue() : 8080));
        out.put("defaultAdminPort", Integer.valueOf(ports.shutdownPort != null ? ports.shutdownPort.intValue() : 8005));
        if (ports.httpsPort != null) {
            out.put("defaultHttpsPort", ports.httpsPort);
        }
        if (ports.ajpPort != null) {
            out.put("defaultAjpPort", ports.ajpPort);
        }
        out.put("importedUsers", importedUsers);
        return out;
    }

    public static List<Map<String, Object>> readTomcatUsers(File home) {
        File usersXml = new File(home, "conf/tomcat-users.xml");
        if (!usersXml.isFile()) {
            return Collections.emptyList();
        }
        try {
            return TomcatXmlUtil.parseTomcatUsersXml(FileUtil.readText(usersXml));
        } catch (Exception ignored) {
            return Collections.emptyList();
        }
    }

    public static List<Map<String, Object>> detectAll(File managedTomcatsDir) {
        Set<File> candidates = new LinkedHashSet<File>();

        addEnvCandidate(candidates, System.getenv("CATALINA_HOME"));
        addEnvCandidate(candidates, System.getenv("CATALINA_BASE"));

        if (managedTomcatsDir != null && managedTomcatsDir.isDirectory()) {
            scanPrefix(candidates, managedTomcatsDir, "apache-tomcat", false);
            scanPrefix(candidates, managedTomcatsDir, "tomcat", false);
        }

        scanPrefix(candidates, new File("/opt/homebrew/opt"), "tomcat", true);
        scanPrefix(candidates, new File("/usr/local/opt"), "tomcat", true);
        scanPrefix(candidates, new File("/opt"), "tomcat", false);
        scanPrefix(candidates, new File("/opt"), "apache-tomcat", false);
        scanPrefix(candidates, new File("/opt"), "apache-tomee", false);
        scanPrefix(candidates, new File("/usr/local"), "tomcat", false);
        scanPrefix(candidates, new File("/usr/local"), "apache-tomcat", false);
        scanPrefix(candidates, new File("/usr/share"), "tomcat", false);

        String userHome = System.getProperty("user.home", "");
        if (!userHome.isEmpty()) {
            File homeDir = new File(userHome);
            scanPrefix(candidates, homeDir, "tomcat", false);
            scanPrefix(candidates, homeDir, "apache-tomcat", false);
            scanPrefix(candidates, homeDir, "apache-tomee", false);
            scanPrefix(candidates, new File(homeDir, "Library"), "Tomcat", false);
            scanPrefix(candidates, new File(homeDir, "tools"), "tomcat", false);
            scanPrefix(candidates, new File(homeDir, "tools"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Downloads"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents"), "tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents"), "apache-tomee", false);
            scanPrefix(candidates, new File(homeDir, "Documents/tomcat"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents/tomcat"), "tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents/tomcat"), "apache-tomee", false);
            scanPrefix(candidates, new File(homeDir, "Documents/servers"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Documents/servers"), "tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Applications"), "apache-tomcat", false);
            scanPrefix(candidates, new File(homeDir, "Applications"), "tomcat", false);

            importIdeaServers(candidates, homeDir);
        }

        scanPrefix(candidates, new File("C:\\"), "apache-tomcat", false);
        scanPrefix(candidates, new File("C:\\Program Files\\Apache Software Foundation"), "Tomcat", false);

        List<Map<String, Object>> results = new ArrayList<Map<String, Object>>();
        Set<String> seenPaths = new LinkedHashSet<String>();
        for (File dir : candidates) {
            try {
                File canonical = dir.getCanonicalFile();
                if (!seenPaths.add(canonical.getAbsolutePath())) {
                    continue;
                }
                Map<String, Object> probed = probe(canonical);
                if (managedTomcatsDir != null) {
                    String managedCanon = managedTomcatsDir.getCanonicalPath();
                    if (canonical.getAbsolutePath().startsWith(managedCanon + File.separator)) {
                        probed.put("managedInstall", Boolean.TRUE);
                    }
                }
                results.add(probed);
            } catch (Exception ignored) {
            }
        }
        return results;
    }

    public static List<Map<String, Object>> detectJdks() {
        Set<File> candidates = new LinkedHashSet<File>();

        addEnvCandidate(candidates, System.getenv("JAVA_HOME"));
        addEnvCandidate(candidates, System.getProperty("java.home"));

        File macJvmDir = new File("/Library/Java/JavaVirtualMachines");
        if (macJvmDir.isDirectory()) {
            File[] children = macJvmDir.listFiles();
            if (children != null) {
                for (File c : children) {
                    if (c.isDirectory()) {
                        candidates.add(new File(c, "Contents/Home"));
                        candidates.add(c);
                    }
                }
            }
        }

        scanPrefix(candidates, new File("/opt/homebrew/opt"), "openjdk", true);
        scanPrefix(candidates, new File("/usr/local/opt"), "openjdk", true);
        scanPrefix(candidates, new File("/usr/lib/jvm"), "", false);
        scanPrefix(candidates, new File("C:\\Program Files\\Java"), "", false);
        scanPrefix(candidates, new File("C:\\Program Files\\Eclipse Adoptium"), "", false);
        scanPrefix(candidates, new File("C:\\Program Files\\Zulu"), "", false);

        String userHome = System.getProperty("user.home", "");
        if (!userHome.isEmpty()) {
            File homeDir = new File(userHome);
            scanPrefix(candidates, new File(homeDir, ".sdkman/candidates/java"), "", false);
            scanPrefix(candidates, new File(homeDir, ".jdks"), "", false);
            scanPrefix(candidates, new File(homeDir, "Library/Java/JavaVirtualMachines"), "", false);
            File userMacJvm = new File(homeDir, "Library/Java/JavaVirtualMachines");
            if (userMacJvm.isDirectory()) {
                File[] children = userMacJvm.listFiles();
                if (children != null) {
                    for (File c : children) {
                        if (c.isDirectory()) {
                            candidates.add(new File(c, "Contents/Home"));
                        }
                    }
                }
            }
        }

        List<Map<String, Object>> out = new ArrayList<Map<String, Object>>();
        Set<String> seenHomes = new LinkedHashSet<String>();
        for (File dir : candidates) {
            try {
                if (dir == null || !dir.isDirectory()) {
                    continue;
                }
                File home = normalizeJavaHome(dir).getCanonicalFile();
                if (!seenHomes.add(home.getAbsolutePath())) {
                    continue;
                }
                if (!hasJavaBin(home)) {
                    continue;
                }
                Map<String, Object> info = probeJdk(home);
                out.add(info);
            } catch (Exception ignored) {
            }
        }
        return out;
    }

    private static File normalizeJavaHome(File dir) {
        if ("jre".equals(dir.getName()) && dir.getParentFile() != null) {
            File parent = dir.getParentFile();
            if (hasJavaBin(parent) && new File(parent, "release").isFile()) {
                return parent;
            }
        }
        return dir;
    }

    private static boolean hasJavaBin(File home) {
        return new File(home, "bin/java").isFile() || new File(home, "bin/java.exe").isFile();
    }

    private static Map<String, Object> probeJdk(File home) {
        String version = "";
        String vendor = "";
        File releaseFile = new File(home, "release");
        if (releaseFile.isFile()) {
            try {
                String text = FileUtil.readText(releaseFile);
                for (String line : text.split("\r?\n")) {
                    int eq = line.indexOf('=');
                    if (eq <= 0) {
                        continue;
                    }
                    String k = line.substring(0, eq).trim();
                    String v = line.substring(eq + 1).trim();
                    if (v.startsWith("\"") && v.endsWith("\"") && v.length() >= 2) {
                        v = v.substring(1, v.length() - 1);
                    }
                    if ("JAVA_VERSION".equals(k)) {
                        version = v;
                    } else if ("IMPLEMENTOR".equals(k) && vendor.isEmpty()) {
                        vendor = v;
                    }
                }
            } catch (Exception ignored) {
            }
        }
        if (version.isEmpty()) {
            version = guessJdkVersionFromName(home.getName());
        }
        int major = parseJdkMajor(version);
        String name = (!vendor.isEmpty() ? shortenVendor(vendor) + " " : "JDK ")
                + (!version.isEmpty() ? version : home.getName());

        Map<String, Object> map = new LinkedHashMap<String, Object>();
        map.put("id", home.getAbsolutePath());
        map.put("name", name.trim());
        map.put("home", home.getAbsolutePath());
        map.put("version", version);
        map.put("majorVersion", Integer.valueOf(major));
        map.put("vendor", vendor);
        return map;
    }

    private static String shortenVendor(String vendor) {
        String lower = vendor.toLowerCase(Locale.ROOT);
        if (lower.contains("azul")) return "Azul Zulu";
        if (lower.contains("temurin") || lower.contains("eclipse") || lower.contains("adoptium")) return "Temurin";
        if (lower.contains("corretto") || lower.contains("amazon")) return "Corretto";
        if (lower.contains("oracle")) return "Oracle JDK";
        if (lower.contains("jetbrains")) return "JetBrains Runtime";
        if (lower.contains("homebrew")) return "OpenJDK";
        if (lower.contains("microsoft")) return "Microsoft JDK";
        return vendor;
    }

    static int parseJdkMajor(String version) {
        if (version == null || version.trim().isEmpty()) {
            return 0;
        }
        String v = version.trim();
        if (v.startsWith("1.")) {
            v = v.substring(2);
        }
        return parseMajorVersion(v);
    }

    private static String guessJdkVersionFromName(String name) {
        for (String token : name.split("[^0-9._]+")) {
            if (!token.isEmpty() && Character.isDigit(token.charAt(0))) {
                return token;
            }
        }
        return "";
    }

    private static void addEnvCandidate(Set<File> out, String raw) {
        if (raw != null && !raw.trim().isEmpty()) {
            File dir = new File(raw.trim());
            if (dir.isDirectory()) {
                out.add(dir);
            }
        }
    }

    private static void scanPrefix(Set<File> out, File parent, String prefix, boolean checkLibexec) {
        if (parent == null || !parent.isDirectory()) {
            return;
        }
        File[] children = parent.listFiles();
        if (children == null) {
            return;
        }
        String lowerPrefix = prefix.toLowerCase(Locale.ROOT);
        for (File child : children) {
            if (!child.isDirectory() || "current".equals(child.getName())) {
                continue;
            }
            String lowerName = child.getName().toLowerCase(Locale.ROOT);
            if (lowerPrefix.isEmpty() || lowerName.startsWith(lowerPrefix)) {
                if (checkLibexec) {
                    File libexec = new File(child, "libexec");
                    if (libexec.isDirectory()) {
                        out.add(libexec);
                    }
                    File libexecHome = new File(libexec, "openjdk.jdk/Contents/Home");
                    if (libexecHome.isDirectory()) {
                        out.add(libexecHome);
                    }
                }
                out.add(child);
            }
        }
    }

    private static void importIdeaServers(Set<File> out, File homeDir) {
        List<File> roots = new ArrayList<File>();
        roots.add(new File(homeDir, "Library/Application Support/JetBrains"));
        roots.add(new File(homeDir, ".config/JetBrains"));
        String appData = System.getenv("APPDATA");
        if (appData != null && !appData.isEmpty()) {
            roots.add(new File(appData, "JetBrains"));
        }

        for (File root : roots) {
            if (!root.isDirectory()) {
                continue;
            }
            File[] ides = root.listFiles();
            if (ides == null) {
                continue;
            }
            for (File ideDir : ides) {
                if (!ideDir.isDirectory()) {
                    continue;
                }
                File optionsDir = new File(ideDir, "options");
                parseSmartTomcatXml(out, new File(optionsDir, "smartTomcatPro.xml"), homeDir);
                parseSmartTomcatXml(out, new File(optionsDir, "smartTomcat.xml"), homeDir);
                parseAppServersXml(out, new File(optionsDir, "appServers.xml"), homeDir);
            }
        }
    }

    private static void parseSmartTomcatXml(Set<File> out, File xmlFile, File homeDir) {
        if (!xmlFile.isFile()) {
            return;
        }
        try {
            DocumentBuilder builder = TomcatXmlUtil.newSafeDocumentBuilder();
            Document doc = builder.parse(new InputSource(new StringReader(TomcatXmlUtil.stripBom(FileUtil.readText(xmlFile)))));
            NodeList options = doc.getElementsByTagName("option");
            for (int i = 0; i < options.getLength(); i++) {
                if (!(options.item(i) instanceof Element)) {
                    continue;
                }
                Element el = (Element) options.item(i);
                String name = el.getAttribute("name");
                String value = el.getAttribute("value");
                if ("path".equals(name) || "tomcatHome".equals(name) || "catalinaHome".equals(name)) {
                    addExpandedPath(out, value, homeDir);
                }
            }
        } catch (Exception ignored) {
        }
    }

    private static void parseAppServersXml(Set<File> out, File xmlFile, File homeDir) {
        if (!xmlFile.isFile()) {
            return;
        }
        try {
            DocumentBuilder builder = TomcatXmlUtil.newSafeDocumentBuilder();
            Document doc = builder.parse(new InputSource(new StringReader(TomcatXmlUtil.stripBom(FileUtil.readText(xmlFile)))));
            NodeList options = doc.getElementsByTagName("option");
            for (int i = 0; i < options.getLength(); i++) {
                if (!(options.item(i) instanceof Element)) {
                    continue;
                }
                Element el = (Element) options.item(i);
                if ("CATALINA_HOME".equals(el.getAttribute("name"))) {
                    addExpandedPath(out, el.getAttribute("value"), homeDir);
                }
            }
        } catch (Exception ignored) {
        }
    }

    private static void addExpandedPath(Set<File> out, String raw, File homeDir) {
        if (raw == null || raw.trim().isEmpty()) {
            return;
        }
        String expanded = raw.trim().replace("$USER_HOME$", homeDir.getAbsolutePath());
        File dir = new File(expanded);
        if (dir.isDirectory()) {
            out.add(dir);
        }
    }

    private static boolean detectTomee(File home) {
        File lib = new File(home, "lib");
        File[] files = lib.listFiles();
        if (files == null) {
            return false;
        }
        for (File f : files) {
            String lower = f.getName().toLowerCase(Locale.ROOT);
            if (lower.endsWith(".jar") && (lower.startsWith("tomee-") || lower.startsWith("openejb-core-"))) {
                return true;
            }
        }
        return false;
    }

    private static String guessVersionFromName(String name) {
        int dash = name.lastIndexOf('-');
        if (dash >= 0 && dash + 1 < name.length()) {
            String tail = name.substring(dash + 1);
            if (!tail.isEmpty() && Character.isDigit(tail.charAt(0))) {
                return tail;
            }
        }
        return "";
    }

    static int parseMajorVersion(String version) {
        if (version == null || version.trim().isEmpty()) {
            return 0;
        }
        String v = version.trim();
        int slash = v.indexOf('/');
        if (slash >= 0) {
            v = v.substring(slash + 1).trim();
        }
        StringBuilder digits = new StringBuilder();
        for (int i = 0; i < v.length(); i++) {
            char c = v.charAt(i);
            if (Character.isDigit(c)) {
                digits.append(c);
            } else {
                break;
            }
        }
        if (digits.length() == 0) {
            return 0;
        }
        try {
            return Integer.parseInt(digits.toString());
        } catch (NumberFormatException ignored) {
            return 0;
        }
    }

    private static String shortVersion(String version) {
        String s = version.trim();
        if (s.toLowerCase(Locale.ROOT).startsWith("apache tomcat/")) {
            s = s.substring("apache tomcat/".length()).trim();
        }
        return s;
    }

    private static String stripFourPartTrailingZero(String number) {
        String s = number.trim();
        String[] parts = s.split("\\.");
        if (parts.length == 4 && "0".equals(parts[3])) {
            return parts[0] + "." + parts[1] + "." + parts[2];
        }
        return s;
    }
}

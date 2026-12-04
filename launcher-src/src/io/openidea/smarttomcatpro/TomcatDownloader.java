package io.openidea.smarttomcatpro;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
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
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists and downloads official Apache Tomcat binary distributions with SHA-512 verification
 * and safe Zip Slip-protected extraction.
 */
public final class TomcatDownloader {

    private static final Pattern VERSION_LINK_PATTERN = Pattern.compile("v(\\d+\\.\\d+\\.\\d+)/");
    private static final Pattern STRICT_VERSION_PATTERN = Pattern.compile("^\\d+\\.\\d+\\.\\d+$");

    private TomcatDownloader() {}

    public static List<Map<String, Object>> listAvailableVersions(File installRoot) {
        Map<String, String> byVersion = new LinkedHashMap<String, String>();

        // Query live Apache dlcdn indexes for active branches (Tomcat 11, 10.1, 9.0)
        for (int major : new int[]{11, 10, 9}) {
            List<String> live = fetchVersionsForMajor(major);
            for (String v : live) {
                byVersion.put(v, String.valueOf(major));
            }
        }

        // Fallback & archived LTS entries so the list is always useful offline or for legacy Tomcat 8.5 / 7.0
        List<String> curated = Arrays.asList(
                "11.0.2", "11.0.1",
                "10.1.34", "10.1.30",
                "9.0.98", "9.0.96",
                "8.5.100",
                "7.0.109"
        );
        for (String v : curated) {
            if (!byVersion.containsKey(v)) {
                byVersion.put(v, String.valueOf(ServerDetector.parseMajorVersion(v)));
            }
        }

        List<String> versions = new ArrayList<String>(byVersion.keySet());
        Collections.sort(versions, new Comparator<String>() {
            @Override
            public int compare(String a, String b) {
                return compareVersionsDesc(a, b);
            }
        });

        List<Map<String, Object>> out = new ArrayList<Map<String, Object>>();
        for (String v : versions) {
            int major = ServerDetector.parseMajorVersion(v);
            String baseFile = "apache-tomcat-" + v + ".zip";
            String dlcdn = "https://dlcdn.apache.org/tomcat/tomcat-" + major + "/v" + v + "/bin/" + baseFile;
            String archive = "https://archive.apache.org/dist/tomcat/tomcat-" + major + "/v" + v + "/bin/" + baseFile;
            File installedDir = installRoot != null ? new File(installRoot, "apache-tomcat-" + v) : null;
            boolean installed = installedDir != null && new File(installedDir, "bin/bootstrap.jar").isFile();

            Map<String, Object> item = new LinkedHashMap<String, Object>();
            item.put("major", Integer.valueOf(major));
            item.put("version", v);
            item.put("label", "Apache Tomcat " + v);
            item.put("downloadUrl", (major <= 8) ? archive : dlcdn);
            item.put("archiveUrl", archive);
            item.put("installed", Boolean.valueOf(installed));
            item.put("installedPath", installed && installedDir != null ? installedDir.getAbsolutePath() : "");
            out.add(item);
        }
        return out;
    }

    public static Map<String, Object> downloadAndInstall(String version, File installRoot) throws Exception {
        if (version == null || !STRICT_VERSION_PATTERN.matcher(version.trim()).matches()) {
            throw new IllegalArgumentException("Invalid Tomcat version string: " + version);
        }
        String ver = version.trim();
        int major = ServerDetector.parseMajorVersion(ver);
        if (installRoot == null) {
            throw new IllegalArgumentException("Missing Tomcat install root directory");
        }
        if (!installRoot.exists() && !installRoot.mkdirs()) {
            throw new IOException("Failed to create Tomcat install directory: " + installRoot);
        }

        File targetDir = new File(installRoot, "apache-tomcat-" + ver);
        if (new File(targetDir, "bin/bootstrap.jar").isFile()) {
            Map<String, Object> probed = ServerDetector.probe(targetDir);
            probed.put("managedInstall", Boolean.TRUE);
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("installedPath", targetDir.getCanonicalPath());
            out.put("alreadyInstalled", Boolean.TRUE);
            out.put("server", probed);
            return out;
        }

        String fileName = "apache-tomcat-" + ver + ".zip";
        String dlcdn = "https://dlcdn.apache.org/tomcat/tomcat-" + major + "/v" + ver + "/bin/" + fileName;
        String archive = "https://archive.apache.org/dist/tomcat/tomcat-" + major + "/v" + ver + "/bin/" + fileName;
        List<String> candidateUrls = major <= 8
                ? Collections.singletonList(archive)
                : Arrays.asList(dlcdn, archive);

        File tempZip = new File(installRoot, fileName + ".part");
        File stagingDir = new File(installRoot, ".staging-" + ver + "-" + System.currentTimeMillis());
        try {
            String usedUrl = downloadWithFallback(candidateUrls, tempZip);
            verifySha512IfAvailable(usedUrl + ".sha512", tempZip);

            FileUtil.extractZip(tempZip, stagingDir);
            File extractedRoot = resolveExtractedTomcatRoot(stagingDir, ver);
            if (!new File(extractedRoot, "bin/bootstrap.jar").isFile()) {
                throw new IOException("Downloaded archive did not contain bin/bootstrap.jar");
            }
            if (targetDir.exists()) {
                FileUtil.deleteRecursively(targetDir);
            }
            if (!extractedRoot.renameTo(targetDir)) {
                FileUtil.copyDirectory(extractedRoot, targetDir);
            }
            markScriptsExecutable(new File(targetDir, "bin"));

            Map<String, Object> probed = ServerDetector.probe(targetDir);
            probed.put("managedInstall", Boolean.TRUE);
            Map<String, Object> out = new LinkedHashMap<String, Object>();
            out.put("installedPath", targetDir.getCanonicalPath());
            out.put("alreadyInstalled", Boolean.FALSE);
            out.put("sourceUrl", usedUrl);
            out.put("server", probed);
            return out;
        } finally {
            if (tempZip.exists()) {
                tempZip.delete();
            }
            if (stagingDir.exists()) {
                try {
                    FileUtil.deleteRecursively(stagingDir);
                } catch (IOException ignored) {
                }
            }
        }
    }

    private static List<String> fetchVersionsForMajor(int major) {
        List<String> versions = new ArrayList<String>();
        try {
            String html = httpGetText("https://dlcdn.apache.org/tomcat/tomcat-" + major + "/", 4500);
            Set<String> found = new LinkedHashSet<String>();
            Matcher m = VERSION_LINK_PATTERN.matcher(html);
            while (m.find()) {
                found.add(m.group(1));
            }
            versions.addAll(found);
            Collections.sort(versions, new Comparator<String>() {
                @Override
                public int compare(String a, String b) {
                    return compareVersionsDesc(a, b);
                }
            });
            if (versions.size() > 4) {
                return new ArrayList<String>(versions.subList(0, 4));
            }
        } catch (Exception ignored) {
        }
        return versions;
    }

    private static String downloadWithFallback(List<String> urls, File targetFile) throws IOException {
        IOException lastErr = null;
        for (String rawUrl : urls) {
            try {
                downloadBinary(rawUrl, targetFile);
                return rawUrl;
            } catch (IOException e) {
                lastErr = e;
            }
        }
        throw lastErr != null ? lastErr : new IOException("No Tomcat download URL succeeded");
    }

    private static void downloadBinary(String rawUrl, File targetFile) throws IOException {
        HttpURLConnection conn = openFollowingRedirects(rawUrl, 15000, 60000);
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) {
                throw new IOException("HTTP " + code + " downloading " + rawUrl);
            }
            try (InputStream in = conn.getInputStream();
                 FileOutputStream out = new FileOutputStream(targetFile)) {
                byte[] buf = new byte[16384];
                int n;
                while ((n = in.read(buf)) >= 0) {
                    if (n > 0) {
                        out.write(buf, 0, n);
                    }
                }
            }
        } finally {
            conn.disconnect();
        }
    }

    private static void verifySha512IfAvailable(String shaUrl, File zipFile) throws Exception {
        String text;
        try {
            text = httpGetText(shaUrl, 6000);
        } catch (Exception ignored) {
            return;
        }
        String expected = extractHexDigest(text, 128);
        if (expected == null) {
            return;
        }
        MessageDigest md = MessageDigest.getInstance("SHA-512");
        byte[] bytes = FileUtil.readAllBytes(zipFile);
        byte[] digest = md.digest(bytes);
        StringBuilder hex = new StringBuilder(digest.length * 2);
        for (byte b : digest) {
            hex.append(String.format("%02x", Integer.valueOf(b & 0xff)));
        }
        if (!expected.equalsIgnoreCase(hex.toString())) {
            throw new IOException("SHA-512 checksum verification failed for " + zipFile.getName());
        }
    }

    static String extractHexDigest(String text, int expectedLen) {
        if (text == null) {
            return null;
        }
        Matcher m = Pattern.compile("\\b([0-9a-fA-F]{" + expectedLen + "})\\b").matcher(text);
        return m.find() ? m.group(1).toLowerCase(Locale.ROOT) : null;
    }

    private static String httpGetText(String rawUrl, int readTimeoutMs) throws IOException {
        HttpURLConnection conn = openFollowingRedirects(rawUrl, 5000, readTimeoutMs);
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) {
                throw new IOException("HTTP " + code + " from " + rawUrl);
            }
            try (InputStream in = conn.getInputStream()) {
                return new String(FileUtil.readAllBytes(in), StandardCharsets.UTF_8);
            }
        } finally {
            conn.disconnect();
        }
    }

    private static HttpURLConnection openFollowingRedirects(String rawUrl, int connectMs, int readMs) throws IOException {
        String current = rawUrl;
        for (int hop = 0; hop < 5; hop++) {
            HttpURLConnection conn = (HttpURLConnection) new URL(current).openConnection();
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(connectMs);
            conn.setReadTimeout(readMs);
            conn.setRequestProperty("User-Agent", "OpenIDEA-SmartTomcatPro/0.2.0");
            int status = conn.getResponseCode();
            if (status == HttpURLConnection.HTTP_MOVED_PERM
                    || status == HttpURLConnection.HTTP_MOVED_TEMP
                    || status == 307
                    || status == 308) {
                String loc = conn.getHeaderField("Location");
                conn.disconnect();
                if (loc == null || loc.trim().isEmpty()) {
                    throw new IOException("Redirect without Location from " + current);
                }
                current = new URL(new URL(current), loc).toString();
                continue;
            }
            return conn;
        }
        throw new IOException("Too many HTTP redirects for " + rawUrl);
    }

    private static File resolveExtractedTomcatRoot(File stagingDir, String ver) {
        File expected = new File(stagingDir, "apache-tomcat-" + ver);
        if (expected.isDirectory()) {
            return expected;
        }
        File[] children = stagingDir.listFiles();
        if (children != null) {
            for (File c : children) {
                if (c.isDirectory() && new File(c, "bin/bootstrap.jar").isFile()) {
                    return c;
                }
            }
        }
        return stagingDir;
    }

    private static void markScriptsExecutable(File binDir) {
        if (!binDir.isDirectory()) {
            return;
        }
        File[] files = binDir.listFiles();
        if (files == null) {
            return;
        }
        for (File f : files) {
            if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".sh")) {
                f.setExecutable(true, false);
            }
        }
    }

    static int compareVersionsDesc(String a, String b) {
        String[] pa = a.split("\\.");
        String[] pb = b.split("\\.");
        int len = Math.max(pa.length, pb.length);
        for (int i = 0; i < len; i++) {
            int va = i < pa.length ? parseIntSafe(pa[i]) : 0;
            int vb = i < pb.length ? parseIntSafe(pb[i]) : 0;
            if (va != vb) {
                return Integer.compare(vb, va);
            }
        }
        return b.compareTo(a);
    }

    private static int parseIntSafe(String s) {
        try {
            return Integer.parseInt(s.trim());
        } catch (NumberFormatException ignored) {
            return 0;
        }
    }
}

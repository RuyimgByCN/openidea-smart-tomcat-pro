package io.openidea.smarttomcatpro;

import java.io.BufferedReader;
import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Guided Trusted Localhost HTTPS setup helper supporting mkcert and local Dev CA via keytool.
 */
public final class HttpsHelper {

    private HttpsHelper() {}

    public static Map<String, Object> inspectStatus(String keystorePath, File caDir) {
        String os = detectOs();
        String mkcertPath = findMkcertBinary();
        boolean mkcertAvailable = mkcertPath != null;

        File caCert = new File(caDir, "smarttomcat-pro-ca.crt");
        boolean caExists = caCert.isFile();
        boolean caTrusted = caExists && isCaTrusted(os, caCert);

        File ksFile = (keystorePath != null && !keystorePath.trim().isEmpty())
                ? new File(keystorePath.trim())
                : null;
        boolean keystoreExists = ksFile != null && ksFile.isFile();

        Map<String, Object> out = new LinkedHashMap<String, Object>();
        out.put("os", os);
        out.put("mkcertAvailable", Boolean.valueOf(mkcertAvailable));
        out.put("mkcertPath", mkcertPath != null ? mkcertPath : "");
        out.put("caCertPath", caCert.getAbsolutePath());
        out.put("caExists", Boolean.valueOf(caExists));
        out.put("caTrusted", Boolean.valueOf(caTrusted));
        out.put("keystorePath", ksFile != null ? ksFile.getAbsolutePath() : "");
        out.put("keystoreExists", Boolean.valueOf(keystoreExists));
        out.put("trustCommand", buildTrustCommand(os, caCert));
        return out;
    }

    public static Map<String, Object> setupTrustedLocalhost(
            String mode,
            File caDir,
            File targetKeystore,
            String password) throws Exception {
        String effectiveMode = (mode == null || mode.trim().isEmpty()) ? "local-ca" : mode.trim().toLowerCase(Locale.ROOT);
        String effectivePass = (password == null || password.isEmpty()) ? "changeit" : password;
        if (!caDir.exists() && !caDir.mkdirs()) {
            throw new IOException("Failed to create HTTPS CA directory: " + caDir);
        }
        File ksParent = targetKeystore.getParentFile();
        if (ksParent != null && !ksParent.exists() && !ksParent.mkdirs()) {
            throw new IOException("Failed to create keystore directory: " + ksParent);
        }

        String os = detectOs();
        List<String> steps = new ArrayList<String>();

        if ("mkcert".equals(effectiveMode)) {
            String mkcertBin = findMkcertBinary();
            if (mkcertBin == null) {
                throw new IllegalStateException("mkcert binary not found on PATH or standard Homebrew/usr/local locations.");
            }
            if (targetKeystore.exists()) {
                targetKeystore.delete();
            }
            String out = runProcess(Arrays.asList(
                    mkcertBin,
                    "-pkcs12",
                    "-p12-file", targetKeystore.getAbsolutePath(),
                    "localhost", "127.0.0.1", "::1"
            ));
            steps.add("Generated PKCS12 certificate via mkcert: " + targetKeystore.getAbsolutePath());
            if (!out.trim().isEmpty()) {
                steps.add(out.trim());
            }

            String caRoot = runProcessQuiet(Arrays.asList(mkcertBin, "-CAROOT")).trim();
            File mkcertCa = caRoot.isEmpty() ? null : new File(caRoot, "rootCA.pem");
            boolean caExists = mkcertCa != null && mkcertCa.isFile();
            boolean caTrusted = caExists && isCaTrusted(os, mkcertCa);

            Map<String, Object> res = new LinkedHashMap<String, Object>();
            res.put("ok", Boolean.TRUE);
            res.put("mode", "mkcert");
            res.put("keystorePath", targetKeystore.getAbsolutePath());
            res.put("keystorePass", "changeit");
            res.put("keystoreAlias", "");
            res.put("caCertPath", mkcertCa != null ? mkcertCa.getAbsolutePath() : "");
            res.put("caTrusted", Boolean.valueOf(caTrusted));
            res.put("trustCommand", mkcertBin + " -install");
            res.put("steps", steps);
            return res;
        }

        // Default: "local-ca" using JDK keytool
        String keytool = findKeytoolBinary();
        File caKeystore = new File(caDir, "smarttomcat-pro-ca.p12");
        File caCert = new File(caDir, "smarttomcat-pro-ca.crt");
        String caPass = "smarttomcat-ca";

        if (!caKeystore.isFile() || !caCert.isFile()) {
            if (caKeystore.exists()) caKeystore.delete();
            if (caCert.exists()) caCert.delete();
            runProcess(Arrays.asList(
                    keytool, "-genkeypair",
                    "-alias", "smarttomcat-ca",
                    "-keyalg", "RSA",
                    "-keysize", "2048",
                    "-storetype", "PKCS12",
                    "-keystore", caKeystore.getAbsolutePath(),
                    "-storepass", caPass,
                    "-keypass", caPass,
                    "-dname", "CN=SmartTomcat Pro Local Dev CA, OU=SmartTomcat Pro, O=OpenIDEA, C=US",
                    "-ext", "bc:c=ca:true,pathlen:0",
                    "-ext", "ku:c=keyCertSign,cRLSign",
                    "-validity", "3650"
            ));
            runProcess(Arrays.asList(
                    keytool, "-exportcert",
                    "-rfc",
                    "-alias", "smarttomcat-ca",
                    "-keystore", caKeystore.getAbsolutePath(),
                    "-storepass", caPass,
                    "-file", caCert.getAbsolutePath()
            ));
            steps.add("Created Local Dev Root CA: " + caCert.getAbsolutePath());
        } else {
            steps.add("Reused existing Local Dev Root CA: " + caCert.getAbsolutePath());
        }

        if (targetKeystore.exists()) {
            targetKeystore.delete();
        }
        File csrFile = new File(caDir, "leaf-" + System.currentTimeMillis() + ".csr");
        File signedLeaf = new File(caDir, "leaf-" + System.currentTimeMillis() + ".crt");
        try {
            runProcess(Arrays.asList(
                    keytool, "-genkeypair",
                    "-alias", "tomcat",
                    "-keyalg", "RSA",
                    "-keysize", "2048",
                    "-storetype", "PKCS12",
                    "-keystore", targetKeystore.getAbsolutePath(),
                    "-storepass", effectivePass,
                    "-keypass", effectivePass,
                    "-dname", "CN=localhost, OU=SmartTomcat Pro, O=OpenIDEA, L=Local, ST=Local, C=US",
                    "-ext", "SAN=dns:localhost,ip:127.0.0.1,ip:::1",
                    "-ext", "eku=serverAuth",
                    "-validity", "825"
            ));

            try {
                runProcess(Arrays.asList(
                        keytool, "-certreq",
                        "-alias", "tomcat",
                        "-keystore", targetKeystore.getAbsolutePath(),
                        "-storepass", effectivePass,
                        "-file", csrFile.getAbsolutePath()
                ));
                runProcess(Arrays.asList(
                        keytool, "-gencert",
                        "-rfc",
                        "-alias", "smarttomcat-ca",
                        "-keystore", caKeystore.getAbsolutePath(),
                        "-storepass", caPass,
                        "-infile", csrFile.getAbsolutePath(),
                        "-outfile", signedLeaf.getAbsolutePath(),
                        "-ext", "SAN=dns:localhost,ip:127.0.0.1,ip:::1",
                        "-ext", "eku=serverAuth",
                        "-validity", "825"
                ));
                runProcess(Arrays.asList(
                        keytool, "-importcert",
                        "-noprompt",
                        "-trustcacerts",
                        "-alias", "smarttomcat-ca",
                        "-keystore", targetKeystore.getAbsolutePath(),
                        "-storepass", effectivePass,
                        "-file", caCert.getAbsolutePath()
                ));
                runProcess(Arrays.asList(
                        keytool, "-importcert",
                        "-noprompt",
                        "-alias", "tomcat",
                        "-keystore", targetKeystore.getAbsolutePath(),
                        "-storepass", effectivePass,
                        "-file", signedLeaf.getAbsolutePath()
                ));
                steps.add("Signed localhost SAN certificate with Local Dev Root CA: " + targetKeystore.getAbsolutePath());
            } catch (Exception gencertErr) {
                steps.add("Generated self-signed SAN localhost keystore (CA signing fallback): " + targetKeystore.getAbsolutePath());
            }
        } finally {
            if (csrFile.exists()) csrFile.delete();
            if (signedLeaf.exists()) signedLeaf.delete();
        }

        boolean caTrusted = isCaTrusted(os, caCert);
        Map<String, Object> res = new LinkedHashMap<String, Object>();
        res.put("ok", Boolean.TRUE);
        res.put("mode", "local-ca");
        res.put("keystorePath", targetKeystore.getAbsolutePath());
        res.put("keystorePass", effectivePass);
        res.put("keystoreAlias", "tomcat");
        res.put("caCertPath", caCert.getAbsolutePath());
        res.put("caTrusted", Boolean.valueOf(caTrusted));
        res.put("trustCommand", buildTrustCommand(os, caCert));
        res.put("steps", steps);
        return res;
    }

    static String detectOs() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("mac")) return "macos";
        if (os.contains("win")) return "windows";
        return "linux";
    }

    static String findMkcertBinary() {
        for (String candidate : Arrays.asList("/opt/homebrew/bin/mkcert", "/usr/local/bin/mkcert")) {
            File f = new File(candidate);
            if (f.isFile() && f.canExecute()) {
                return f.getAbsolutePath();
            }
        }
        String path = System.getenv("PATH");
        if (path != null) {
            String binName = detectOs().equals("windows") ? "mkcert.exe" : "mkcert";
            for (String dir : path.split(File.pathSeparator)) {
                if (dir.trim().isEmpty()) continue;
                File f = new File(dir.trim(), binName);
                if (f.isFile() && f.canExecute()) {
                    return f.getAbsolutePath();
                }
            }
        }
        return null;
    }

    static String findKeytoolBinary() {
        String name = detectOs().equals("windows") ? "keytool.exe" : "keytool";
        File kt = new File(new File(System.getProperty("java.home", ""), "bin"), name);
        return kt.isFile() ? kt.getAbsolutePath() : name;
    }

    static String buildTrustCommand(String os, File caCert) {
        String path = caCert.getAbsolutePath();
        if ("macos".equals(os)) {
            return "sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain \"" + path + "\"";
        }
        if ("windows".equals(os)) {
            return "certutil -addstore -user Root \"" + path + "\"";
        }
        return "sudo cp \"" + path + "\" /usr/local/share/ca-certificates/smarttomcat-pro-ca.crt && sudo update-ca-certificates";
    }

    static boolean isCaTrusted(String os, File caCert) {
        if (caCert == null || !caCert.isFile()) {
            return false;
        }
        try {
            if ("macos".equals(os)) {
                Process p = new ProcessBuilder("security", "verify-cert", "-c", caCert.getAbsolutePath())
                        .redirectErrorStream(true).start();
                drain(p);
                return p.waitFor() == 0;
            }
            if ("windows".equals(os)) {
                Process p = new ProcessBuilder("certutil", "-user", "-verifystore", "Root", "SmartTomcat Pro Local Dev CA")
                        .redirectErrorStream(true).start();
                drain(p);
                return p.waitFor() == 0;
            }
            return new File("/usr/local/share/ca-certificates/smarttomcat-pro-ca.crt").isFile();
        } catch (Exception ignored) {
            return false;
        }
    }

    private static String runProcess(List<String> cmd) throws Exception {
        Process p = new ProcessBuilder(cmd).redirectErrorStream(true).start();
        String out = drain(p);
        int code = p.waitFor();
        if (code != 0) {
            throw new IOException("Command failed (" + code + "): " + cmd.get(0) + (out.isEmpty() ? "" : "\n" + out));
        }
        return out;
    }

    private static String runProcessQuiet(List<String> cmd) {
        try {
            Process p = new ProcessBuilder(cmd).redirectErrorStream(true).start();
            String out = drain(p);
            return p.waitFor() == 0 ? out : "";
        } catch (Exception ignored) {
            return "";
        }
    }

    private static String drain(Process p) throws IOException {
        StringBuilder sb = new StringBuilder();
        try (BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream(), StandardCharsets.UTF_8))) {
            String line;
            while ((line = r.readLine()) != null) {
                if (sb.length() > 0) sb.append('\n');
                sb.append(line);
            }
        }
        return sb.toString();
    }
}

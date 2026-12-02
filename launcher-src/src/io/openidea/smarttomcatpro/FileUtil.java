package io.openidea.smarttomcatpro;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.Enumeration;
import java.util.Locale;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * Java 8 file I/O and safe Zip extraction utilities for SmartTomcat Pro.
 */
public final class FileUtil {

    private FileUtil() {}

    public static String readText(File file) throws IOException {
        byte[] bytes = readAllBytes(file);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    public static byte[] readAllBytes(File file) throws IOException {
        try (InputStream in = new FileInputStream(file)) {
            return readAllBytes(in);
        }
    }

    public static byte[] readAllBytes(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[8192];
        int n;
        while ((n = in.read(buf)) >= 0) {
            if (n > 0) {
                out.write(buf, 0, n);
            }
        }
        return out.toByteArray();
    }

    public static void writeText(File file, String content) throws IOException {
        File parent = file.getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) {
            throw new IOException("Failed to create directory: " + parent);
        }
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(content.getBytes(StandardCharsets.UTF_8));
        }
    }

    public static Path resolveRealPath(File file) throws IOException {
        Path path = file.toPath().toAbsolutePath().normalize();
        if (Files.exists(path)) {
            return path.toRealPath();
        }
        Deque<Path> suffix = new ArrayDeque<Path>();
        Path cursor = path;
        while (cursor != null && !Files.exists(cursor)) {
            Path name = cursor.getFileName();
            if (name != null) {
                suffix.push(name);
            }
            cursor = cursor.getParent();
        }
        Path resolved = (cursor != null) ? cursor.toRealPath() : path;
        while (!suffix.isEmpty()) {
            resolved = resolved.resolve(suffix.pop());
        }
        return resolved.normalize();
    }

    public static void copyDirectory(File src, File dst) throws IOException {
        if (!src.isDirectory()) {
            return;
        }
        Path srcReal = resolveRealPath(src);
        Path dstReal = resolveRealPath(dst);
        if (dstReal.equals(srcReal) || dstReal.startsWith(srcReal)) {
            throw new IOException("Refusing to copy directory onto itself or its subdirectory: " + src + " -> " + dst);
        }
        if (!dst.exists() && !dst.mkdirs()) {
            throw new IOException("Failed to create directory: " + dst);
        }
        File[] children = src.listFiles();
        if (children == null) {
            return;
        }
        for (File child : children) {
            File target = new File(dst, child.getName());
            if (child.isDirectory()) {
                copyDirectory(child, target);
            } else if (child.isFile()) {
                copyFile(child, target);
            }
        }
    }

    public static void copyFile(File src, File dst) throws IOException {
        Path srcReal = resolveRealPath(src);
        Path dstReal = resolveRealPath(dst);
        if (dstReal.equals(srcReal)
                || (Files.exists(src.toPath()) && Files.exists(dst.toPath()) && Files.isSameFile(src.toPath(), dst.toPath()))) {
            throw new IOException("Refusing to copy file onto itself or alias: " + src + " -> " + dst);
        }
        File parent = dst.getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) {
            throw new IOException("Failed to create directory: " + parent);
        }
        try (FileInputStream in = new FileInputStream(src);
             FileOutputStream out = new FileOutputStream(dst)) {
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) >= 0) {
                if (n > 0) {
                    out.write(buf, 0, n);
                }
            }
        }
    }

    public static void deleteContents(File dir) throws IOException {
        if (dir == null || !dir.isDirectory()) {
            return;
        }
        File[] children = dir.listFiles();
        if (children == null) {
            return;
        }
        for (File child : children) {
            deleteRecursively(child);
        }
    }

    public static void deleteRecursively(File target) throws IOException {
        if (target == null || (!target.exists() && !Files.isSymbolicLink(target.toPath()))) {
            return;
        }
        if (!Files.isSymbolicLink(target.toPath()) && target.isDirectory()) {
            File[] children = target.listFiles();
            if (children != null) {
                for (File child : children) {
                    deleteRecursively(child);
                }
            }
        }
        if (!target.delete()) {
            throw new IOException("Failed to delete: " + target);
        }
    }

    /**
     * Extracts a ZIP archive into {@code destDir} with strict Zip Slip canonical path protection.
     */
    public static void extractZip(File zipFile, File destDir) throws IOException {
        if (!destDir.exists() && !destDir.mkdirs()) {
            throw new IOException("Failed to create target directory: " + destDir);
        }
        String destCanonical = destDir.getCanonicalPath();
        String destPrefix = destCanonical.endsWith(File.separator)
                ? destCanonical
                : destCanonical + File.separator;

        try (ZipFile zip = new ZipFile(zipFile)) {
            Enumeration<? extends ZipEntry> entries = zip.entries();
            byte[] buf = new byte[8192];
            while (entries.hasMoreElements()) {
                ZipEntry entry = entries.nextElement();
                File outFile = new File(destDir, entry.getName());
                String outCanonical = outFile.getCanonicalPath();
                if (!outCanonical.equals(destCanonical) && !outCanonical.startsWith(destPrefix)) {
                    throw new IOException("Refusing unsafe zip entry outside target directory: " + entry.getName());
                }
                if (entry.isDirectory()) {
                    if (!outFile.exists() && !outFile.mkdirs()) {
                        throw new IOException("Failed to create directory: " + outFile);
                    }
                    continue;
                }
                File parent = outFile.getParentFile();
                if (parent != null && !parent.exists() && !parent.mkdirs()) {
                    throw new IOException("Failed to create parent directory: " + parent);
                }
                try (InputStream in = zip.getInputStream(entry);
                     FileOutputStream out = new FileOutputStream(outFile)) {
                    int n;
                    while ((n = in.read(buf)) >= 0) {
                        if (n > 0) {
                            out.write(buf, 0, n);
                        }
                    }
                }
                String lower = outFile.getName().toLowerCase(Locale.ROOT);
                if (lower.endsWith(".sh") && outFile.getParentFile() != null
                        && "bin".equals(outFile.getParentFile().getName())) {
                    outFile.setExecutable(true, false);
                }
            }
        }
    }
}

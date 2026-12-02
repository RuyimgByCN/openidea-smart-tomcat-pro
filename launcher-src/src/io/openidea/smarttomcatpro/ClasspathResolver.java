package io.openidea.smarttomcatpro;

import java.io.File;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Resolves module classes directories and runtime Maven/Gradle/WEB-INF/lib JARs per deployment.
 * Supports Directory (zero-WAR virtual mounting), Exploded, WAR, and Artifact deployments.
 */
public final class ClasspathResolver {

    private ClasspathResolver() {}

    public static Result resolveForDeployment(Map<String, Object> spec, Map<String, Object> deployment) {
        String projectRoot = JsonUtil.str(spec, "projectRoot", "");
        boolean includeProvided = JsonUtil.bool(spec, "includeProvided", false);
        List<String> extraClasspath = JsonUtil.stringList(spec, "extraClasspath");
        List<String> siblingModules = JsonUtil.stringList(spec, "siblingModules");

        String kind = JsonUtil.str(deployment, "kind", "directory").trim().toLowerCase(Locale.ROOT);
        String modulePath = JsonUtil.str(deployment, "modulePath", ".");
        String sourcePath = JsonUtil.str(deployment, "sourcePath", "");
        List<Map<String, Object>> dependencies = JsonUtil.objectList(deployment, "dependencies");
        if (dependencies.isEmpty()) {
            dependencies = JsonUtil.objectList(spec, "dependencies");
        }

        Set<String> classesDirs = new LinkedHashSet<String>();
        Set<String> jarFiles = new LinkedHashSet<String>();
        Set<String> seenJarNames = new LinkedHashSet<String>();
        List<String> missingArtifacts = new ArrayList<String>();

        File rootDir = projectRoot.isEmpty() ? null : new File(projectRoot);
        File modDir = resolveAgainst(rootDir, modulePath);
        File deployFile = resolveAgainst(rootDir, sourcePath);

        if ("directory".equals(kind)) {
            collectModuleOutputDirs(modDir, classesDirs);
            if (deployFile != null && deployFile.isDirectory()) {
                addIfDir(new File(deployFile, "WEB-INF/classes"), classesDirs);
            }
            for (String sibling : siblingModules) {
                if (!sibling.equals(modulePath)) {
                    File sibDir = resolveAgainst(rootDir, sibling);
                    collectModuleOutputDirs(sibDir, classesDirs);
                }
            }
            if (deployFile != null && deployFile.isDirectory()) {
                collectJarsInDir(new File(deployFile, "WEB-INF/lib"), jarFiles, seenJarNames);
            }
            if (modDir != null) {
                File targetDir = new File(modDir, "target");
                if (targetDir.isDirectory()) {
                    collectJarsInDir(new File(targetDir, "dependency"), jarFiles, seenJarNames);
                }
                File buildInstallDir = new File(modDir, "build/install");
                if (buildInstallDir.isDirectory()) {
                    File[] installs = buildInstallDir.listFiles();
                    if (installs != null) {
                        for (File entry : installs) {
                            if (entry.isDirectory()) {
                                collectJarsInDir(new File(entry, "lib"), jarFiles, seenJarNames);
                            }
                        }
                    }
                }
            }

            if (!dependencies.isEmpty()) {
                File mavenRepo = findMavenLocalRepo();
                File gradleCache = findGradleFilesCache();
                for (Map<String, Object> dep : dependencies) {
                    String group = JsonUtil.str(dep, "group", "").trim();
                    String artifact = JsonUtil.str(dep, "artifact", "").trim();
                    String version = JsonUtil.str(dep, "version", "").trim();
                    String scope = JsonUtil.str(dep, "scope", "").trim().toLowerCase(Locale.ROOT);
                    if (group.isEmpty() || artifact.isEmpty() || version.isEmpty()) {
                        continue;
                    }
                    if (isExcludedScope(scope, includeProvided)) {
                        continue;
                    }
                    File resolved = resolveDependencyJar(mavenRepo, gradleCache, group, artifact, version);
                    if (resolved != null && resolved.isFile()) {
                        if (seenJarNames.add(resolved.getName())) {
                            jarFiles.add(canonicalPath(resolved));
                        }
                    } else {
                        missingArtifacts.add(group + ":" + artifact + ":" + version);
                    }
                }
            }
        }

        // Extra classpath entries apply to all deployment kinds (directory, exploded, war, artifact)
        for (String rawExtra : extraClasspath) {
            File f = resolveAgainst(rootDir, rawExtra);
            if (f == null || !f.exists()) {
                continue;
            }
            String canonical = canonicalPath(f);
            if (f.isDirectory()) {
                classesDirs.add(canonical);
            } else if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".jar")) {
                if (seenJarNames.add(f.getName())) {
                    jarFiles.add(canonical);
                }
            }
        }

        Result result = new Result();
        result.classesDirs.addAll(classesDirs);
        result.jarFiles.addAll(jarFiles);
        result.missingArtifacts.addAll(missingArtifacts);
        return result;
    }

    static File resolveArtifactSource(File rootDir, Map<String, Object> deployment) {
        String sourcePath = JsonUtil.str(deployment, "sourcePath", "").trim();
        String kind = JsonUtil.str(deployment, "kind", "directory").trim().toLowerCase(Locale.ROOT);
        String modulePath = JsonUtil.str(deployment, "modulePath", ".").trim();

        if (!sourcePath.isEmpty()) {
            File direct = resolveAgainst(rootDir, sourcePath);
            if (direct != null && direct.exists()) {
                return direct;
            }
        }

        if ("artifact".equals(kind) || "war".equals(kind) || "exploded".equals(kind)) {
            File modDir = resolveAgainst(rootDir, modulePath);
            if (modDir != null && modDir.isDirectory()) {
                if ("war".equals(kind)) {
                    File found = findFirstWar(new File(modDir, "target"));
                    if (found != null) return found;
                    found = findFirstWar(new File(modDir, "build/libs"));
                    if (found != null) return found;
                } else if ("exploded".equals(kind)) {
                    File found = findExplodedDir(new File(modDir, "target"));
                    if (found != null) return found;
                    found = findExplodedDir(new File(modDir, "build"));
                    if (found != null) return found;
                }
            }
        }
        return resolveAgainst(rootDir, sourcePath);
    }

    private static File findFirstWar(File dir) {
        if (!dir.isDirectory()) return null;
        File[] files = dir.listFiles();
        if (files == null) return null;
        Arrays.sort(files);
        for (File f : files) {
            if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".war")) {
                return f;
            }
        }
        return null;
    }

    private static File findExplodedDir(File dir) {
        if (!dir.isDirectory()) return null;
        File[] files = dir.listFiles();
        if (files == null) return null;
        Arrays.sort(files);
        for (File f : files) {
            if (f.isDirectory() && new File(f, "WEB-INF").isDirectory()) {
                return f;
            }
        }
        return null;
    }

    private static boolean isExcludedScope(String scope, boolean includeProvided) {
        if (scope.isEmpty() || "compile".equals(scope) || "runtime".equals(scope)
                || "runtimeclasspath".equals(scope) || "compileclasspath".equals(scope)) {
            return false;
        }
        if (scope.contains("test")) {
            return true;
        }
        if ("provided".equals(scope) || "providedcompile".equals(scope) || "providedruntime".equals(scope)) {
            return !includeProvided;
        }
        if ("system".equals(scope) || "import".equals(scope)) {
            return true;
        }
        return false;
    }

    private static void collectModuleOutputDirs(File modDir, Set<String> classesDirs) {
        if (modDir == null || !modDir.isDirectory()) {
            return;
        }
        List<String> rels = Arrays.asList(
                "target/classes",
                "build/classes/java/main",
                "build/classes/kotlin/main",
                "build/classes/groovy/main",
                "build/resources/main",
                "out/production/" + modDir.getName(),
                "out/production/classes",
                "WebContent/WEB-INF/classes",
                "web/WEB-INF/classes",
                "src/main/webapp/WEB-INF/classes"
        );
        for (String rel : rels) {
            addIfDir(new File(modDir, rel), classesDirs);
        }
    }

    private static void addIfDir(File dir, Set<String> out) {
        if (dir != null && dir.isDirectory()) {
            out.add(canonicalPath(dir));
        }
    }

    private static void collectJarsInDir(File dir, Set<String> jarFiles, Set<String> seenJarNames) {
        if (dir == null || !dir.isDirectory()) {
            return;
        }
        File[] files = dir.listFiles();
        if (files == null) {
            return;
        }
        Arrays.sort(files);
        for (File f : files) {
            if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".jar")) {
                if (seenJarNames.add(f.getName())) {
                    jarFiles.add(canonicalPath(f));
                }
            }
        }
    }

    static File findMavenLocalRepo() {
        String customProp = System.getProperty("maven.repo.local");
        if (customProp != null && !customProp.trim().isEmpty()) {
            File f = new File(customProp.trim());
            if (f.isDirectory()) {
                return f;
            }
        }
        String userHome = System.getProperty("user.home", "");
        if (!userHome.isEmpty()) {
            File defaultRepo = new File(userHome, ".m2/repository");
            if (defaultRepo.isDirectory()) {
                return defaultRepo;
            }
        }
        return null;
    }

    static File findGradleFilesCache() {
        String gradleUserHome = System.getenv("GRADLE_USER_HOME");
        File base = (gradleUserHome != null && !gradleUserHome.trim().isEmpty())
                ? new File(gradleUserHome.trim())
                : new File(System.getProperty("user.home", ""), ".gradle");
        File filesCache = new File(base, "caches/modules-2/files-2.1");
        return filesCache.isDirectory() ? filesCache : null;
    }

    static File resolveDependencyJar(File mavenRepo, File gradleCache, String group, String artifact, String version) {
        String jarName = artifact + "-" + version + ".jar";
        if (mavenRepo != null) {
            String relGroup = group.replace('.', File.separatorChar);
            File mavenJar = new File(new File(new File(new File(mavenRepo, relGroup), artifact), version), jarName);
            if (mavenJar.isFile()) {
                return mavenJar;
            }
        }
        if (gradleCache != null) {
            File versionDir = new File(new File(new File(gradleCache, group), artifact), version);
            if (versionDir.isDirectory()) {
                File[] hashes = versionDir.listFiles();
                if (hashes != null) {
                    for (File hashDir : hashes) {
                        if (hashDir.isDirectory()) {
                            File candidate = new File(hashDir, jarName);
                            if (candidate.isFile()) {
                                return candidate;
                            }
                        }
                    }
                }
            }
        }
        return null;
    }

    static File resolveAgainst(File root, String path) {
        if (path == null || path.trim().isEmpty()) {
            return null;
        }
        File f = new File(path.trim());
        if (f.isAbsolute() || root == null) {
            return f;
        }
        return new File(root, path.trim());
    }

    private static String canonicalPath(File f) {
        try {
            return f.getCanonicalPath();
        } catch (Exception ignored) {
            return f.getAbsolutePath();
        }
    }

    public static final class Result {
        public final List<String> classesDirs = new ArrayList<String>();
        public final List<String> jarFiles = new ArrayList<String>();
        public final List<String> missingArtifacts = new ArrayList<String>();

        public Map<String, Object> toMap() {
            Map<String, Object> map = new LinkedHashMap<String, Object>();
            map.put("classesDirs", classesDirs);
            map.put("jarFiles", jarFiles);
            map.put("missingArtifacts", missingArtifacts);
            return map;
        }
    }
}

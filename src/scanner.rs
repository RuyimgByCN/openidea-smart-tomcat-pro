use crate::model::{
    DependencyCoord, DeploymentKind, DeploymentSpec, DetectedArtifact, ImportedIdeaConfig,
    ProjectScan, normalize_context_path, stable_hash_hex,
};
use openidea_plugin::{ArtifactKind, Project};
use std::collections::{BTreeMap, BTreeSet};

pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

pub fn scan_project_artifacts(project: &Project, auto_detect: bool) -> ProjectScan {
    let root = project.root().unwrap_or_default();
    let project_name = basename(&root).to_owned();

    let mut module_paths = BTreeSet::new();
    module_paths.insert(".".to_owned());

    let mut artifacts_by_key: BTreeMap<String, DetectedArtifact> = BTreeMap::new();
    let mut has_maven = false;
    let mut has_gradle = false;

    if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
        return ProjectScan {
            project_root: root,
            project_name,
            artifacts: Vec::new(),
            module_paths: module_paths.into_iter().collect(),
            build_tool: "none".to_owned(),
        };
    }

    let pom_files = project.find_files("**/pom.xml", 128).unwrap_or_default();
    let gradle_files = project.find_files("**/build.gradle*", 128).unwrap_or_default();
    let web_xml_files = if auto_detect {
        project.find_files("**/WEB-INF/web.xml", 128).unwrap_or_default()
    } else {
        Vec::new()
    };
    let idea_artifact_files = if auto_detect {
        project.find_files("**/.idea/artifacts/*.xml", 64).unwrap_or_default()
    } else {
        Vec::new()
    };
    let war_files = if auto_detect {
        let mut wars = project.find_files("**/target/*.war", 64).unwrap_or_default();
        wars.extend(project.find_files("**/build/libs/*.war", 64).unwrap_or_default());
        wars
    } else {
        Vec::new()
    };

    for pom in &pom_files {
        if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
            break;
        }
        has_maven = true;
        let mod_rel = module_dir_rel(&root, pom);
        module_paths.insert(mod_rel.clone());
        if !auto_detect {
            continue;
        }
        if let Ok(content) = project.read_file(pom) {
            let info = parse_pom_summary(strip_bom(&content));
            for sub in &info.modules {
                module_paths.insert(join_rel(&mod_rel, sub));
            }
            let webapp_sub = if info.war_source_dir.is_empty() {
                "src/main/webapp"
            } else {
                info.war_source_dir.as_str()
            };
            let webapp_rel = join_rel(&mod_rel, webapp_sub);
            let has_web_xml = project
                .exists(&join_rel(&webapp_rel, "WEB-INF/web.xml"))
                .unwrap_or(false);
            if info.packaging == "war" || has_web_xml {
                let mod_name = if !info.artifact_id.is_empty() {
                    info.artifact_id.clone()
                } else if mod_rel == "." {
                    project_name.clone()
                } else {
                    basename(&mod_rel).to_owned()
                };
                let ctx_name = clean_context_name(if !info.final_name.is_empty() {
                    &info.final_name
                } else {
                    &mod_name
                });
                let module_key = if !info.group_id.is_empty() && !info.artifact_id.is_empty() {
                    format!("{}:{}", info.group_id, info.artifact_id)
                } else {
                    String::new()
                };
                insert_artifact(
                    &mut artifacts_by_key,
                    DetectedArtifact {
                        id: make_artifact_id("dir", &webapp_rel),
                        kind: DeploymentKind::Directory,
                        name: mod_name,
                        source_path: webapp_rel,
                        module_path: mod_rel,
                        module_key,
                        suggested_context_path: format!("/{ctx_name}"),
                        build_tool: "maven".to_owned(),
                        has_web_xml,
                        packaging: if info.packaging.is_empty() {
                            "war".to_owned()
                        } else {
                            info.packaging
                        },
                    },
                );
            }
        }
    }

    for gradle in &gradle_files {
        if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
            break;
        }
        if !gradle.ends_with("build.gradle") && !gradle.ends_with("build.gradle.kts") {
            continue;
        }
        has_gradle = true;
        let mod_rel = module_dir_rel(&root, gradle);
        module_paths.insert(mod_rel.clone());
        if !auto_detect {
            continue;
        }
        if let Ok(content) = project.read_file(gradle) {
            let text = strip_bom(&content);
            let is_war = has_gradle_war_plugin(text);
            let custom_dir = extract_gradle_webapp_dir(text).unwrap_or_else(|| "src/main/webapp".to_owned());
            let webapp_rel = join_rel(&mod_rel, &custom_dir);
            let has_web_xml = project
                .exists(&join_rel(&webapp_rel, "WEB-INF/web.xml"))
                .unwrap_or(false);
            if is_war || has_web_xml {
                let mod_name = if mod_rel == "." {
                    project_name.clone()
                } else {
                    basename(&mod_rel).to_owned()
                };
                let module_key = if mod_rel == "." {
                    ":".to_owned()
                } else {
                    format!(":{}", mod_rel.replace('/', ":"))
                };
                let ctx_name = clean_context_name(&mod_name);
                let key = format!("directory:{webapp_rel}");
                artifacts_by_key.entry(key).or_insert_with(|| DetectedArtifact {
                    id: make_artifact_id("dir", &webapp_rel),
                    kind: DeploymentKind::Directory,
                    name: mod_name,
                    source_path: webapp_rel,
                    module_path: mod_rel,
                    module_key,
                    suggested_context_path: format!("/{ctx_name}"),
                    build_tool: "gradle".to_owned(),
                    has_web_xml,
                    packaging: if is_war { "war".to_owned() } else { "jar".to_owned() },
                });
            }
        }
    }

    for web_xml in &web_xml_files {
        if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
            break;
        }
        let Some(deploy_rel) = deployment_dir_from_web_xml(&root, web_xml) else {
            continue;
        };
        let is_exploded = deploy_rel.starts_with("target/")
            || deploy_rel.contains("/target/")
            || deploy_rel.starts_with("build/")
            || deploy_rel.contains("/build/")
            || deploy_rel.starts_with("out/")
            || deploy_rel.contains("/out/");

        let mod_rel = infer_module_from_deploy(&deploy_rel, &module_paths);
        let mod_name = if is_exploded {
            basename(&deploy_rel).to_owned()
        } else if mod_rel == "." {
            project_name.clone()
        } else {
            basename(&mod_rel).to_owned()
        };
        let kind = if is_exploded {
            DeploymentKind::Exploded
        } else {
            DeploymentKind::Directory
        };
        let key = format!("{}:{deploy_rel}", kind.as_str());
        if artifacts_by_key.contains_key(&key) {
            continue;
        }
        let build_tool = if has_maven {
            "maven"
        } else if has_gradle {
            "gradle"
        } else {
            "none"
        };
        let ctx_name = clean_context_name(&mod_name);
        artifacts_by_key.insert(
            key,
            DetectedArtifact {
                id: make_artifact_id(kind.as_str(), &deploy_rel),
                kind,
                name: mod_name,
                source_path: deploy_rel,
                module_path: mod_rel,
                module_key: String::new(),
                suggested_context_path: format!("/{ctx_name}"),
                build_tool: build_tool.to_owned(),
                has_web_xml: true,
                packaging: if is_exploded { "exploded".into() } else { "war".into() },
            },
        );
    }

    for war in &war_files {
        if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
            break;
        }
        let rel = relative_path(&root, war).replace('\\', "/");
        if rel.ends_with(".original") {
            continue;
        }
        let mod_rel = infer_module_from_deploy(&rel, &module_paths);
        let file_name = basename(&rel).to_owned();
        let ctx_name = clean_context_name(&file_name);
        insert_artifact(
            &mut artifacts_by_key,
            DetectedArtifact {
                id: make_artifact_id("war", &rel),
                kind: DeploymentKind::War,
                name: file_name,
                source_path: rel,
                module_path: mod_rel,
                module_key: String::new(),
                suggested_context_path: format!("/{ctx_name}"),
                build_tool: if has_maven {
                    "maven".to_owned()
                } else if has_gradle {
                    "gradle".to_owned()
                } else {
                    "none".to_owned()
                },
                has_web_xml: false,
                packaging: "war".to_owned(),
            },
        );
    }

    for art_file in &idea_artifact_files {
        if !crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
            break;
        }
        if let Ok(xml) = project.read_file(art_file) {
            for art in parse_idea_artifact_xml(strip_bom(&xml), &root, &module_paths) {
                insert_artifact(&mut artifacts_by_key, art);
            }
        }
    }

    if crate::launcher::has_call_budget(crate::launcher::MIN_SCAN_BUDGET_MS) {
        enrich_artifacts_with_ide_artifacts(project, &root, &mut artifacts_by_key);
    }

    let build_tool = if has_maven {
        "maven".to_owned()
    } else if has_gradle {
        "gradle".to_owned()
    } else {
        "none".to_owned()
    };

    ProjectScan {
        project_root: root,
        project_name,
        artifacts: artifacts_by_key.into_values().collect(),
        module_paths: module_paths.into_iter().collect(),
        build_tool,
    }
}

pub fn enrich_artifacts_with_ide_artifacts(
    project: &Project,
    root: &str,
    artifacts_by_key: &mut BTreeMap<String, DetectedArtifact>,
) {
    let Ok(ide_artifacts) = project.artifacts() else {
        return;
    };
    for art in ide_artifacts {
        let kind = match art.kind {
            ArtifactKind::War => DeploymentKind::War,
            ArtifactKind::WarExploded => DeploymentKind::Exploded,
            ArtifactKind::Jar => continue,
        };
        let out_dir = art.output_directory.trim();
        if out_dir.is_empty() {
            continue;
        }
        let rel = relative_path(root, out_dir).replace('\\', "/");
        let mod_path = if art.module.trim().is_empty() {
            ".".to_owned()
        } else {
            art.module.trim().to_owned()
        };
        let ctx_name = clean_context_name(&art.name);
        insert_artifact(
            artifacts_by_key,
            DetectedArtifact {
                id: if art.id.trim().is_empty() {
                    make_artifact_id(kind.as_str(), &rel)
                } else {
                    art.id.clone()
                },
                kind,
                name: art.name,
                source_path: rel,
                module_path: mod_path,
                module_key: String::new(),
                suggested_context_path: format!("/{ctx_name}"),
                build_tool: art.tool,
                has_web_xml: true,
                packaging: match art.kind {
                    ArtifactKind::War => "war".to_owned(),
                    ArtifactKind::WarExploded => "war-exploded".to_owned(),
                    ArtifactKind::Jar => "jar".to_owned(),
                },
            },
        );
    }
}

fn insert_artifact(map: &mut BTreeMap<String, DetectedArtifact>, item: DetectedArtifact) {
    let key = format!("{}:{}", item.kind.as_str(), item.source_path);
    map.insert(key, item);
}

fn make_artifact_id(prefix: &str, path: &str) -> String {
    format!("art-{prefix}-{}", &stable_hash_hex(path)[..8])
}

pub fn clean_context_name(raw: &str) -> String {
    let mut name = raw.trim().to_owned();
    for suffix in [".war", "_war_exploded", "_war", "-exploded", ":war exploded", ":war"] {
        if name.to_ascii_lowercase().ends_with(suffix) {
            let cut = name.len() - suffix.len();
            name.truncate(cut);
        }
    }
    let trimmed = name.trim_matches(|c: char| c == '-' || c == '_' || c.is_whitespace());
    if trimmed.is_empty() {
        "ROOT".to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub fn parse_idea_artifact_xml(
    xml: &str,
    project_root: &str,
    module_paths: &BTreeSet<String>,
) -> Vec<DetectedArtifact> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<artifact") {
        let after = &rest[start..];
        let Some(end_tag) = after.find('>') else { break };
        let open = &after[..=end_tag];
        let body;
        if open.ends_with("/>") {
            body = "";
            rest = &after[end_tag + 1..];
        } else if let Some(close) = after.find("</artifact>") {
            body = &after[end_tag + 1..close];
            rest = &after[close + "</artifact>".len()..];
        } else {
            break;
        }
        let art_type = xml_attr(open, "type").unwrap_or_default().to_ascii_lowercase();
        if !art_type.contains("war") && !art_type.contains("exploded") {
            continue;
        }
        let name = xml_attr(open, "name").unwrap_or_else(|| "webapp".to_owned());
        let out_path = extract_tag_text(body, "output-path")
            .map(|p| expand_project_dir(&p, project_root))
            .unwrap_or_default();
        if out_path.is_empty() {
            continue;
        }
        let mod_rel = infer_module_from_deploy(&out_path, module_paths);
        let ctx = clean_context_name(&name);
        out.push(DetectedArtifact {
            id: make_artifact_id("artifact", &out_path),
            kind: DeploymentKind::Artifact,
            name,
            source_path: out_path,
            module_path: mod_rel,
            module_key: String::new(),
            suggested_context_path: format!("/{ctx}"),
            build_tool: "idea".to_owned(),
            has_web_xml: false,
            packaging: art_type,
        });
    }
    out
}

pub fn collect_build_dependencies(
    project: &Project,
    module_key: Option<&str>,
    module_path: &str,
) -> Vec<DependencyCoord> {
    let nodes = module_key
        .filter(|k| !k.trim().is_empty())
        .and_then(|k| project.build_dependencies(Some(k)).ok())
        .filter(|list| !list.is_empty())
        .or_else(|| project.build_dependencies(None).ok());

    if let Some(nodes) = nodes {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for node in nodes {
            if node.group.is_empty() || node.artifact.is_empty() || node.version.is_empty() {
                continue;
            }
            let key = format!("{}:{}:{}:{}", node.group, node.artifact, node.version, node.scope);
            if seen.insert(key) {
                out.push(DependencyCoord {
                    group: node.group,
                    artifact: node.artifact,
                    version: node.version,
                    scope: node.scope,
                });
            }
        }
        if !out.is_empty() {
            return out;
        }
    }

    let pom_rel = if module_path.is_empty() || module_path == "." {
        "pom.xml".to_owned()
    } else {
        format!("{}/pom.xml", module_path.trim_end_matches('/'))
    };
    if let Ok(pom_xml) = project.read_file(&pom_rel) {
        return parse_pom_dependencies(strip_bom(&pom_xml));
    }
    Vec::new()
}

pub fn parse_pom_dependencies(xml: &str) -> Vec<DependencyCoord> {
    let stripped = strip_xml_comments(xml);
    let mut props = BTreeMap::new();
    let without_deps = remove_tag_blocks(&stripped, "dependencies");
    let top_only = remove_tag_blocks(&without_deps, "parent");
    if let Some(proj_ver) = extract_tag_text(&top_only, "version") {
        props.insert("project.version".to_owned(), proj_ver);
    }
    if let Some(parent_block) = extract_tag_block(&without_deps, "parent")
        && let Some(parent_ver) = extract_tag_text(&parent_block, "version")
    {
        props.entry("project.version".to_owned()).or_insert(parent_ver);
    }
    if let Some(props_block) = extract_tag_block(&without_deps, "properties") {
        let mut cur = props_block.as_str();
        while let Some(open_start) = cur.find('<') {
            let after = &cur[open_start + 1..];
            if after.starts_with('/') {
                if let Some(gt) = after.find('>') {
                    cur = &after[gt + 1..];
                    continue;
                }
                break;
            }
            let Some(open_end) = after.find('>') else { break };
            let tag = after[..open_end].trim();
            if tag.is_empty() || tag.ends_with('/') {
                cur = &after[open_end + 1..];
                continue;
            }
            let close = format!("</{tag}>");
            let rest = &after[open_end + 1..];
            if let Some(close_idx) = rest.find(&close) {
                let val = rest[..close_idx].trim();
                props.insert(tag.to_owned(), val.to_owned());
                cur = &rest[close_idx + close.len()..];
            } else {
                cur = rest;
            }
        }
    }

    let without_dm = remove_tag_blocks(&stripped, "dependencyManagement");
    let Some(deps_block) = extract_tag_block(&without_dm, "dependencies") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut cur = deps_block.as_str();
    while let Some(start) = cur.find("<dependency>") {
        let after = &cur[start + "<dependency>".len()..];
        let Some(end) = after.find("</dependency>") else { break };
        let block = &after[..end];
        cur = &after[end + "</dependency>".len()..];

        let group = extract_tag_text(block, "groupId").unwrap_or_default();
        let artifact = extract_tag_text(block, "artifactId").unwrap_or_default();
        let raw_ver = extract_tag_text(block, "version").unwrap_or_default();
        let version = resolve_maven_props(&raw_ver, &props);
        let scope = extract_tag_text(block, "scope").unwrap_or_else(|| "compile".to_owned());
        if !group.is_empty()
            && !artifact.is_empty()
            && !version.is_empty()
            && !version.contains("${")
        {
            out.push(DependencyCoord {
                group,
                artifact,
                version,
                scope,
            });
        }
    }
    out
}

fn resolve_maven_props(raw: &str, props: &BTreeMap<String, String>) -> String {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix("${").and_then(|s| s.strip_suffix('}'))
        && let Some(val) = props.get(inner)
    {
        return val.clone();
    }
    trimmed.to_owned()
}

/// Imports SmartTomcat & SmartTomcat Pro run configurations from IntelliJ IDEA XML files.
pub fn import_idea_smart_tomcat_configs(project: &Project) -> Vec<ImportedIdeaConfig> {
    let root = project.root().unwrap_or_default();
    let mut candidates = Vec::new();
    let ws_abs = if root.is_empty() {
        String::new()
    } else {
        format!("{}/.idea/workspace.xml", root.trim_end_matches(['/', '\\']))
    };
    if let Ok(ws) = project
        .read_file(".idea/workspace.xml")
        .or_else(|_| if ws_abs.is_empty() { Err(openidea_plugin::Error::NotFound(String::new())) } else { project.read_file(&ws_abs) })
    {
        candidates.push(ws);
    }
    for glob in ["**/.idea/runConfigurations/*.xml", "**/.run/*.run.xml"] {
        if let Ok(files) = project.find_files(glob, 64) {
            for f in files {
                if let Ok(text) = project.read_file(&f) {
                    candidates.push(text);
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut seen_names = BTreeSet::new();
    for xml in &candidates {
        for cfg in parse_idea_smart_tomcat_xml(strip_bom(xml), &root) {
            if seen_names.insert(cfg.name.clone()) {
                out.push(cfg);
            }
        }
    }
    out
}

pub fn parse_idea_smart_tomcat_xml(xml: &str, project_root: &str) -> Vec<ImportedIdeaConfig> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<configuration") {
        let after_start = &rest[start..];
        let Some(tag_end) = after_start.find('>') else { break };
        let open_tag = &after_start[..=tag_end];
        let is_self_closing = open_tag.ends_with("/>");
        let block_body;
        if is_self_closing {
            block_body = "";
            rest = &after_start[tag_end + 1..];
        } else if let Some(close_idx) = after_start.find("</configuration>") {
            block_body = &after_start[tag_end + 1..close_idx];
            rest = &after_start[close_idx + "</configuration>".len()..];
        } else {
            break;
        }

        let cfg_type = xml_attr(open_tag, "type").unwrap_or_default();
        let factory = xml_attr(open_tag, "factoryName").unwrap_or_default();
        let is_smart_tomcat = cfg_type.contains("com.poratu.idea.plugins.tomcat")
            || cfg_type.contains("com.github.yuezk.tomcat")
            || cfg_type.eq_ignore_ascii_case("SmartTomcat")
            || cfg_type.eq_ignore_ascii_case("SmartTomcatPro")
            || factory.eq_ignore_ascii_case("Smart Tomcat")
            || factory.eq_ignore_ascii_case("Smart Tomcat Pro")
            || factory.eq_ignore_ascii_case("SmartTomcat")
            || factory.eq_ignore_ascii_case("SmartTomcatPro");
        if !is_smart_tomcat {
            continue;
        }

        let name = xml_attr(open_tag, "name")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "SmartTomcat Pro".to_owned());

        let mut item = ImportedIdeaConfig {
            name,
            pass_parent_envs: true,
            allow_multiple_instances: xml_attr(open_tag, "allowRunningInParallel")
                .is_some_and(|v| v == "true"),
            ..Default::default()
        };

        parse_idea_options(block_body, project_root, &mut item);
        out.push(item);
    }
    out
}

fn parse_idea_options(body: &str, project_root: &str, out: &mut ImportedIdeaConfig) {
    let mut single_deploy_dir = String::new();
    let mut single_context_path = "/".to_owned();

    let mut cur = body;
    while let Some(pos) = cur.find("<option") {
        let after = &cur[pos..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..=end];
        cur = &after[end + 1..];
        let Some(opt_name) = xml_attr(tag, "name") else { continue };
        let Some(opt_val) = xml_attr(tag, "value") else { continue };
        let expanded = expand_project_dir(&opt_val, project_root);
        match opt_name.as_str() {
            "tomcatInfo" | "serverName" | "serverPath" | "tomcatHome" => {
                if !expanded.is_empty() {
                    out.server_hint = expanded;
                }
            }
            "docBase" | "webappPath" | "deploymentDir" => {
                if !expanded.is_empty() {
                    single_deploy_dir = expanded;
                }
            }
            "contextPath" => single_context_path = expanded,
            "catalinaBase" => out.catalina_base = expanded,
            "jreHome" | "jdkPath" => out.jre_home = expanded,
            "port" | "serverPort" | "httpPort" => out.http_port = expanded.parse::<u16>().ok(),
            "adminPort" | "shutdownPort" => out.admin_port = expanded.parse::<u16>().ok(),
            "ajpPort" => out.ajp_port = expanded.parse::<u16>().ok(),
            "sslPort" | "httpsPort" => out.ssl_port = expanded.parse::<u16>().ok(),
            "vmOptions" | "VM_OPTIONS" => out.vm_options = expanded,
            "passParentEnvs" | "PASS_PARENT_ENVS" => {
                out.pass_parent_envs = expanded != "false";
            }
            "deployTomcatApps" | "deployApplications" => {
                out.deploy_tomcat_apps = expanded == "true";
            }
            "preserveSessions" => {
                out.preserve_sessions = expanded == "true";
            }
            "extraClassPath" => {
                for p in split_classpath_entries(&expanded) {
                    out.extra_classpath.push(p);
                }
            }
            _ => {}
        }
    }

    // Parse SmartTomcat Pro multi-deployment blocks (<Deployment ... /> or <deployment ... />)
    let mut dep_cur = body;
    let mut dep_idx = 0usize;
    while let Some(pos) = dep_cur.find("<Deployment").or_else(|| dep_cur.find("<deployment")) {
        let after = &dep_cur[pos..];
        let Some(end) = after.find('>') else { break };
        let open = &after[..=end];
        let block = if open.ends_with("/>") {
            dep_cur = &after[end + 1..];
            open
        } else if let Some(close) = after.find("</Deployment>").or_else(|| after.find("</deployment>")) {
            let b = &after[..close];
            dep_cur = &after[close + "</deployment>".len()..];
            b
        } else {
            dep_cur = &after[end + 1..];
            open
        };

        let path = xml_attr(block, "path")
            .or_else(|| xml_attr(block, "docBase"))
            .or_else(|| extract_option_value(block, "path"))
            .or_else(|| extract_option_value(block, "docBase"))
            .map(|v| expand_project_dir(&v, project_root))
            .unwrap_or_default();
        if path.is_empty() {
            continue;
        }
        dep_idx += 1;
        let ctx = xml_attr(block, "contextPath")
            .or_else(|| extract_option_value(block, "contextPath"))
            .unwrap_or_else(|| "/".to_owned());
        let active = xml_attr(block, "active")
            .or_else(|| extract_option_value(block, "active"))
            .map(|v| v != "false")
            .unwrap_or(true);
        let kind_str = xml_attr(block, "type")
            .or_else(|| xml_attr(block, "kind"))
            .or_else(|| extract_option_value(block, "type"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        let kind = if kind_str.contains("war") {
            DeploymentKind::War
        } else if kind_str.contains("exploded") {
            DeploymentKind::Exploded
        } else if kind_str.contains("artifact") {
            DeploymentKind::Artifact
        } else {
            DeploymentKind::Directory
        };
        let name = xml_attr(block, "name")
            .or_else(|| extract_option_value(block, "name"))
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| basename(&path).to_owned());

        let context_xml_path = xml_attr(block, "contextXmlPath")
            .or_else(|| extract_option_value(block, "contextXmlPath"))
            .map(|v| expand_project_dir(&v, project_root))
            .unwrap_or_default();

        out.deployments.push(DeploymentSpec {
            id: format!("dep-imp-{dep_idx}"),
            active,
            kind,
            name,
            source_path: path,
            context_path: normalize_context_path(&ctx),
            module_path: ".".to_owned(),
            module_key: String::new(),
            artifact_id: String::new(),
            context_xml_path,
        });
    }

    if out.deployments.is_empty() {
        if single_deploy_dir.is_empty()
            && let Some(v) = extract_tag_text(body, "webapp_path")
        {
            single_deploy_dir = expand_project_dir(&v, project_root);
        }
        if single_context_path == "/"
            && let Some(v) = extract_tag_text(body, "web_path")
        {
            single_context_path = v;
        }
        if !single_deploy_dir.is_empty() {
            let kind = if single_deploy_dir.to_ascii_lowercase().ends_with(".war") {
                DeploymentKind::War
            } else {
                DeploymentKind::Directory
            };
            out.deployments.push(DeploymentSpec {
                id: "dep-imp-1".to_owned(),
                active: true,
                kind,
                name: basename(&single_deploy_dir).to_owned(),
                source_path: single_deploy_dir,
                context_path: normalize_context_path(&single_context_path),
                module_path: ".".to_owned(),
                module_key: String::new(),
                artifact_id: String::new(),
                context_xml_path: String::new(),
            });
        }
    }

    if out.server_hint.is_empty()
        && let Some(v) = extract_tag_text(body, "server")
    {
        out.server_hint = expand_project_dir(&v, project_root);
    }
    if out.http_port.is_none()
        && let Some(v) = extract_tag_text(body, "port")
    {
        out.http_port = v.parse::<u16>().ok();
    }
    if out.vm_options.is_empty()
        && let Some(v) = extract_tag_text(body, "vm_options")
    {
        out.vm_options = v;
    }

    let mut env_cur = body;
    while let Some(pos) = env_cur.find("<env") {
        let after = &env_cur[pos..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..=end];
        env_cur = &after[end + 1..];
        if let (Some(k), Some(v)) = (xml_attr(tag, "name"), xml_attr(tag, "value"))
            && !k.trim().is_empty()
        {
            out.env_vars.insert(k, v);
        }
    }
}

fn split_classpath_entries(raw: &str) -> Vec<String> {
    if raw.contains(';') {
        return raw
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ':' {
            let trimmed = cur.trim();
            let is_win_drive = trimmed.len() == 1
                && trimmed.chars().next().is_some_and(|d| d.is_ascii_alphabetic())
                && matches!(chars.peek(), Some('\\' | '/'));
            if is_win_drive {
                cur.push(c);
                continue;
            }
            if !trimmed.is_empty() {
                out.push(trimmed.to_owned());
            }
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

fn extract_option_value(body: &str, key: &str) -> Option<String> {
    let mut cur = body;
    while let Some(pos) = cur.find("<option") {
        let after = &cur[pos..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..=end];
        cur = &after[end + 1..];
        if xml_attr(tag, "name").as_deref() == Some(key) {
            return xml_attr(tag, "value");
        }
    }
    None
}

fn expand_project_dir(raw: &str, project_root: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("$PROJECT_DIR$/") {
        rest.to_owned()
    } else if trimmed == "$PROJECT_DIR$" {
        ".".to_owned()
    } else if !project_root.is_empty() {
        relative_path(project_root, trimmed)
    } else {
        trimmed.to_owned()
    }
}

fn xml_attr(tag: &str, key: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{key}={quote}");
        if let Some(idx) = tag.find(&needle) {
            let after = &tag[idx + needle.len()..];
            if let Some(end) = after.find(quote) {
                return Some(unescape_xml_entities(&after[..end]));
            }
        }
    }
    None
}

fn unescape_xml_entities(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn relative_path<'a>(root: &str, abs_or_rel: &'a str) -> String {
    let norm_root = root.trim_end_matches(['/', '\\']);
    let norm_path = abs_or_rel.replace('\\', "/");
    let norm_root_slash = norm_root.replace('\\', "/");
    if let Some(rest) = norm_path.strip_prefix(&format!("{norm_root_slash}/")) {
        if rest.is_empty() {
            ".".to_owned()
        } else {
            rest.to_owned()
        }
    } else if norm_path == norm_root_slash {
        ".".to_owned()
    } else {
        abs_or_rel.to_owned()
    }
}

pub fn find_artifact_for_path(scan: &ProjectScan, abs_or_rel: &str) -> Option<DetectedArtifact> {
    let rel = relative_path(&scan.project_root, abs_or_rel).replace('\\', "/");
    scan.artifacts
        .iter()
        .filter(|w| {
            let m = w.module_path.replace('\\', "/");
            let d = w.source_path.replace('\\', "/");
            rel == d
                || rel.starts_with(&format!("{d}/"))
                || m == "."
                || rel == m
                || rel.starts_with(&format!("{m}/"))
        })
        .max_by_key(|w| {
            let kind_bonus = if w.kind == DeploymentKind::Directory { 1000 } else { 0 };
            let mod_len = if w.module_path == "." { 0 } else { w.module_path.len() };
            kind_bonus + mod_len
        })
        .cloned()
        .or_else(|| scan.artifacts.first().cloned())
}

#[derive(Default)]
pub struct PomSummary {
    pub group_id: String,
    pub artifact_id: String,
    pub packaging: String,
    pub final_name: String,
    pub war_source_dir: String,
    pub modules: Vec<String>,
}

pub fn parse_pom_summary(xml: &str) -> PomSummary {
    let mut summary = PomSummary::default();
    let stripped = strip_xml_comments(xml);
    let without_nested = remove_tag_blocks(
        &remove_tag_blocks(
            &remove_tag_blocks(&stripped, "parent"),
            "dependencies",
        ),
        "dependencyManagement",
    );
    let top_only = remove_tag_blocks(&without_nested, "build");
    if let Some(gid) = extract_tag_text(&top_only, "groupId") {
        summary.group_id = gid;
    } else if let Some(parent_block) = extract_tag_block(&stripped, "parent")
        && let Some(pgid) = extract_tag_text(&parent_block, "groupId")
    {
        summary.group_id = pgid;
    }
    if let Some(aid) = extract_tag_text(&top_only, "artifactId") {
        summary.artifact_id = aid;
    }
    if let Some(pkg) = extract_tag_text(&top_only, "packaging") {
        summary.packaging = pkg.to_ascii_lowercase();
    }
    if let Some(build_block) = extract_tag_block(&without_nested, "build") {
        if let Some(final_name) = extract_tag_text(&build_block, "finalName")
            && !final_name.contains("${")
        {
            summary.final_name = final_name;
        }
        if let Some(war_src) = extract_tag_text(&build_block, "warSourceDirectory")
            && !war_src.contains("${")
        {
            summary.war_source_dir = war_src;
        }
    }
    if let Some(modules_block) = extract_tag_block(&without_nested, "modules") {
        let mut cursor = modules_block.as_str();
        while let Some(start) = cursor.find("<module>") {
            let after = &cursor[start + "<module>".len()..];
            if let Some(end) = after.find("</module>") {
                let m = after[..end].trim();
                if !m.is_empty() {
                    summary.modules.push(m.to_owned());
                }
                cursor = &after[end + "</module>".len()..];
            } else {
                break;
            }
        }
    }
    summary
}

pub fn has_gradle_war_plugin(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("id 'war'")
        || lower.contains("id \"war\"")
        || lower.contains("id(\"war\")")
        || lower.contains("apply plugin: 'war'")
        || lower.contains("apply plugin: \"war\"")
        || lower.contains("apply(plugin = \"war\")")
        || lower.contains("war {")
}

fn extract_gradle_webapp_dir(text: &str) -> Option<String> {
    for key in ["webAppDirName", "webAppDirectory"] {
        if let Some(idx) = text.find(key) {
            let slice = &text[idx..text.len().min(idx + 120)];
            for quote in ['"', '\''] {
                if let Some(q1) = slice.find(quote) {
                    let after = &slice[q1 + 1..];
                    if let Some(q2) = after.find(quote) {
                        let candidate = after[..q2].trim();
                        if !candidate.is_empty() && !candidate.contains('$') {
                            return Some(candidate.to_owned());
                        }
                    }
                }
            }
        }
    }
    None
}

fn module_dir_rel(root: &str, file_path: &str) -> String {
    let rel = relative_path(root, file_path).replace('\\', "/");
    match rel.rsplit_once('/') {
        Some((dir, _)) if !dir.is_empty() => dir.to_owned(),
        _ => ".".to_owned(),
    }
}

fn deployment_dir_from_web_xml(root: &str, web_xml_path: &str) -> Option<String> {
    let rel = relative_path(root, web_xml_path).replace('\\', "/");
    let stripped = rel.strip_suffix("/WEB-INF/web.xml")?;
    if stripped.is_empty() {
        Some(".".to_owned())
    } else {
        Some(stripped.to_owned())
    }
}

fn infer_module_from_deploy(deploy_rel: &str, modules: &BTreeSet<String>) -> String {
    for suffix in ["/src/main/webapp", "/WebContent", "/web", "/webapp"] {
        if let Some(prefix) = deploy_rel.strip_suffix(suffix) {
            return if prefix.is_empty() {
                ".".to_owned()
            } else {
                prefix.to_owned()
            };
        }
    }
    if deploy_rel == "src/main/webapp"
        || deploy_rel == "WebContent"
        || deploy_rel == "web"
        || deploy_rel == "webapp"
    {
        return ".".to_owned();
    }
    modules
        .iter()
        .filter(|m| *m != "." && deploy_rel.starts_with(&format!("{m}/")))
        .max_by_key(|m| m.len())
        .cloned()
        .unwrap_or_else(|| ".".to_owned())
}

fn join_rel(base: &str, sub: &str) -> String {
    let s = sub.trim_start_matches("./").trim_end_matches('/');
    if base.is_empty() || base == "." {
        if s.is_empty() { ".".to_owned() } else { s.to_owned() }
    } else if s.is_empty() || s == "." {
        base.to_owned()
    } else {
        format!("{}/{}", base.trim_end_matches('/'), s)
    }
}

fn basename(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("webapp")
}

fn strip_xml_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        if let Some(end) = after.find("-->") {
            rest = &after[end + 3..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn remove_tag_blocks(input: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(&open) {
        let after_open = &rest[start + open.len()..];
        let is_exact_tag = after_open
            .chars()
            .next()
            .is_some_and(|c| c == '>' || c.is_whitespace());
        if !is_exact_tag {
            out.push_str(&rest[..start + open.len()]);
            rest = after_open;
            continue;
        }
        out.push_str(&rest[..start]);
        if let Some(end) = rest[start..].find(&close) {
            rest = &rest[start + end + close.len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn extract_tag_block(input: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = input.find(&open)?;
    let after = &input[start + open.len()..];
    let end = after.find(&close)?;
    Some(after[..end].to_owned())
}

fn extract_tag_text(input: &str, tag: &str) -> Option<String> {
    let block = extract_tag_block(input, tag)?;
    let trimmed = block.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_smart_tomcat_pro_multi_deployment_xml() {
        let xml = r#"
        <project>
          <component name="RunManager">
            <configuration name="Shop Pro" type="com.github.yuezk.tomcat" factoryName="Smart Tomcat Pro" allowRunningInParallel="true">
              <option name="tomcatInfo" value="Tomcat 10.1" />
              <option name="httpPort" value="8080" />
              <option name="httpsPort" value="8443" />
              <option name="preserveSessions" value="true" />
              <option name="deployTomcatApps" value="true" />
              <Deployment type="directory" name="web" path="$PROJECT_DIR$/web/src/main/webapp" contextPath="/" />
              <Deployment type="war" name="api.war" path="$PROJECT_DIR$/api/target/api.war" contextPath="/api" />
            </configuration>
          </component>
        </project>
        "#;
        let parsed = parse_idea_smart_tomcat_xml(xml, "/repo/shop");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "Shop Pro");
        assert!(parsed[0].allow_multiple_instances);
        assert!(parsed[0].preserve_sessions);
        assert!(parsed[0].deploy_tomcat_apps);
        assert_eq!(parsed[0].deployments.len(), 2);
        assert_eq!(parsed[0].deployments[0].kind, DeploymentKind::Directory);
        assert_eq!(parsed[0].deployments[1].kind, DeploymentKind::War);
        assert_eq!(parsed[0].deployments[1].context_path, "/api");
    }

    #[test]
    fn cleans_artifact_context_names() {
        assert_eq!(clean_context_name("shop-web_war_exploded"), "shop-web");
        assert_eq!(clean_context_name("shop-web:war exploded"), "shop-web");
        assert_eq!(clean_context_name("api-service.war"), "api-service");
    }

    #[test]
    fn splits_windows_and_unix_extra_classpath_and_reads_context_xml_path() {
        assert_eq!(
            split_classpath_entries(r"C:\libs\a.jar;D:\libs\b.jar"),
            vec![r"C:\libs\a.jar", r"D:\libs\b.jar"]
        );
        assert_eq!(
            split_classpath_entries(r"C:\libs\only.jar"),
            vec![r"C:\libs\only.jar"]
        );
        assert_eq!(
            split_classpath_entries("/a/1.jar:/b/2.jar"),
            vec!["/a/1.jar", "/b/2.jar"]
        );

        let xml = r#"
        <project>
          <component name="RunManager">
            <configuration name="Win Pro" type="com.github.yuezk.tomcat" factoryName="Smart Tomcat Pro">
              <option name="extraClassPath" value="C:\libs\only.jar" />
              <Deployment type="directory" name="web" path="$PROJECT_DIR$/web" contextPath="/web" contextXmlPath="$PROJECT_DIR$/conf/ctx.xml" />
            </configuration>
          </component>
        </project>
        "#;
        let parsed = parse_idea_smart_tomcat_xml(xml, "/repo");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].extra_classpath, vec![r"C:\libs\only.jar"]);
        assert_eq!(parsed[0].deployments[0].context_xml_path, "conf/ctx.xml");
    }
}

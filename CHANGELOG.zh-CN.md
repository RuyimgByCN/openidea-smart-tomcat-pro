## 0.3.5（适配 OpenIDEA API 1.26）

- 升级插件清单与 SDK 至 OpenIDEA API 1.26（`engines.openidea = "^1.26"`）。
- 新增跨调用后台启动任务（`begin_detached_task`），支持通过 `task-cancelled` 事件停止并清理任务。
- 为多模块扫描与启动器操作增加 `call_budget` 预算保护。

## 0.3.3（适配 OpenIDEA v0.1.61 / API 1.24）

- 基于 OpenIDEA `v0.1.61`（`engines.openidea = "^1.24"`）构建。
- 通过 `host::refresh_run_configurations` 实时刷新动态运行配置，并修复 `runConsole.toolbar` 的 `when` 上下文键（`runConfigKind` / `runConfigId`）。
- 新增装订线 `pick_at` 多配置菜单与运行中会话一键重启/停止（支持多制品与根路径边界隔离），并新增 `smart-tomcat-pro-webapp` WAR 新建项目生成器。

## 0.3.2（适配 OpenIDEA v0.1.60 / API 1.23）

- 基于 OpenIDEA `v0.1.60`（`engines.openidea = "^1.23"`）构建。
- 订阅 `build-synced`（失败同步跳过刷新）与按运行会话过滤的 `java-classes-redefined` 热替换事件。
- 将内部命令 `prepare-run-config` 标记为 `hidden = true`，恢复品牌 `--accent` 色彩并适配 `#9865` 主按钮与控件令牌。

## 0.3.1（适配 OpenIDEA v0.1.58 / API 1.21）

- 基于 OpenIDEA `v0.1.58`（`engines.openidea = "^1.21"`）构建。
- 新增运行/调试控制台本地访问 URL 可点击跳转（`host::set_console_links` -> `open-browser`）与运行中实例数量角标（`host::set_view_badge`）。

## 0.3.0（适配 OpenIDEA API 1.21）

- 升级插件清单与 SDK 至 OpenIDEA API 1.21（`engines.openidea = "^1.21"`）。
- 新增自定义 JDK 动态环回调试（`debugChild` + 动态 `javaDebug`）、控制台日志文件跳转以及原生 `run-started` / `run-exited` 生命周期与 `stop_run` 停止支持。
- 集成 IDE 托管 JDK（`build.sdks`）、构建产物（`build.artifacts`）、原生文件选择框、Run Anything（`tomcat-pro`）、Run Console 工具栏与原生弹窗视图。
- 补充 `[capabilities.reasons]` 权限说明、分段设置控件及防抖文件订阅。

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

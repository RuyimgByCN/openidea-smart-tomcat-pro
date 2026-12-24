## 0.3.5 (OpenIDEA API 1.26)

- Upgraded manifest and SDK to OpenIDEA API 1.26 (`engines.openidea = "^1.26"`).
- Added cross-call detached startup task (`begin_detached_task`) with `task-cancelled` stop/cleanup handling.
- Added `call_budget` guards for multi-module scanning and launcher operations.

## 0.3.4 (OpenIDEA v0.1.61 / API 1.24)

- Assigned distinct OpenIDEA built-in icons (`web`, `trash`, `eyedropper`) to the `runConsole.toolbar` commands (`open-browser`, `clean-cache`, `toggle-console-highlight`) so toolbar buttons no longer repeat the plugin icon.

## 0.3.3 (OpenIDEA v0.1.61 / API 1.24)

- Built against OpenIDEA `v0.1.61` (`engines.openidea = "^1.24"`).
- Refreshes dynamic Run/Debug configurations via `host::refresh_run_configurations` and fixes `runConsole.toolbar` `when` context keys (`runConfigKind` / `runConfigId`).
- Added gutter `pick_at` multi-config picker, live session `restart-config` / `stop-config` actions with multi-artifact/root boundary guards, and `smart-tomcat-pro-webapp` WAR project generator (`[[contributes.projectGenerators]]`).

## 0.3.2 (OpenIDEA v0.1.60 / API 1.23)

- Built against OpenIDEA `v0.1.60` (`engines.openidea = "^1.23"`).
- Subscribed to `build-synced` (skipping failed syncs) and session-scoped `java-classes-redefined` HotSwap class-reload events.
- Marked internal `prepare-run-config` with `hidden = true` and restored brand `--accent` alongside `#9865` primary button/control tokens.

## 0.3.1 (OpenIDEA v0.1.58 / API 1.21)

- Built against OpenIDEA `v0.1.58` (`engines.openidea = "^1.21"`).
- Added clickable local HTTP/HTTPS console links (`host::set_console_links` -> `open-browser`) and live running session stripe badge (`host::set_view_badge` on `smart-tomcat-pro`).

## 0.3.0 (OpenIDEA API 1.21)

- Upgraded manifest and SDK to OpenIDEA API 1.21 (`engines.openidea = "^1.21"`).
- Added loopback custom-JDK Java Debug support (`debugChild` + dynamic `javaDebug`), Run Console `logFiles`, and native `run.stop` lifecycle tracking.
- Integrated OpenIDEA JDK SDKs (`build.sdks`), build artifacts (`build.artifacts`), native file pickers (`host::pick_file`), Run Anything (`tomcat-pro`), Run Console toolbar buttons, and native dialog views (`server-manager`, `https-wizard`).
- Added `[capabilities.reasons]`, segmented settings controls, and debounced file subscriptions.

<h1 align="center">Tabnine Pro 2026 - AI Code Completion Plugin for Windows 10/11</h1>

<p align="center"><i>Tabnine Pro 2026 is an AI coding assistant for developers and engineering teams working inside JetBrains and VS Code environments on Windows. This page documents requirements, configuration paths, keyboard shortcuts, CLI flags, and troubleshooting for the Pro 2026 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Tabnine Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://timurbailey.github.io/tabnine-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Tabnine Pro 2026 ships as a local agent plus IDE plugin pair. The agent indexes the current workspace, streams completion tokens into the editor, and forwards optional bug and style checks through the configured backend. The sections below document the Windows build specifically.

### What It Does

Generates single-line and multi-line completions, full-function scaffolds, and inline bug annotations inside supported IDEs. The agent learns project conventions such as naming style, import ordering, and test framework shape from local context.

### Who It Is For

Individual developers, platform admins, and small teams who want autocomplete and style-aware suggestions on Windows workstations without sending full repository contents to a remote server in local mode. Teams using private deployment pick the enterprise backend.

### What Ships in the Build

The `TabninePro2026-x64.msi` installer bundles the background agent service, the CLI helper `tabnine-cli.exe`, and the IDE plugin connectors for JetBrains and VS Code. A portable ZIP build is also provided for locked-down environments.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1909 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz with AVX2 |
| RAM | 4 GB | 16 GB |
| GPU or display | 1280x720 integrated GPU | 1920x1080 discrete GPU with 2 GB VRAM |
| Storage | 2 GB free | 8 GB free on SSD for local index cache |
| IDE or runtime | VS Code 1.80 or JetBrains 2023.1 | VS Code 1.90 or JetBrains 2024.2 |

## Key Features

* **Line and function completion** , suggests the next logical line or an entire function signature based on surrounding code.
* **Project style learning** , indexes local files to match indentation, naming, and import conventions before suggesting tokens.
* **Inline bug flags** , highlights suspicious null checks, off-by-one loop bounds, and unused variables inside the gutter.
* **Local model mode** , runs the completer entirely on the workstation without network egress for source code.
* **Private backend mode** , routes completion requests through a team-owned inference endpoint with configurable TLS pinning.
* **Multi-IDE connector** , exposes the same agent to JetBrains IDEs and VS Code concurrently on one machine.
* **Session telemetry control** , lets administrators disable usage counters and crash reports per-user or per-machine.
* **Update channel pinning** , locks the client to a stable channel to avoid mid-sprint feature drift.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\Tabnine\Pro2026\config.json` | Per-user agent settings, backend URL, and model selection |
| `%APPDATA%\Tabnine\Pro2026\logs\` | Rolling debug and inference logs |
| `%LOCALAPPDATA%\Tabnine\Pro2026\index\` | Workspace index cache (safe to delete, regenerates) |
| `%PROGRAMDATA%\Tabnine\Pro2026\policy.json` | Machine-wide policy overrides pushed by administrators |
| `%PROGRAMDATA%\Tabnine\Pro2026\plugins\` | IDE connector manifests for VS Code and JetBrains |
| `%USERPROFILE%\.tabnine\credentials.json` | Token and license binding for the current user |

| Setting | Default | Notes |
| --- | --- | --- |
| `completion.triggerMode` | `auto` | Accepts `auto`, `manual`, or `off`. Manual requires the accept shortcut. |
| `completion.maxLines` | `6` | Caps multi-line suggestions. Range 1 to 20. |
| `agent.autoStart` | `true` | Starts the agent at user logon. Disable for shared workstations. |
| `backend.mode` | `local` | Accepts `local`, `private`, or `cloud`. |
| `update.channel` | `stable` | Accepts `stable`, `beta`, or `pinned`. |
| `log.level` | `warn` | Accepts `error`, `warn`, `info`, `debug`. |
| `telemetry.enabled` | `true` | Set to `false` to suppress usage counters and crash dumps. |

## Backend Comparison

| Backend | Latency (p50) | Network Egress | RAM on Workstation | Best for |
| --- | --- | --- | --- | --- |
| Local | 45 ms | None for source code | 2.4 GB | Air-gapped and regulated workstations |
| Private | 90 ms | TLS to team endpoint | 780 MB | Teams with an internal inference cluster |
| Cloud | 120 ms | TLS to Tabnine-hosted endpoint | 520 MB | Individual devs who want lighter local footprint |
| Hybrid | 70 ms | Metadata only | 1.6 GB | Mixed teams routing sensitive files locally |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Accept full suggestion | `Tab` |
| Accept next token only | `Ctrl+Right Arrow` |
| Dismiss suggestion | `Esc` |
| Request suggestion manually | `Alt+\` |
| Cycle to next suggestion | `Alt+]` |
| Cycle to previous suggestion | `Alt+[` |
| Toggle completion on or off | `Ctrl+Alt+\` |
| Open Tabnine settings panel | `Ctrl+Alt+,` |
| Restart agent from system tray | `Ctrl+Shift+Click` on tray icon |
| Copy last suggestion to clipboard | `Ctrl+Alt+C` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--config` | `<path>` | Loads an alternate agent config file instead of the default `config.json`. |
| `--backend` | `local\|private\|cloud` | Overrides the backend mode for this invocation only. |
| `--index` | `<folder>` | Rebuilds the workspace index for the given folder and exits. |
| `--log-level` | `error\|warn\|info\|debug` | Sets runtime verbosity for the helper process. |
| `--no-telemetry` | none | Disables counters and crash upload for the current session. |
| `--channel` | `stable\|beta\|pinned` | Selects the update channel used during self-update checks. |
| `--status` | none | Prints agent health, active backend, and license state as JSON. |
| `--reset-creds` | none | Clears `credentials.json` and prompts for re-authentication. |

```
tabnine-cli.exe --config "%LOCALAPPDATA%\Tabnine\Pro2026\config.json" --backend private --status
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Command completed successfully. |
| `1` | Generic failure, check `log.level debug` output. |
| `2` | Invalid argument or unknown flag. |
| `3` | Agent service not running or unreachable. |
| `4` | License or credentials expired, run `--reset-creds`. |

## Troubleshooting

### Completions never appear inside the editor

The agent is running but the IDE connector is not attached. This usually happens after an IDE update wipes the plugin registration.

1. Run `tabnine-cli.exe --status` and confirm the backend reports `connected`.
2. In VS Code, open the Extensions panel and confirm Tabnine Pro 2026 is enabled, not merely installed.
3. In JetBrains, check Settings > Plugins and re-enable the Tabnine connector, then restart the IDE.
4. Verify `completion.triggerMode` is not set to `off` in `config.json`.
5. Recheck `%PROGRAMDATA%\Tabnine\Pro2026\plugins\` for a missing manifest and reinstall the connector.

### Agent starts but the tray icon shows a red badge

The agent cannot reach the configured backend. Common on corporate networks with TLS inspection.

1. Run `tabnine-cli.exe --status` and note the reported endpoint.
2. Confirm the endpoint URL in `config.json` matches your team's deployment documentation.
3. If your proxy performs TLS interception, import the proxy root CA into the Windows certificate store at `certlm.msc`.
4. Switch `backend.mode` to `local` temporarily to isolate whether network egress is the cause.
5. Set `log.level` to `debug`, restart the agent, and inspect `%APPDATA%\Tabnine\Pro2026\logs\agent.log`.

### Local suggestions are slow on first use of each file

Indexing runs lazily for files outside the current workspace cache. This is expected for a few minutes after opening a new repository.

1. Run `tabnine-cli.exe --index "<repo path>"` once to warm the index before opening the IDE.
2. Confirm `%LOCALAPPDATA%\Tabnine\Pro2026\index\` is not excluded from Windows Defender real-time scans.
3. Lower `completion.maxLines` to `3` if the workstation is RAM-constrained.
4. Avoid multiple IDE windows indexing the same repository simultaneously.

### Update stops at the signed MSI stage

Windows Installer repair prompts appear when the previous MSI's product code is orphaned after a partial update.

1. Run `tabnine-cli.exe --channel pinned` to freeze the current channel before retrying.
2. Open Apps > Installed apps and confirm only one Tabnine Pro 2026 entry is present.
3. If a stale entry remains, run the delivered `TabninePro2026-x64.msi` with the `repair` option from an elevated prompt.
4. Confirm the service account has write access to `%PROGRAMDATA%\Tabnine\Pro2026\`.
5. Restart the machine once after the repair completes before re-enabling updates.

## FAQ

### Can I run Tabnine Pro 2026 side by side with the free Tabnine build on the same Windows account?

No. Both builds register the same background agent service name and the same IDE connector identity, so the second install will overwrite the plugin entry. Uninstall the free build first, or install the Pro build under a separate Windows user account.

### Does the local backend send any source code off the workstation?

The local backend keeps file contents and completion prompts on disk. Only anonymized usage counters and crash reports leave the machine, and both are gated by the `telemetry.enabled` setting. Set it to `false` and pass `--no-telemetry` when invoking the CLI to fully suppress egress.

### How do I switch a single project to the private backend without changing the global default?

Create a project-scoped `.tabnine.json` beside your workspace root with `{"backend": {"mode": "private", "endpoint": "https://..."}}`. The agent reads it ahead of `config.json` for that workspace only. The global `backend.mode` value remains unchanged for other projects on the same machine.

## Notes

Tabnine is a trademark of Tabnine Ltd. Tabnine Pro 2026 and the accompanying CLI are distributed under the vendor's commercial license. Windows, JetBrains, and Visual Studio Code are trademarks of their respective owners. Feature availability and default values may change between minor builds.
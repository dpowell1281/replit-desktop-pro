<h1 align="center">Replit Desktop Pro - Cloud IDE Client for Windows 10/11</h1>

<p align="center"><i>A native Windows shell for Replit workspaces, language runtimes, live previews, and one-click deploys. This page documents system requirements, configuration paths, runtime modes, keyboard shortcuts, CLI flags, and fixes for common Windows issues faced by developers and team admins.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Replit Desktop Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://dpowell1281.github.io/replit-desktop-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Replit Desktop Pro wraps the Replit web IDE in a native Windows client with local process launching, tray residency, and deep-link handling. It targets developers who keep several workspaces open

### What It Does

Runs projects in dozens of languages through either a remote Replit container or a locally started runtime, streams the preview into an embedded Chromium window, and exposes the same workspace tree to the Replit CLI and external editors.

### Who It Is For

Individual developers, students, and small teams who want a persistent desktop surface for Replit without keeping a browser tab pinned. Admins deploying on managed Windows fleets also use the MSI and policy files under `%PROGRAMDATA%`.

### What Ships in the Build

The desktop shell, the embedded Replit CLI helper (`replit-desktop.exe`), an updater service, a Share-to-Collaborator hook, and a set of default keybindings. Language toolchains are pulled on demand per workspace rather than bundled.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64 or ARM64) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or better |
| RAM | 4 GB | 16 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling, GPU acceleration on |
| Storage | 2 GB free on system drive | 20 GB free (workspace caches, runtimes) |
| Network | 15 Mbps down for remote workspaces | 50 Mbps symmetric, <80 ms to nearest Replit region |

## Key Features

* **Dual run targets** , starts any workspace in a remote container or a local runtime, switchable per project.
* **Embedded live preview** , renders the running app in a docked Chromium pane with devtools and reload.
* **CLI bridge** , forwards `replit-desktop.exe` subcommands to the same workspace state used by the GUI.
* **Multi-workspace tabs** , keeps up to eight workspaces mounted with preserved terminal scrollback.
* **One-click deploy and share** , pushes a build to a deployment target or generates a collaborator invite link.
* **Port forwarding panel** , exposes local and remote ports and copies the loopback URL to the clipboard.
* **Offline cache mode** , opens previously synced workspaces without a network round trip and replays edits on reconnect.
* **Fleet installer** , supplies an MSI plus ADMX templates for per-machine installs and policy gating.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Replit\config.json` | Per-user settings: run target, editor font, telemetry, update channel. |
| `%APPDATA%\Replit\keybindings.json` | User keybinding overrides layered over defaults. |
| `%LOCALAPPDATA%\Replit\Cache` | Workspace snapshots, offline buffers, and preview assets. |
| `%LOCALAPPDATA%\Replit\logs` | Rolling logs (`app.log`, `cli.log`, `updater.log`). |
| `%PROGRAMDATA%\Replit\policies` | Machine-wide policy JSON and ADMX-backed defaults. |
| `%USERPROFILE%\.replit\auth.json` | Session token store written by the CLI and shared with the GUI. |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `runTarget` | `remote` | Switch to `local` to execute toolchains on the host. |
| `autoStart` | `false` | Launch on login; hidden from the tray when disabled. |
| `updateChannel` | `stable` | Accepts `stable`, `beta`, `nightly`. |
| `logLevel` | `info` | One of `error`, `warn`, `info`, `debug`, `trace`. |
| `telemetry` | `on` | Anonymous usage events; policy can force `off`. |
| `previewRenderer` | `embedded` | Use `external` to open previews in the default browser. |
| `maxMountedWorkspaces` | `8` | Range 1 to 16; higher values raise base RAM use. |

## Backend Comparison

| Run target | Startup latency | RAM footprint | Network dependence | When to pick |
|------------|-----------------|---------------|--------------------|--------------|
| Remote container | 2 to 6 s cold, <1 s warm | ~180 MB client | Required | Language stacks you do not want to install locally. |
| Local runtime | 4 to 15 s first run, <1 s after | 400 MB to 2 GB | Optional after sync | Heavy compilers, offline work, and local debugging. |
| Hybrid (local run, remote deploy) | 4 to 15 s | 600 MB to 2.5 GB | Required at deploy | Iterating locally but shipping to a shared Replit host. |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New workspace tab | `Ctrl+N` |
| Close current workspace tab | `Ctrl+W` |
| Cycle to next workspace | `Ctrl+Tab` |
| Open command palette | `Ctrl+Shift+P` |
| Toggle preview pane | `Ctrl+Shift+V` |
| Reload preview | `Ctrl+Shift+R` |
| Focus integrated terminal | `Ctrl+\`` |
| Copy port forwarding URL | `Ctrl+Shift+U` |
| Trigger deploy | `Ctrl+Shift+D` |
| Open settings JSON | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--workspace` | `<slug>` | Opens or focuses the named workspace at launch. |
| `--target` | `remote` \| `local` \| `hybrid` | Overrides `runTarget` for this session only. |
| `--port-forward` | `<local>:<remote>` | Adds a forwarding rule before the UI loads. |
| `--no-tray` | none | Disables tray residency for session runs. |
| `--headless` | none | Starts the CLI bridge without the GUI window. |
| `--log-level` | `error`..`trace` | Sets verbosity for the session, overriding config. |
| `--profile` | `<name>` | Loads an isolated settings and cache profile. |
| `--check-update` | none | Queries the update channel and exits. |

```bash
replit-desktop.exe --workspace my-api --target hybrid --port-forward 3000:3000 --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success |
| `2` | Invalid flag or argument |
| `3` | Workspace not found or not synced |
| `4` | Authentication required or token expired |
| `5` | Remote container unreachable |

## Troubleshooting

### Preview pane shows a blank white surface

The embedded Chromium pane fails to attach to the forwarded port, usually after the remote container restarted.

1. Open the **Port forwarding** panel and confirm the target port is listed as `active`.
2. Press `Ctrl+Shift+R` to force a preview reload.
3. If the port is missing, delete the forwarding rule and re-add it.
4. Switch `previewRenderer` to `external` in `config.json` to confirm the app itself serves traffic.
5. Restart the workspace from the tray menu to reissue the container tunnel.

### Local runtime fails with "toolchain not found"

The local backend cannot locate the language runtime because the toolchain was never fetched or the cache was cleared.

1. Run `replit-desktop.exe --target local --headless` to trigger a toolchain resolution pass.
2. Check `%LOCALAPPDATA%\Replit\logs\cli.log` for the missing binary name.
3. Delete the stale runtime folder under `%LOCALAPPDATA%\Replit\Cache\runtimes`.
4. Reopen the workspace and allow the fetch to complete before editing.
5. If behind a proxy, set `HTTPS_PROXY` in the environment before relaunching.

### Auth loops on launch after a password change

The cached token in `auth.json` is rejected and the client re-prompts indefinitely.

1. Close all Replit Desktop Pro windows and quit from the tray.
2. Delete `%USERPROFILE%\.replit\auth.json`.
3. Relaunch and sign in once through the browser flow.
4. Confirm the new token appears in `auth.json` with a fresh expiry.
5. Re-register the machine if fleet policy enforces device binding.

### MSI install blocked by policy on managed machines

The installer exits early or the app launches without network access on domain-joined systems.

1. Verify the ADMX templates are imported and check the `updateChannel` and `telemetry` policy values.
2. Confirm `%PROGRAMDATA%\Replit\policies` is readable by the installing user's group.
3. Allow outbound access to the Replit API and container regions through the firewall.
4. Re-run the MSI with `msiexec /i ReplitDesktopPro.msi /l*v install.log` and inspect the log.
5. If AppLocker is enforced, whitelist both `replit-desktop.exe` and the updater service binary.

## FAQ

### Can I point Replit Desktop Pro at a self-hosted or enterprise Replit endpoint?

Yes. Set the endpoint in `%PROGRAMDATA%\Replit\policies` for fleet installs or in `config.json` per user. The client routes both the IDE traffic and CLI bridge calls to that base URL, and `--profile` lets you keep sandbox and production endpoints side by side.

### Does the local run target actually install compilers on my machine?

It does, lazily and per workspace. The first local run of a Python or Node project pulls the matching toolchain into `%LOCALAPPDATA%\Replit\Cache\runtimes`; remote-only users never incur that disk cost, which is why `maxMountedWorkspaces` and cache pruning matter on small SSDs.

### How do collaborator shares differ from deploy targets in the desktop client?

A share generates a scoped invite link tied to the workspace and its current permissions, while a deploy builds an immutable artifact pushed to a hosting target with its own URL. Shares stay editable, deploys do not, and the CLI exposes both through the same workspace handle.

## Notes

Replit and Replit Desktop Pro are trademarks of their respective owners. Windows is a trademark of Microsoft Corporation. Configuration keys, paths, and CLI flags reflect the current stable channel and may change between major releases.
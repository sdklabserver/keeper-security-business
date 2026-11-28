<h1 align="center">Keeper Security Business - Encrypted Password Vault Manager on Windows 10/11</h1>

<p align="center"><i>Keeper Security Business is a zero-knowledge encrypted vault for passwords, passkeys, TOTP codes, and private files on Windows 10/11. This page documents requirements, autofill and browser integration behavior, vault folder layout, keyboard and CLI operations, and fixes for common desktop-client issues faced by IT admins and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-166534?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Keeper Security Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sdklabserver.github.io/keeper-security-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Keeper Security Business runs a local vault client on Windows 10/11 that decrypts records on-device and syncs ciphertext with Keeper's cloud. The desktop app also brokers autofill into Chromium and Gecko browsers through the Keeper browser extension and fills native Windows application logins through the Keeper Fill accessibility hook.

### What It Does

Stores logins, passkeys, TOTP seeds, payment cards, and file attachments inside an encrypted vault protected by a master password and optional biometric unlock. Autofill injects credentials into browser pages and supported Windows applications. Team and client sharing moves records through per-user and per-role permissions rather than plaintext export.

### Who It Is For

Business administrators managing shared folders and role-based access, helpdesk staff handling vault recovery and device approvals, and end users who need credential capture on both browser and desktop workflows. Keeper Commander automation users are covered under Command-Line Options.

### What Ships in the Build

The MSI installs the Keeper desktop client, the Keeper Fill companion service, the Keeper browser extension installer stub, and the Keeper Commander CLI bridge. The tray agent handles sync, biometric unlock via Windows Hello, and offline vault access.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or better |
| RAM | 4 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling for scaling tests |
| Storage | 500 MB free | 1 GB free for offline vault cache and logs |
| Network | Outbound HTTPS 443 to keeper security endpoints | Persistent connection for real-time sync and push approvals |

## Key Features

* **Zero-Knowledge Vault** , decrypts records locally with AES-256 and syncs only ciphertext to Keeper's servers.
* **Browser Autofill** , injects credentials into Chromium and Gecko pages through the Keeper extension and native messaging host.
* **Passkey Support** , registers and authenticates FIDO2 passkeys via Windows Hello on supported sites.
* **TOTP Generation** , computes time-based one-time codes for records with stored seeds and copies them to clipboard on demand.
* **Team Sharing** , grants records and shared folders to users, roles, and managed companies with per-record permissions.
* **Offline Access** , caches the vault locally so records remain readable when the network is unavailable.
* **Audit Events** , reports login, share, and record-change events to the Keeper Admin Console.
* **Break-Glass Recovery** , supports account recovery and emergency access flows governed by admin policy.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Keeper\Keeper Desktop\vault.db` | Encrypted local vault cache used for offline mode |
| `%LOCALAPPDATA%\Keeper\Keeper Desktop\logs` | Client log files, rotated daily |
| `%APPDATA%\Keeper\Keeper Desktop\config.json` | Per-user client settings including autofill and unlock options |
| `%PROGRAMDATA%\Keeper\Keeper Desktop\policy.json` | Machine-wide policy pushed from the Admin Console |
| `%PROGRAMDATA%\Keeper\KeeperFill\host-manifest.json` | Native messaging host manifest consumed by browsers |
| `%LOCALAPPDATA%\Keeper\Commander\config.json` | Keeper Commander CLI profile and device token store |

| Setting | Default | Notes |
|---------|---------|-------|
| Unlock method | Master password | Can switch to Windows Hello biometric unlock after enrollment |
| Autofill hotkey | Ctrl+Shift+K | Global hotkey to open Keeper Fill overlay |
| Auto-lock timeout | 15 minutes | Configurable from 1 minute to never, subject to policy |
| Auto-start with Windows | Off | Enabled per-user or forced via machine policy |
| Update channel | Stable | Can opt into beta channel for early builds |
| Clipboard clear timeout | 30 seconds | Clears copied passwords and TOTP codes |
| Log level | Info | Raise to Debug for support diagnostics |

## Mode Comparison

| Mode | Sync latency | Offline support | Autofill scope | Best for |
|------|--------------|-----------------|----------------|----------|
| Desktop client | Under 1 second via push | Yes, full vault cache | Browser and native apps | Daily credential use with biometric unlock |
| Browser extension only | 2 to 5 seconds | Partial, extension cache | Browser pages only | Shared workstations and kiosks |
| Keeper Commander CLI | On demand per command | Depends on cached records | None | Automation, bulk rotation, reporting |
| Keeper Web Vault | 2 to 5 seconds | No | Browser pages only | Admin console work and access reviews |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open Keeper Fill overlay | Ctrl+Shift+K |
| Lock the vault immediately | Ctrl+Shift+L |
| Search vault records | Ctrl+F |
| Copy password of selected record | Ctrl+C |
| Copy username of selected record | Ctrl+Shift+C |
| Copy TOTP code of selected record | Ctrl+Shift+T |
| Create new record | Ctrl+N |
| Toggle password visibility | Ctrl+H |
| Open Keeper Commander console | Ctrl+Shift+R |
| Clear clipboard after copy | Ctrl+Shift+X |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--email` | email address | Login identity for Commander session |
| `--password` | string or env var | Master password input for non-interactive runs |
| `--config` | path | Use a non-default Commander config.json |
| `--format` | `json`, `csv`, `table` | Output encoding for record and report commands |
| `--batch` | script file | Execute a Commander batch script |
| `--dry-run` | none | Preview record changes without writing |
| `--log-level` | `debug`, `info`, `warn` | Verbosity for Commander logging |
| `--no-cache` | none | Force fresh fetch instead of local cache |

```bash
keeper --email admin@example.com --format json ls --folder "Team Shared"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Authentication failure |
| 2 | Command argument error |
| 3 | Network or sync error |
| 4 | Policy denial or access denied |

## Troubleshooting

### Autofill Does Not Trigger in Chrome or Edge

Keeper Fill overlay opens but no credentials are injected into the page. This usually indicates the native messaging host manifest is missing or the extension has lost host permissions.

1. Verify `%PROGRAMDATA%\Keeper\KeeperFill\host-manifest.json` exists and points to the current KeeperFill executable.
2. Re-run the Keeper browser extension installer from the tray menu so the host manifest is re-registered.
3. In the extension settings, enable "Fill on page load" and reload the affected tab.
4. Restart the browser process entirely, not just the tab, so the extension host reconnects.
5. Test with a known login page and confirm autofill fires before escalating to support logs.

### Windows Hello Unlock Fails After Password Change

Biometric prompt rejects the user with "sign-in failed" even though the master password works. This happens when the Hello credential is bound to a stale device token.

1. Lock the vault with Ctrl+Shift+L, then unlock with the master password.
2. Open Vault Settings, unlock options, and disable Windows Hello unlock.
3. Re-enroll Windows Hello with the current Windows account credential.
4. Re-enable Windows Hello unlock inside Keeper and confirm the prompt succeeds.
5. If the token remains invalid, sign out of the desktop client and sign in again to refresh the device token.

### Sync Stalls or Records Appear Missing

Records created on another device do not appear, and the tray icon shows a sync warning. This typically reflects a blocked endpoint or a corrupted local cache.

1. Check outbound HTTPS 443 to Keeper endpoints from the affected workstation.
2. Review the latest file in `%LOCALAPPDATA%\Keeper\Keeper Desktop\logs` for sync errors.
3. Run "Sync now" from the tray menu and confirm the icon returns to idle.
4. Force a fresh sync by renaming `vault.db` and re-authenticating; the vault rebuilds from the cloud.
5. Confirm the record was not deleted or moved by another team member in the Admin Console.

### Keeper Commander Batch Script Fails Under Task Scheduler

Scheduled Commander jobs exit with code 1 or 3 without writing output. Task Scheduler sessions lack the interactive credential context Commander expects.

1. Store credentials in an environment variable and pass with `--password` rather than interactive prompts.
2. Point `--config` at a dedicated service account config.json with a pre-approved device token.
3. Run the task as the same Windows account that enrolled the device token.
4. Capture `--log-level debug` output to a file to confirm where the run stops.
5. Verify the exit code against the table above before retrying.

## FAQ

### Can Keeper Security Business autofill credentials into native Windows applications?

Yes for supported applications through the Keeper Fill accessibility hook, which detects login dialogs in common desktop apps such as remote access clients and database tools. Coverage varies by application UI framework, and applications using custom-rendered login controls may need manual clipboard paste instead.

### How are shared folders permissioned across roles?

Shared folder access is granted per user or per role, with read-only, edit, share, and manage permissions. Admins can enforce role-based defaults from the Admin Console, and record-level overrides are logged to audit events. Client-side policy files under `%PROGRAMDATA%\Keeper\Keeper Desktop\policy.json` enforce these restrictions.

### Does the offline vault cache expose records if a workstation is stolen?

The offline cache is encrypted at rest and unlocked only by the master password or a bound Windows Hello credential. Admins can revoke a device and force cache expiration through device approvals, and auto-lock timeouts limit how long an unlocked cache remains usable after the session goes idle.

## Notes

Keeper, Keeper Security, Keeper Security Business, and Keeper Commander are trademarks of Keeper Security, Inc. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Feature availability and defaults may change by release; confirm behavior against your organization's Admin Console policy and current release notes.
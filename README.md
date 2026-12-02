<h1 align="center">Hwid Spoofer - Hardware Identifier Masking Utility on Windows 10/11</h1>

<p align="center"><i>A Windows utility that rewrites hardware identifiers exposed by disk serials, network adapters, SMBIOS tables, and registry keys. It runs as a local service with a tray control panel and records each change in a restorable snapshot. Target use is privacy testing and anti-cheat research on Windows 10 and Windows 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Hwid Spoofer on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://core-merge-star1987.github.io/hwid-spoofer-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Hwid Spoofer is a Windows application that changes the hardware identifiers a machine reports to software running on it. The build ships a kernel-mode filter driver for disk and volume serials, a user-mode network service that cycles MAC addresses, a command-line SMBIOS writer that edits the system firmware tables Windows exposes to programs, and a registry scanner that clears identifier keys under the machine and user hives. Every change is written to a snapshot file before it is applied.

The utility sits between the Windows kernel and the applications that query hardware data. Storage serials pass through the filter driver, network identifiers pass through the NDIS stack, and firmware strings pass through the SMBIOS provider. The user decides which identifiers to change, when to apply them, and whether to restore a prior snapshot. The product pre-configures driver installation, service startup order, and snapshot format so those steps do not need manual setup.

## Capabilities

* Installs a kernel-mode filter driver that intercepts IOCTL_STORAGE_QUERY_PROPERTY calls and returns replacement disk and volume serial numbers.
* Cycles the MAC address of selected network adapters through the NDIS miniport interface and restarts the adapter to apply the new value.
* Writes replacement strings into the SMBIOS Type 1, Type 2, and Type 3 tables through the Windows firmware table provider.
* Enumerates registry keys under HKLM\SYSTEM and HKCU that hold machine GUIDs and clears or replaces the values.
* Exposes a tray menu with per-category toggles, a snapshot restore entry, and a log viewer.
* Records every applied change with its original value into a timestamped snapshot file under %PROGRAMDATA%.
* Provides a command-line switch set for scripting spoof and restore operations without the tray UI.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | 2 cores, 1.6 GHz | 4 cores, 2.4 GHz |
| RAM | 4 GB | 8 GB |
| Network | Any NDIS 6.30 adapter | Intel or Realtek Gigabit adapter |
| Storage | 200 MB free | 1 GB free for snapshots |
| Firmware | UEFI or Legacy BIOS | UEFI with SMBIOS 3.0 tables |

## Mode Comparison

| Mode | Applies to | Changes per run | Snapshot size | Reboot needed | When to pick |
|---|---|---|---|---|---|
| Disk only | Volume serials, disk serials | 2 to 8 values | Under 1 MB | No | Testing software that reads storage identifiers only |
| Network only | MAC addresses on chosen adapters | 1 to 4 values | Under 1 MB | Adapter restart | Testing network-layer fingerprinting |
| Firmware | SMBIOS Type 1, 2, 3 strings | 3 to 6 values | 2 to 4 MB | Yes | Testing firmware string collection |
| Registry | Machine GUID and volume cache keys | 10 to 40 keys | 1 to 3 MB | Sometimes | Testing registry-based identifier lookups |
| Full | All categories at once | 20 to 60 values | 4 to 8 MB | Yes | Running a complete spoof cycle before a test session |

Pick the narrowest mode that covers the identifiers under test, since each additional category raises the number of values written and the chance a single restore step fails. Full mode is the shortest path to a clean baseline but needs a reboot before results are visible.

## Configuration Reference

Config, snapshots, and logs live in these paths.

| Path | Purpose |
|---|---|
| %PROGRAMDATA%\HwidSpoofer\config.json | Driver settings, adapter list, and category toggles |
| %PROGRAMDATA%\HwidSpoofer\snapshots\ | Timestamped restore snapshots written before each apply |
| %PROGRAMDATA%\HwidSpoofer\logs\spoof.log | Per-run change log with original and replacement values |
| %LOCALAPPDATA%\HwidSpoofer\cache\ | Cached adapter enumeration and SMBIOS dump |
| %APPDATA%\HwidSpoofer\prefs.ini | Tray UI state, window position, and last selected mode |
| %PROGRAMDATA%\HwidSpoofer\plugins\ | Optional scripts loaded at startup for custom identifier handlers |

## Everyday Usage

* Open the tray icon, choose a mode from the menu, and press Apply to run the selected spoof categories.
* Select individual network adapters in the Adapters tab before starting a network-only cycle.
* Pick a snapshot from the Restore submenu to roll back the last applied set of changes.
* Run `HwidSpoofer.exe /spoof /mode:full /quiet` from an elevated command prompt to script a full cycle without the UI.

## FAQ

### Does the disk filter driver stay loaded after I restore a snapshot?
No. Restoring a snapshot removes the filter driver attachment and unloads the driver unless another mode still references it. The driver is reinstalled on the next disk or full mode run.

### Can I spoof only one adapter while leaving the others untouched?
Yes. The Adapters tab lists each NDIS miniport separately, and network-only mode writes new MAC addresses only to adapters you select. Unselected adapters keep their current hardware addresses.

### What happens to the SMBIOS changes after a Windows feature update?
Feature updates can re-enumerate firmware tables and drop SMBIOS overrides. Rerun firmware mode after the update finishes, and check the log for any strings that reverted to their original values.

### Is there a size limit on the plugins directory scripts?
Scripts under %PROGRAMDATA%\HwidSpoofer\plugins\ are capped at 256 KB each, and only the first 16 files loaded alphabetically run at startup. Larger scripts are skipped and noted in spoof.log.

## Notes

Hwid Spoofer is an independent utility and is not affiliated with Microsoft, any hardware vendor, or any anti-cheat provider. Windows, SMBIOS, and NDIS are referenced for compatibility description only. Vendor names and product names remain the property of their respective owners.
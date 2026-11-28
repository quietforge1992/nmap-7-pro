<h1 align="center">Nmap 7 Pro - Network Discovery and Security Auditing Suite on Windows 10/11</h1>

<p align="center"><i>Nmap 7 Pro is the commercial Windows build of the Nmap Security Scanner, combining the nmap, ncat, nping and zenmap binaries with the Npcap capture driver and a guided installer. This page documents requirements, configuration paths, modes, shortcuts, CLI flags and known Windows failure modes for administrators, SOC analysts and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-dc2626?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Nmap 7 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://quietforge1992.github.io/nmap-7-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#scan-mode-comparison">Scan Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Nmap 7 Pro packages the Nmap 7.9x engine with the Zenmap GUI, Ncat, Nping and the Npcap loopback-capable capture driver into a signed Windows installer. It is aimed at people who need repeatable host discovery and service inventory output, not a one-off ping sweep.

### What It Does

Resolves live hosts on IPv4 and IPv6 ranges, fingerprints open TCP/UDP ports against the bundled `nmap-service-probes` database, maps versions and OS families, and runs NSE scripts for audit checks. Results export to XML, grepable text, JSON-style output and HTML reports suitable for attaching to a ticket.

### Who It Is For

Network and security administrators validating firewall rules and change windows, penetration testers scoping an engagement, and helpdesk engineers confirming whether a service is actually listening before escalating. Zenmap is the entry path; `nmap.exe` is where serious runs happen.

### What Ships in the Build

The installer deploys `nmap.exe`, `ncat.exe`, `nping.exe`, `zenmap.exe`, the `nmap-service-probes` and `nmap-os-db` data files, the NSE script library under `scripts\`, and the Npcap driver with WinPcap API compatibility. License and version metadata are pinned in `nmap-service-probes` headers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (x64) | Windows 11 22H2 or later |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core or better |
| RAM | 2 GB | 4 GB for `/24` scans, 8 GB for `/16` |
| Display | 1024x768, 100% scaling | 1920x1080, 125% scaling for Zenmap topology |
| Storage | 120 MB for program files | 2 GB free for XML output and NSE script logs |
| Network driver | Npcap 1.7x with raw socket access | Npcap with WinPcap API compat and loopback capture enabled |

## Key Features

* **Host Discovery** , sends ICMP echo, TCP SYN to 443/80, and ARP requests to classify hosts as up before port scanning begins.
* **Service Fingerprinting** , matches banners and probe responses against `nmap-service-probes` to return product and version strings.
* **NSE Scripting** , runs Lua scripts from the `scripts\` directory for SMB, TLS, HTTP and database audit checks.
* **Ncat Transfer and Relay** , establishes TCP/UDP relays, file transfers and encrypted channels via `--ssl` and `--exec`.
* **Nping Packet Crafting** , builds custom ICMP, TCP, UDP and ARP probes with per-packet TTL and payload control.
* **Zenmap Saved Profiles** , stores scan profiles with target lists and exports comparison diffs between two scan runs.
* **Structured Output** , writes XML (`-oX`), grepable (`-oG`) and normal (`-oN`) reports in one invocation.
* **Npcap Driver Integration** , exposes raw packet capture with loopback support so ARP and OS detection work on local segments.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Zenmap\zenmap.conf` | Zenmap window state, recent targets, active profile and topology layout |
| `%APPDATA%\Zenmap\scan_profiles\` | User-defined Zenmap profile XML files |
| `%PROGRAMDATA%\Nmap\` | Shared data written by elevated scans, including the updater cache |
| `C:\Program Files (x86)\Nmap\` | Default install root for binaries, NSE scripts and `nmap-service-probes` |
| `C:\Program Files (x86)\Nmap\scripts\` | NSE script library resolved by `--script` and `--script-help` |
| `C:\Windows\System32\Npcap\` | Npcap driver files and the `wpcap.dll` compatibility shim |

| Setting | Default | Notes |
|---|---|---|
| Zenmap profile on launch | `Intense scan` | Change under Profile > Edit Selected Profile |
| Nmap data update check | Enabled, weekly | Toggle in Zenmap Options > Updater |
| Npcap loopback capture | Disabled at install | Re-run the Npcap installer and tick the loopback option |
| `--min-rate` floor | 0 (unlimited) | Set in the profile Command field to throttle large sweeps |
| `--max-retries` | 10 | Lower to 2 to 3 on lossy links to shorten runtime |
| Output directory | `%USERPROFILE%\Desktop` | Override with `-oX`, `-oN`, `-oG` absolute paths |
| Verbosity level | `-v` off | Raise with `-vv` for per-port tracing in scan logs |

## Scan Mode Comparison

| Mode | Flag | Typical Wall Time (/24) | Packet Load | Best For |
|---|---|---|---|---|
| Ping Scan | `-sn` | 3 to 8 s | Low, ICMP plus TCP 443 | Inventorying live hosts before a deeper run |
| TCP SYN Scan | `-sS` | 20 to 45 s | Moderate, half-open | Fast port enumeration when raw sockets are available |
| TCP Connect Scan | `-sT` | 45 to 120 s | High, full handshakes | Environments where Npcap raw access is blocked |
| UDP Top Ports | `-sU --top-ports 100` | 60 to 180 s | High, ICMP unreachable replies | Verifying DNS, NTP, SNMP and DHCP exposure |
| Aggressive + NSE | `-A -T4` | 90 to 300 s | High | Combined OS, version and script fingerprinting in one pass |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Run scan in Zenmap | `Ctrl+R` |
| New scan tab | `Ctrl+T` |
| Close active scan tab | `Ctrl+W` |
| Save current scan output | `Ctrl+S` |
| Open a saved XML scan | `Ctrl+O` |
| Copy selected target line | `Ctrl+C` |
| Paste host or CIDR into target field | `Ctrl+V` |
| Open Nmap command-line console | `Ctrl+N` |
| Zoom in on topology view | `Ctrl+=` |
| Reset topology zoom | `Ctrl+0` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `-sS` | none | TCP SYN scan, requires Npcap raw socket access |
| `-sV` | `--version-intensity 0-9` | Service version detection with adjustable probe depth |
| `-p` | port list or range, e.g. `22,80,443` or `1-1024` | Restricts the scanned port set |
| `-Pn` | none | Skips host discovery and treats targets as up |
| `-oX` | output file path | Writes machine-readable XML to the given file |
| `--script` | script name, category or `safe` | Runs matching NSE scripts from `scripts\` |
| `-T` | `0` to `5` | Timing template controlling parallelism and timeouts |
| `--reason` | none | Annotates each port state with the detection reason |

```bash
nmap.exe -sS -sV -T4 -p 22,80,443 --script http-title,ssl-enum-ciphers -oX C:\scans\web-safe.xml 10.0.10.0/24
```

| Exit Code | Meaning |
|---|---|
| `0` | Scan completed with no runtime errors |
| `1` | Invalid command-line argument or unknown scan type |
| `2` | Npcap or raw socket access denied, elevated privileges required |
| `3` | One or more targets could not be resolved |

## Troubleshooting

### Npcap install fails with a driver signing warning

The installer aborts at the Npcap stage and reports the driver package cannot be validated.
1. Uninstall any existing WinPcap 4.x installation from Programs and Features.
2. Re-run the Nmap installer as Administrator and confirm the Npcap prompt appears.
3. In the Npcap dialog, enable WinPcap API compatibility and loopback capture.
4. Reboot before running the first scan, since the driver loads at startup.
5. Verify with `nmap.exe --version` that the build string lists Npcap as the capture library.

### `-sS` scans return "requires root" or "privileged" on Windows

SYN scans silently downgrade or refuse when the process lacks raw socket access.
1. Right-click `nmap.exe` or `zenmap.exe` and choose Run as administrator.
2. Confirm User Account Control offered the elevation prompt and you accepted it.
3. Check that Npcap is not disabled in Device Manager under Network adapters.
4. If policy blocks elevation, fall back to `-sT` for connect-style port scans.

### Scans of the local subnet show every host as down or filtered

ARP discovery fails on a segment where the Windows Firewall profile is set to Public.
1. Switch the active network adapter profile to Private under Settings > Network.
2. Add an inbound allow rule for the Nmap binary under Windows Defender Firewall.
3. Use `-PR` to force ARP-based discovery on the local link.
4. Confirm Npcap loopback capture was enabled at install, otherwise localhost scans return filtered.

### Zenmap crashes after a large `/16` scan or a long NSE run

The GUI exhausts memory when rendering thousands of hosts into the topology view.
1. Run the scan from `nmap.exe` directly and open the saved XML only for inspection.
2. Use `-oX` to redirect output to disk and avoid streaming into Zenmap.
3. Limit NSE with `--script-timeout 60` so a hung script cannot stall the run.
4. Reduce concurrency with `--max-hostgroup 32` before re-running.

## FAQ

### Can Nmap 7 Pro run portable from a USB drive without installing Npcap?

No. Npcap requires a signed driver installation with administrator rights, so a portable folder works only for connect-style scans (`-sT`, `-sV` without raw probes). To get SYN scans, ARP discovery and OS detection on a borrowed machine, run the installer, then reboot before scanning.

### How do I keep the NSE script and service probe databases current?

The bundled updater fetches `nmap-service-probes` and the `scripts\` tree on a schedule. Run an elevated `nmap-update.exe` manually, or trigger it from Zenmap Options > Updater. Scripts written locally under `%APPDATA%\Zenmap\` are not overwritten by the updater.

### Does Nmap 7 Pro conflict with Wireshark on the same machine?

Both rely on Npcap, so the same driver serves both applications as long as Npcap was installed with WinPcap API compatibility checked. If Wireshark was installed first with a bundled Npcap, the Nmap installer detects it and offers to reuse it, decline the reinstall and keep the existing driver version.

## Notes

Nmap, Ncat, Nping and Zenmap are trademarks of the Nmap Project. Npcap is maintained by the Nmap Project under an MIT-style license, and Windows is a trademark of Microsoft Corporation. Refer to the upstream project documentation for authoritative data-file and license terms.
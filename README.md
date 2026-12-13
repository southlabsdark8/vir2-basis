<h1 align="center">Vir2 Basis - Configuration Baseline Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7e57c2?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Vir2 Basis - endpoint configuration, baseline drift, Windows build standards, IT fleet settings</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vir2 Basis on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>
​
<p align="center">
  <a href="https://southlabsdark8.github.io/vir2-basis/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds
​
* Vir2 Basis is a Windows baseline manager that keeps one shared config across every endpoint build.
* On day one you capture a golden machine's settings and publish them as a baseline.
* Press Apply and each target machine reports compliant or drifted within seconds.

## First 3 clicks

1. Click **New Baseline** on the toolbar and name it after your build ring.
2. Click **Capture** and pick the reference machine or a saved `.v2b` snapshot file.
3. Click **Apply to Group**, select your test OU, then press **Go** to push and verify.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New baseline |
| Ctrl+O | Open baseline file |
| Ctrl+S | Save baseline |
| Ctrl+Shift+C | Capture from reference machine |
| Ctrl+Shift+A | Apply baseline to group |
| F5 | Refresh compliance status |
| F9 | Run drift comparison |
| Ctrl+D | Duplicate selected baseline |
| Ctrl+E | Export baseline report |
| Ctrl+, | Open settings |

## Next steps

* **Schedule drift scans** - Set a recurring scan so endpoints are checked nightly.
* **Split baselines by ring** - Create separate baselines for pilot, broad, and locked-down rings.
* **Review the diff viewer** - Learn how to read the per-setting change list before approvals.

## FAQ
​
### Can I apply a baseline to machines that are offline?

Offline endpoints are queued and picked up at next check-in, so you can push to a group without waiting for every machine to be online.

### What happens if an endpoint has a local change after a baseline is applied?

The next drift scan flags the deviation against its baseline and lists it in the compliance view until it is reverted or explicitly approved.

### Can two baselines target the same machine?

Yes, but resolution follows assignment order: the last applied baseline wins, and conflicts appear in the diff viewer for review.

## Notes

Vir2 Basis is a commercial product of Vir2 Software. Windows is a trademark of Microsoft Corporation. Feature names and shortcut assignments may differ between product versions; consult your vendor documentation for the release you run.

<!-- m:624455d830 -->


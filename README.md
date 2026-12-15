<h1 align="center">Vienna Symphonic Library Bbo Prometheus - Orchestral Brass and Woodwind Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Vienna Symphonic Library Bbo Prometheus - orchestral brass library, woodwind sections, film scoring VST, game score instruments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vienna Symphonic Library Bbo Prometheus on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup and Launch</h2>

<p align="center">
  <a href="https://syncdebugsmall72.github.io/vienna-symphonic-library-bbo-prometheus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-articulation round-robin reset controls to the Synchron Player articulation pane, reachable from the Settings menu.
* Fixed a release-tail truncation bug affecting sustained horn patches when a project sample rate changed from 48 kHz to 96 kHz mid-session.
* Improved disk streaming for the Bb trumpet and tenor trombone legato patches, reducing first-note latency on cold project loads.
* Removed the legacy 32-bit VST2 wrapper from the installer; only VST3 and AAX builds are deployed now.
* Updated the bundled Synchron Player to version 2.9.4, which adds a compact mixer view for single-instrument instances.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.3.1 | 2026-03-18 | Round-robin reset controls, release-tail fix, VST3 and AAX only |
| 2026.2.0 | 2026-02-04 | Disk streaming rework, compact mixer view, installer cleanup |
| 2025.12.2 | 2025-12-09 | Legato crossfade curve tuning, flute ensemble balance pass |
| 2025.11.0 | 2025-11-21 | New woodwind articulation slots, project recall fix, player bump |
| 2025.10.1 | 2025-10-02 | Sample library re-index, mixer preset import, crash fix on close |

## Core features
​
* Layers separate brass and woodwind sections with independent articulation sets, velocity layers, and microphone mixes.
* Runs as VST3 and AAX inside DAWs and scoring hosts, with no standalone executable required.
* Stores articulations, round-robin state, and mixer settings inside each patch slot for full project recall.
* Streams samples from disk with a configurable preload buffer for large orchestral templates.
* Exposes per-section stereo width, reverb send, and microphone position controls in the Synchron Player mixer.
* Supports MIDI CC mapping for dynamics, expression, and vibrato depth on every loaded instrument.
* Ships with articulation presets for short, long, legato, and dynamic playing styles across each section.

## Migration from previous versions

Version 2026.3 moves the articulation and mixer preset storage from the old per-user folder to the shared Vienna Synchron Player settings directory, and it drops the 32-bit VST2 wrapper entirely. Any host project that referenced the VST2 build will load the VST3 version after the upgrade, so check your plug-in slots before reopening an old template. Existing sample pools and license activations carry over unchanged.

Back up your project templates and export any custom mixer presets from the Synchron Player before running the installer. After the update, reimport those presets from the Mixer menu, then open each template and confirm that the VST3 instance replaced the old plug-in slot. The installer keeps the previous sample library in place, so no redownload is needed.
​
## FAQ

### Does the Synchron Player need to be updated separately from the library?

No. The 2026.3 installer bundles Synchron Player 2.9.4 and installs it in the same pass, so the library and player always match after an upgrade.

### Can I keep the older VST2 build alongside the new VST3 build?

The 2026.3 installer removes the VST2 wrapper. If an older host still requires it, keep the prior library version installed on a separate drive until that host is updated.

### Where are my custom mixer presets stored after the update?

They move to the shared Vienna Synchron Player settings folder under ProgramData. Export them from the Mixer menu before upgrading and reimport them afterward.

### Do the woodwind sections load faster with the new disk streaming?

Yes. First-note latency on cold project loads drops noticeably for the legato patches, and the preload buffer size is now adjustable per instrument slot.

## Notes
​
Vienna Symphonic Library, Bbo Prometheus, and Synchron Player are trademarks of Vienna Symphonic Library GmbH. Windows is a trademark of Microsoft Corporation. This page describes the software as distributed by its vendor; feature availability and licensing terms are set by Vienna Symphonic Library.

<!-- m:317fcf9f7a -->


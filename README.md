<h1 align="center">Voicechanger - Real-Time Voice Transformation Software for Windows 10/11</h1>

<p align="center"><i>Voicechanger is a Windows application that modifies microphone audio in real time before it reaches chat or streaming software. It applies pitch shifting, preset effects, and input routing on the local audio stack. The build targets Windows 10 and Windows 11 desktops.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Voicechanger on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://carlrocha.github.io/voicechanger-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Voicechanger captures audio from a selected input device, applies pitch and effect processing, and presents the result as a virtual microphone that other applications select as their recording source. The Windows build runs the processing graph locally, exposes presets through a tray menu, and records processed or raw streams to disk. It does not require a remote service to transform audio.

The application installs a virtual audio driver that registers a playback and recording endpoint with the Windows audio subsystem, so chat clients, browsers, and capture tools pick it up through the standard device enumeration API. Voicechanger pre-configures the driver pairing and the default sample format; the user selects the physical microphone, the target output and input endpoints, the effect preset, and whether to record. Driver signing and endpoint registration are handled by the installer, while device selection and routing stay with the user.

## Capabilities

* Registers a virtual microphone endpoint through a signed audio driver so other applications list it under Sound settings.
* Applies live pitch shifting with a configurable semitone range and formant adjustment during capture.
* Loads effect presets from the tray menu and switches the active preset without restarting the audio stream.
* Routes a physical microphone through the processing graph and exposes both processed and pass-through endpoints.
* Records processed or unprocessed audio to WAV or OGG files in a chosen output folder.
* Provides a level meter and input gain control in the main window for the selected capture device.
* Starts with Windows through a startup entry that can be toggled from the tray menu.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 1809 (x64) | Windows 11 22H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or higher |
| RAM | 4 GB | 8 GB |
| Audio | Any WDM input device | Low-latency ASIO-capable interface |
| Storage | 200 MB free | 500 MB free for recordings and cache |
| Latency target | 40 ms buffer | 10 ms buffer with exclusive-mode device |

## Mode Comparison

| Mode | Processing path | Typical latency | CPU load | Recording | Best for |
| --- | --- | --- | --- | --- | --- |
| Pass-through | Physical mic to virtual mic, no effect | 5 ms | Under 2% | Optional | Checking driver routing before enabling effects |
| Pitch shift | Real-time pitch and formant stage | 12 ms | 6 to 10% | Optional | Voice chat and role-play with altered pitch |
| Preset effects | Pitch plus selected effect chain | 18 ms | 10 to 18% | Optional | Streamers who want a consistent character voice |
| Record only | Capture stage to file, no virtual output | 8 ms | 3 to 5% | Always on | Archiving raw microphone input for later editing |

Pick pass-through to verify routing, pitch shift or preset effects for live chat, and record only when the transformed voice does not need to reach another application.

## Configuration Reference

Settings, logs, and recordings are stored under the user profile and shared program data directories.

| Path | Purpose |
| --- | --- |
| `%APPDATA%\Voicechanger\config.json` | Active device, preset, and routing settings |
| `%LOCALAPPDATA%\Voicechanger\Cache\` | Cached preset assets and impulse responses |
| `%LOCALAPPDATA%\Voicechanger\Logs\` | Driver and processing graph logs |
| `%APPDATA%\Voicechanger\Presets\` | User-created and imported effect presets |
| `%PROGRAMDATA%\Voicechanger\Driver\` | Virtual audio driver installation files |
| `%USERPROFILE%\Music\Voicechanger\` | Default recording output folder |

## Everyday Usage

* Open the tray icon, choose Input Device, and select the physical microphone you want processed.
* Pick a preset from the Presets submenu to load pitch and effect settings into the live stream.
* Set the virtual microphone as the input in Discord, OBS, or the target chat client under its audio settings.
* Press Record in the main window to write the processed stream to the configured output folder.

## FAQ

### Does Voicechanger keep working when the main window is closed?

Yes. The processing graph runs in a background service, and the tray icon remains available for preset changes and recording control after the window is closed.

### Can I send unprocessed audio to one application and processed audio to another?

The virtual driver exposes a single processed endpoint. To keep an unprocessed path, select the physical microphone directly in the application that needs raw input and route the virtual microphone to the application that needs the effect.

### Why does another application not list the virtual microphone?

The endpoint appears only after the audio driver service is running. Restart the Voicechanger service from the tray menu and refresh the device list in the target application.

### What happens to recordings when the buffer setting is lowered?

Lower buffer values reduce latency but increase the chance of dropouts on slower CPUs. Recordings inherit the active buffer, so a buffer that causes live glitches will also produce gaps in the recorded file.

## Notes

Voicechanger is a product name used by its respective publisher. Windows, ASIO, Discord, and OBS are trademarks of their owners. This page describes the Windows build only and does not cover versions for other platforms.
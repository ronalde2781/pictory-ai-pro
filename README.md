<h1 align="center">Pictory AI Pro - AI Video Repurposing &amp; Caption Suite on Windows 10/11</h1>

<p align="center"><i>Pictory AI Pro converts long recordings and text scripts into short branded clips with auto captions and synthesized voiceover. This page documents requirements, configuration paths, CLI flags, shortcuts, and fixes for editors, social teams, and presentation builders running the desktop build on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Pictory AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ronalde2781.github.io/pictory-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Pictory AI Pro is a desktop pipeline that ingests long-form video or a plain text script and emits short, branded clips with burned-in captions and an optional synthetic voice track. The sections below cover what the build ships, how to configure it, and how to drive it from the CLI.

### What It Does

Transcribes source audio, detects highlight segments by scene and transcript density, and renders vertical or square clips against a brand template. Text-script mode pairs each paragraph with stock footage and TTS narration before export.

### Who It Is For

Social media producers cutting long interviews into shorts, course authors turning scripts into narrated explainers, and presentation teams who need captioned clips without opening a full NLE. The CLI and settings tables target power users who automate batches.

### What Ships in the Build

The installer deploys the main editor executable, a headless render helper (`pictory-cli.exe`), the caption and TTS model pack, and a template library. Model packs download on first launch unless the offline bundle is selected during setup.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core Intel i5 8th gen / Ryzen 5 2600 | 8-core i7 12th gen / Ryzen 7 5800X |
| RAM | 8 GB | 16 GB (32 GB for 4K sources) |
| GPU / Display | DirectX 11 GPU, 1920x1080 | DirectX 12 GPU with 4 GB VRAM, 2560x1440 |
| Storage | 8 GB free (app only) | 40 GB free SSD for cache and exports |
| Caption / TTS models | Cloud transcription endpoint | Local model pack plus GPU acceleration |

## Key Features

* **Transcript-Based Clip Detection** , scans the transcript and scores segments by keyword density to propose short candidates.
* **Auto Captions** , burns styled, word-timed subtitles with template-controlled fonts, colors, and safe margins.
* **Script-to-Video** , matches each script paragraph to stock footage and renders a narrated sequence.
* **Synthetic Voiceover** , generates TTS narration and time-aligns it to the scene timeline.
* **Brand Templates** , applies logos, lower thirds, and intro/outro stings across a clip batch.
* **Batch Export** , renders multiple aspect ratios and caption variants from one source in a single queue.
* **Headless CLI Render** , drives the same render pipeline from `pictory-cli.exe` for scheduled jobs.
* **Project Relink** , remaps missing source media by hash so moved footage does not break a project.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\PictoryAIPro\cache\` | Transcription cache, thumbnail index, and render scratch files |
| `%APPDATA%\PictoryAIPro\settings.json` | User preferences: theme, default export preset, update channel |
| `%APPDATA%\PictoryAIPro\keybinds.json` | Custom keyboard shortcut map |
| `%APPDATA%\PictoryAIPro\logs\` | Rotating application and render logs |
| `%PROGRAMDATA%\PictoryAIPro\templates\` | Machine-wide brand templates shared by all users |
| `%PROGRAMDATA%\PictoryAIPro\models\` | Local caption and TTS model packs |

| Setting | Default | Notes |
|---|---|---|
| Export preset | `Shorts-1080x1920` | Sets aspect ratio and bitrate for new projects |
| Caption style | `Bold-Bottom` | Template applied to burned-in subtitles |
| Voiceover engine | `Cloud-TTS` | Switch to `Local-TTS` for offline rendering |
| Update channel | `stable` | Options: `stable`, `beta` |
| Log level | `info` | Raise to `debug` when filing render bugs |
| Hardware acceleration | `on` | Disable if renders crash on older GPUs |
| Telemetry | `off` | Opt-in usage reporting, off by default |

## Engine Comparison

| Render Engine | Max Resolution | Throughput (1 min source) | CPU Load | When to Pick |
|---|---|---|---|---|
| Local-CPU | 1080p | ~3.5x realtime | High | No GPU, small batches |
| Local-GPU | 4K | ~0.9x realtime | Low | Default for GPU-equipped machines |
| Cloud-Render | 4K | ~0.4x realtime (upload incl.) | Minimal | Large batches, weak local hardware |
| Local-TTS (audio) | n/a | ~12x realtime | Medium | Offline jobs, no cloud dependency |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| New project | `Ctrl+N` |
| Import media or script | `Ctrl+I` |
| Start transcription | `Ctrl+T` |
| Generate clip suggestions | `Ctrl+G` |
| Toggle caption overlay | `Ctrl+Shift+C` |
| Add voiceover track | `Ctrl+Shift+V` |
| Queue export | `Ctrl+E` |
| Open render queue | `Ctrl+Shift+Q` |
| Toggle timeline zoom | `Ctrl+Scroll` |
| Send to system tray | `Ctrl+Shift+M` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--input` | `path` | Source video or `.txt` script to process |
| `--preset` | `name` | Export preset such as `Shorts-1080x1920` |
| `--captions` | `on\|off` | Enable or disable burned-in captions |
| `--voice` | `name` | Select TTS voice profile |
| `--engine` | `cpu\|gpu\|cloud` | Force a render backend |
| `--out` | `dir` | Output directory for rendered clips |
| `--template` | `name` | Brand template from the shared template library |
| `--quiet` | none | Suppress progress output for scheduled jobs |

```bash
pictory-cli.exe --input "C:\media\interview.mp4" --preset Shorts-1080x1920 --captions on --engine gpu --out "C:\exports\shorts"
```

| Exit Code | Meaning |
|---|---|
| `0` | Render completed successfully |
| `2` | Invalid flag or missing argument |
| `4` | Source media unreadable or unsupported codec |
| `8` | Transcription or TTS service unreachable |
| `16` | Render aborted, see log under `%APPDATA%` |

## Troubleshooting

### Captions Drift Out of Sync on Long Sources

Subtitle timing gradually slips when the source has variable frame rate or dropped audio frames.

1. Re-encode the source to constant frame rate before import.
2. In settings, set caption timing source to `audio` rather than `scene`.
3. Clear the transcription cache under `%LOCALAPPDATA%\PictoryAIPro\cache\`.
4. Re-run `Ctrl+T` and regenerate clips.

### Render Fails at 4K With GPU Engine

The export queue aborts mid-render with a GPU memory error on 4K sources.

1. Set `Hardware acceleration` to `off` to confirm the GPU is the cause.
2. Lower the export preset to 1080p, or switch engine to `cloud`.
3. Update the display driver to the vendor's current release.
4. If it persists, run with `--engine cpu` for the affected batch.

### Voiceover Track Is Silent in Export

The TTS clip plays in preview but is missing from the final file.

1. Verify `Voiceover engine` is not set to `None`.
2. Confirm the TTS model pack is present under `%PROGRAMDATA%\PictoryAIPro\models\`.
3. Check that the voiceover track is not muted in the export preset.
4. Re-queue the export with `--voice` explicitly set.

### Project Shows Missing Media After Move

Clips open with offline placeholders after the source folder is relocated.

1. Open the project and choose Relink Media.
2. Point the relink dialog at the new source folder.
3. Let hash matching remap files rather than matching by filename.
4. Save the project to persist the new paths.

## FAQ

### Can I render entirely offline without cloud services?

Yes. Set `Voiceover engine` to `Local-TTS`, install the local model pack, and force `--engine cpu` or `--engine gpu`. Cloud transcription and cloud rendering are then bypassed for the project.

### How do I apply one brand template across many clips?

Place the template in `%PROGRAMDATA%\PictoryAIPro\templates\`, then pass `--template <name>` to `pictory-cli.exe` or select it in the export preset. Batch queues apply it to every clip in the run.

### Does the CLI share settings with the desktop editor?

Yes. `pictory-cli.exe` reads `%APPDATA%\PictoryAIPro\settings.json`, so preset, caption style, and telemetry choices carry over. Flags on the command line override the stored values for that run.

## Notes

Pictory AI Pro is a commercial product of Pictory. Windows is a trademark of Microsoft Corporation. Paths, flags, and defaults reflect the current desktop build and may change between releases; confirm against the installed version's release notes.
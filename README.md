<h1 align="center">Ujam Virtual Guitarist Iron 2 - Real-Time Rhythm Guitar Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Ujam Virtual Guitarist Iron 2 - rhythm guitar plugin, MIDI guitar, amp simulation, session guitarist</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ujam Virtual Guitarist Iron 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open Install Guide</h2>

<p align="center">
  <a href="https://galina-jindal.github.io/ujam-virtual-guitarist-iron-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a MIDI Learn page in the Settings panel so amp drive, cabinet selection, and effect sends can be mapped to hardware controllers without leaving the plugin window.
* Improved voicing logic for palm-muted patterns so chord inversions now stay within the selected fretboard position instead of jumping to open strings.
* Fixed a crash that occurred when reloading a project after the sample library folder had been moved to a different drive letter.
* Reduced idle CPU usage by roughly 18 percent on multi-core systems by suspending the amp simulation stage when no MIDI notes are held.
* Removed the legacy VST2 installer option from the Windows package; VST3 and AAX are now the only installed formats.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | MIDI Learn page, palm-mute voicing fix, lower idle CPU |
| 2026.1 | 2026-01-14 | New cabinet IR set, tempo sync for delay, preset browser search |
| 2025.4 | 2025-11-19 | VST3 sidechain fix, hi-DPI scaling, faster library scan |
| 2025.3 | 2025-09-30 | Double-track mode, strum timing offset, Windows 11 24H2 fixes |
| 2025.2 | 2025-08-05 | Preset favorites, undo for pattern edits, installer cleanup |

## Core features

* Plays rhythm guitar parts in real time from incoming MIDI notes, with pattern selection driven by note length and velocity.
* Includes a built-in amp and cabinet section with selectable heads, speaker cabinets, and microphone positions.
* Ships with a pattern library organized by genre, tempo range, and playing technique such as palm mute, open strum, and power chords.
* Supports double-tracking with automatic left and right take variation for wide stereo rhythm parts.
* Exposes Drive, Tone, and Effects macros that can be automated from the host DAW alongside standard MIDI CC control.
* Runs as VST3 and AAX on Windows 10 and Windows 11, in both 64-bit host applications and standalone use.
* Stores user presets in a documented folder that can be backed up and copied between machines.

## Migration from previous versions

Version 2026.2 drops VST2 support, so projects that reference the VST2 build will show a missing plugin until the track is re-inserted as VST3. User presets written by 2025.x are read and converted automatically on first launch, but the old global settings file is no longer loaded, which means controller mappings and library paths must be set again once. The double-track and strum timing settings moved from the main panel into the Performance tab.

Before upgrading, copy the folder `Documents\UJAM\VirtualGuitaristIron2\Presets` to a backup location, then run the 2026.2 installer over the existing installation. After the first launch, open Settings, point the library path at your existing sample folder if it is not detected, and re-save any host projects that still reference the VST2 plugin so they load the VST3 version.

## FAQ

### Does Virtual Guitarist Iron 2 respond to MIDI from a keyboard or only from a guitar controller?
​
It responds to any MIDI note input, including a standard keyboard controller. Note pitch sets the chord root, velocity controls dynamics and articulation, and note length selects between short chugs and sustained strums.

### Can I use the amp and effects section on audio I already recorded?

No. The amp and cabinet stage processes the plugin's internal guitar engine only, so it cannot be inserted as an audio effect on an existing guitar track.

### How do I move my pattern edits to a second Windows machine?

Presets and pattern edits live in the user presets folder under Documents. Copy that folder to the same path on the second machine, then rescan presets from the browser's refresh button.
​
### Why does a project load with the wrong cabinet after upgrading?
​
Version 2026.1 renamed several cabinet entries to match the new IR set. Projects saved before that release fall back to the default cabinet for their amp head; re-select the intended cabinet and re-save the project.

## Notes

Ujam Virtual Guitarist Iron 2 is a product of UJAM Music Technology GmbH. Windows, VST, and AAX are trademarks of their respective owners. Feature availability and behavior may differ between host applications and plugin formats.

<!-- m:39202d205b -->


<p align="center">
  <img src="assets/readme/banner.png" alt="ViceWave — Your own radio stations" width="100%">
</p>

# ViceWave

**Your music. Your stations. Your Vice City.**

A custom radio mod for GTA VI that lets you bring your own music into the game's radio wheel. Create personal stations with unique names, artwork and playlists, plus optional commercial breaks — all managed through a simple in-game radio menu.

Formerly known as ViceRadio Enhanced Edition.

<p>
  <img src="https://img.shields.io/badge/version-2.1.2-ff789f?style=flat-square" alt="Version 2.1.2">
  <img src="https://img.shields.io/badge/loader-ViceHook-63dfd1?style=flat-square" alt="ViceHook">
  <img src="https://img.shields.io/badge/audio-MP3%20%7C%20M4A%20%7C%20FLAC-ffc486?style=flat-square" alt="MP3, M4A, FLAC">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-8d79c1?style=flat-square" alt="AGPL 3.0">
</p>

[Features](#features) · [Installation](#installation) · [Getting started](#getting-started) · [Commercial breaks](#commercial-breaks) · [Troubleshooting](#troubleshooting)

## Features

- **Custom radio stations:** add up to 100 stations without replacing the game's existing stations.
- **Native radio audio:** your music plays through the game's audio engine, including vehicle audio effects and the music volume setting.
- **Make it yours:** customise station names, logos and music folders.
- **Live radio:** stations continue playing in the background, even when you're tuned to something else.
- **Commercial breaks:** optionally play your own adverts between songs, with adjustable frequency.
- **Supported audio:** MP3, FLAC and M4A (AAC-LC and ALAC). No audio conversion required for supported files.
- **Consistent volume:** optional loudness normalisation automatically balances quieter and louder tracks.
- **Easy controls:** a redesigned radio manager with keyboard and controller navigation. Settings save automatically.

## Installation

### Requirements

- A compatible PC game build and **ViceHook** installed.
- **[ViceHook](https://github.com/0x000NULL/vicehook/releases/latest)** 0.3.2+.
- Local MP3, FLAC or supported M4A files.

> **Compatibility:** ViceWave uses game-build-specific integration. ViceHook 0.3.2 is the original minimum API requirement, not a guarantee of compatibility with every newer game or loader build. Version 2.1.2 addresses a station-registration failure on ViceHook 0.34.0 through the official text-label API. Existing VISE compatibility code is retained; in-game testing on the affected loader is still needed.

### Quick setup

1. Open the repository's **Releases** tab and download the Windows release ZIP containing `vicewave.asi`, once a tested release is available.
2. Extract `vicewave.asi` into your ViceHook **mods** folder.
3. Launch the game and press **Home** to open the radio manager.
4. Select **Add a station**, enter a name and choose your music folder.
5. Wait for the library scan, then get into a vehicle and select your station from the radio wheel.

ViceWave creates `vicewave.ini` automatically. You don't need to edit the file to get started. On a fresh installation, the default station reads your Windows Music folder.

> **Using the older ViceRadio version?** Close the game, move the old `viceradio.asi` out of your mods folder, and install `vicewave.asi`. Leave `viceradio.ini` in place. Your settings will be imported to `vicewave.ini` on first launch if the new INI doesn't already exist. Keep your music and the existing `viceradio` cache folder. Never load both ASIs at once.

## Getting started

![ViceWave radio manager showing Playback](assets/readme/menu-playback.png)

*Layout preview with sample data, generated from the menu renderer; not an in-game screenshot.*

Press **Home** to open the menu. Pick a station, press Enter or A, and switch between the following pages:

| Page | What you can do |
| --- | --- |
| Playback | View the current track, tune in and skip tracks. |
| Library | Change your station's name, artwork and music folders. |
| Commercials | Enable adverts, add advert folders and control break frequency. |
| Settings | Adjust volume, loudness normalisation, key bindings and sharing. |

### Controls

| Action | Keyboard | Xbox controller |
| --- | --- | --- |
| Open radio manager | Home | Open using the keyboard shortcut |
| Browse | Up / Down | D-pad up / down |
| Change tab or value | Left / Right | D-pad left / right |
| Select | Enter | A |
| Go back / close | Esc | B |
| Next / previous track | Page Down / Page Up | — |

Keyboard input is required to type station names and rebind keys. Skip shortcuts work when tuned to your own station and the manager is closed.

## Commercial breaks

![ViceWave commercial settings preview](assets/readme/menu.png)

*Layout preview with sample data.*

1. Choose a station and open its **Commercials** page.
2. Turn **Commercial breaks** on.
3. Select **Add commercial folder** and choose your advert audio folder.
4. Set the break frequency and the number of adverts per break.

Keep music and adverts in separate folders. During commercial playback, the radio wheel shows **Commercial break**, rather than the audio filename. Advert breaks follow the live station schedule, so the timing is approximate.

## Troubleshooting

| Issue | What to check |
| --- | --- |
| Menu doesn't open | Check that ViceHook loads the ASI and that the game build is supported. The default shortcut is Home. |
| A station is missing | Confirm only the new ASI is installed. Check that the library scan finds audio, and look for the station-registration messages in ViceHook.log. On newer ViceHook versions keep [text] labels=1 in ViceHook.ini. |
| My previous stations are missing | Keep your original `viceradio.ini` beside the ASI until migration finishes. If `vicewave.ini` already exists, it takes priority. |
| Volume differs between tracks | Enable loudness normalisation and allow the background analysis to complete. |
| Problems after a game update | Check `ViceHook.log` for a game-build mismatch. A plugin update may be required. |

**Need more detail?** See the [technical reference](docs/TECHNICAL-REFERENCE.md) for INI settings, loudness, co-op limitations and development details.

## For developers

Build the source on Windows with Rust (MSVC) and Visual Studio C++ x64 build tools. Run `Build-ViceWave.cmd` to produce `output\vicewave.asi`.

See the [changelog](CHANGELOG.md) for updates and the [technical reference](docs/TECHNICAL-REFERENCE.md#build) for build instructions.

## Credits

- Original [ViceRadio](https://github.com/Ember-ReD/ViceRadio) by Ember-ReD and contributors.
- ViceRadio Enhanced Edition and ViceWave by [Ghosty224](https://github.com/Ghosty224).

Released under the [AGPL-3.0 license](LICENSE). This is an independent community mod, not an official Rockstar Games product. No music or original game audio is included; use audio you have permission to use.

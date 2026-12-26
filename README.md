<p align="center">
  <img src="assets/readme/banner.png" alt="VicePulse — Your own radio stations" width="100%">
</p>

# VicePulse

**Your music. Your stations. Your Vice City.**

VicePulse brings custom radio stations to GTA VI, allowing you to listen to your own music directly through the game's radio wheel.

Create personalised stations with custom names, artwork, playlists and optional commercial breaks, all managed through a clean, modern in-game interface.

<p>
  <img src="https://img.shields.io/badge/version-2.1.2-ff789f?style=flat-square" alt="Version 2.1.2">
  <a href="https://github.com/0x000NULL/vicehook/releases/latest">
    <img src="https://img.shields.io/badge/loader-ViceHook-63dfd1?style=flat-square" alt="ViceHook">
  </a>
  <img src="https://img.shields.io/badge/audio-MP3%20%7C%20M4A%20%7C%20FLAC-ffc486?style=flat-square" alt="Supported formats">
  <img src="https://img.shields.io/badge/license-MIT-8d79c1?style=flat-square" alt="MIT">
</p>

[Features](#features) · [Installation](#installation) · [Getting started](#getting-started) · [Commercial breaks](#commercial-breaks) · [Troubleshooting](#troubleshooting)

## Features

- **Custom radio stations** — Create up to 100 stations without replacing existing in-game stations.
- **Native audio integration** — Music plays through the game's audio engine, including vehicle audio effects and music volume controls.
- **Personalised artwork** — Give every station its own name, logo and music library.
- **Live radio experience** — Stations continue playing in the background, even when you're listening to another station.
- **Commercial breaks** — Add your own adverts with adjustable break frequency.
- **Multiple audio formats** — Supports MP3, FLAC and M4A (AAC-LC and ALAC).
- **Loudness normalisation** — Automatically balance volume differences between tracks.
- **Modern radio manager** — Easily manage stations through a redesigned in-game menu.
- **Controller support** — Navigate the interface using your keyboard or Xbox controller.
- **Automatic saving** — Settings are saved automatically.

## Installation

### Requirements

- A compatible GTA VI PC game build.
- **[ViceHook](https://github.com/0x000NULL/vicehook/releases/latest)** installed.
- Local MP3, FLAC or supported M4A audio files.

### Quick setup

1. Download VicePulse from the repository's Releases page when a tested release is available.
2. Extract `VicePulse.asi` into your ViceHook `mods` folder.
3. Launch the game.
4. Press **Home** to open the VicePulse radio manager.
5. Select **Add a station** and choose a name, artwork and music folder.
6. Enter a vehicle and select your station from the radio wheel.

VicePulse automatically creates `VicePulse.ini` on its first launch. No manual configuration is required.

## Getting started

![VicePulse radio manager](assets/readme/menu-playback.png)

*Interface preview with sample data.*

VicePulse includes four dedicated management pages:

| Page | Description |
| --- | --- |
| Playback | View the current track, tune in and skip songs. |
| Library | Manage station names, artwork and music folders. |
| Commercials | Configure adverts and commercial breaks. |
| Settings | Adjust audio, loudness normalisation and controls. |

### Controls

| Action | Keyboard | Xbox controller |
| --- | --- | --- |
| Open radio manager | Home | — |
| Navigate | Up / Down | D-pad up / down |
| Change tab or value | Left / Right | D-pad left / right |
| Select | Enter | A |
| Go back / Close | Esc | B |
| Next track | Page Down | — |
| Previous track | Page Up | — |

Keyboard input is required when entering station names or changing keyboard bindings.

## Commercial breaks

![VicePulse commercial settings](assets/readme/menu.png)

*Interface preview with sample data.*

Give your custom stations a more authentic radio experience with optional commercial breaks.

1. Open your station's **Commercials** page.
2. Enable commercial breaks.
3. Select **Add commercial folder**.
4. Choose the folder containing your adverts.
5. Adjust how often commercials play and how many play per break.

During an advert, the radio wheel displays **Commercial break** instead of the audio filename.

Keep music and adverts in separate folders for the best experience.

## Updating VicePulse

1. Close the game.
2. Download the latest version of VicePulse.
3. Replace your existing `VicePulse.asi`.
4. Keep your existing `VicePulse.ini`, music folders and station artwork.
5. Launch the game.

Your existing stations and settings will be preserved.

## Troubleshooting

| Issue | Solution |
| --- | --- |
| Menu doesn't open | Confirm ViceHook is installed and VicePulse has loaded. The default shortcut is Home. |
| Station isn't showing | Check that your music folder contains supported audio files and allow the library scan to finish. |
| Music volume varies | Enable loudness normalisation and allow audio analysis to complete. |
| Missing station names | Make sure text labels are enabled in ViceHook.ini. |
| Issues after a game update | Check ViceHook.log for compatibility errors. An update may be required. |

For additional assistance, please include your game build, ViceHook version and relevant `ViceHook.log` when reporting an issue.

## For developers

VicePulse is written in Rust and compiled as a native Windows x64 ASI plugin.

### Build requirements

- Rust stable with the MSVC toolchain.
- Visual Studio C++ x64 build tools.

Run `Build-VicePulse.cmd` to compile the plugin.

The completed ASI will be available at:

`output\VicePulse.asi`

See the [technical reference](docs/TECHNICAL-REFERENCE.md) and [changelog](CHANGELOG.md) for further information.

## Credits

- **[Ghosty224](https://github.com/Ghosty224)** — VicePulse development, enhancements and design.
- **[Ember-ReD](https://github.com/Ember-ReD)** — Original radio framework.
- **[ViceHook](https://github.com/0x000NULL/vicehook)** — Native plugin framework.

## License

VicePulse is released under the [MIT License](LICENSE).

This is an independent community project and is not affiliated with Rockstar Games. No music or original game audio is included.

---

<p align="center">
  <b>VicePulse</b><br>
  Your music. Your stations. Your Vice City.
</p>

<p align="center">
  <img src="../assets/readme/banner.png" alt="ViceWave: your own radio stations" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/for-GTA_VI-ff5d73?style=for-the-badge&labelColor=4a1a6b" alt="For GTA VI">
  <img src="https://img.shields.io/badge/ViceHook-0.3.2%2B-ffd23f?style=for-the-badge&labelColor=4a1a6b" alt="ViceHook 0.3.2 or later">
  <img src="https://img.shields.io/badge/FLAC_%7C_M4A_%7C_MP3-2fe6d0?style=for-the-badge" alt="FLAC, M4A and MP3">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-fff4e0?style=for-the-badge&labelColor=4a1a6b" alt="AGPL-3.0">
</p>

<h1 align="center">ViceWave — technical reference</h1>

<p align="center">
  A ViceHook plugin for GTA VI that adds your own radio stations to the wheel, with M4A support, performance improvements, loudness normalisation and optional commercial breaks.
</p>

ViceWave is the next edition of Ghosty224’s ViceRadio Enhanced Edition, based on [Ember-ReD/ViceRadio](https://github.com/Ember-ReD/ViceRadio).

## On the air

- Up to 100 stations, each with its own name, logo and folders. They are stations of their own, added beside the
  game's: none is replaced. Their names, logos, song titles and artists show on the wheel.
- No underlying game track, host, advert or news interrupts custom playback. Optional commercial breaks play audio
  from your own advert folders using the same continuous native audio stream.
- They are heard through the game's audio engine like any other station: the music volume applies, and they sound
  different from inside and outside the car.
- Every station is live, like the game's: it keeps playing on real time whether anyone is tuned in or not. What plays
  is worked out from the clock, so only the stations someone hears are decoded.
- FLAC, M4A and MP3, any number of folders per station, scanned recursively, shuffled without repeats until every song has
  played. M4A supports AAC-LC and Apple Lossless (ALAC); DRM-protected files are not supported.
- Station updates and audio buffer copying are optimised to reduce CPU overhead without changing the native audio
  buffer or sound quality.
- Song titles and artists are shown on the radio wheel without an extra Now Playing notification.
- Optional per-song loudness normalisation with integrated LUFS measurements and true-peak protection.
  Measurements are cached locally; music files are not modified.
- Optional commercial breaks, with separate advert folders, randomised selection and configurable frequency per station.
- A menu in the game to make and change stations, including commercial break controls. Missing advert settings
  are created automatically in `vicewave.ini`.

## Install

It needs ViceHook 0.3.2 or later.

Copy `vicewave.asi` from the release's zip into ViceHook's mods folder. With nothing else, a station called My Radio plays your Windows Music folder, and `vicewave.ini` is generated automatically.

**Updating from ViceRadio or ViceWave 2.1.0:** Close the game and remove the old `viceradio.asi` from the mods folder
(or rename it to `viceradio.asi.old` as a backup). Install only `vicewave.asi`. On first launch, the plugin imports
`viceradio.ini` into `vicewave.ini` if the new file does not already exist, leaving the old INI untouched as a backup.
If both INIs exist, the new one takes priority. Keep your existing `viceradio` cache folder, music, and custom logos.
Do not load both ASIs at once.

## Radio manager

<p align="center">
  <img src="../assets/readme/menu-playback.png" alt="ViceWave playback tab" width="100%">
  <br><sub>Layout preview from the menu renderer with sample data; not a live game capture.</sub>
</p>

Press `Home` in the game. Choose a station with the arrow keys or D-pad, and press Enter / A / Right to enter its controls.
Use Left/Right (or Enter/A) on the selected tab to switch between pages, then Down to reach the controls.
Press Esc / B to return to the station list or close the menu. PageUp/PageDown scroll more quickly on keyboard.
The displayed navigation hints follow the most recent input device.

- **Playback:** current title, artist, playback progress, tune in and skip.
- **Library:** station name, logo, music folders and removal. Adding a station asks for a name and music folder.
  Choose an existing folder and confirm again to remove it without deleting files.
- **Commercials:** on/off, approximate songs between breaks (1–20), adverts per break (1–4), and advert folders.
- **Settings → Audio:** global volume, normalisation, target LUFS and maximum gain.
- **Settings → Controls:** key bindings and co-op sharing. Text entry and binding changes use a keyboard.

<p align="center">
  <img src="../assets/readme/menu.png" alt="ViceWave commercials tab" width="100%">
  <br><sub>Commercials page layout preview with sample data.</sub>
</p>

Every change is saved at once in `vicewave.ini`. Loudness gain is calculated when a song decoder opens, so a
change in loudness settings may not affect the current song until the next decoder opening. Advert changes
refresh the station in the background. Rebuilding the timetable can change the currently playing item; allow
the library scan to finish. No game restart is intended for menu changes.

## vicewave.ini

Next to the plugin. The menu writes it and keeps your comments; it can also be written by hand:

```ini
volume = 0
normalize_loudness = yes
target_lufs = -14
max_gain_db = 6
next = PageDown
back = PageUp
menu = Home
share = no
folder = F:\Music
adverts = no
advert_folder =
advert_every_songs = 3
adverts_per_break = 2

[Night Drive]
logo = F:\Pictures\night.png
folder = F:\Synthwave
folder = F:\Wave
adverts = yes
advert_folder = F:\GTA6-Adverts
advert_every_songs = 3
adverts_per_break = 2
```

- `folder` lines before the first `[Name]` belong to My Radio. My Radio is there when it has folders, or when no
  station has any (then it plays your Windows Music folder).
- `[Name]`: a station, with its repeatable `folder` and an optional `logo`. Without a logo it uses the embedded ViceWave logo.
- `volume`: in decibels, from -40 to 10, on top of the game's own music volume. 0 is the level of the game's stations.
- `normalize_loudness`: `yes` (default) or `no`, whether to balance the loudness of local songs.
- `target_lufs`: target integrated loudness, from -24 to -8 LUFS (default -14).
- `max_gain_db`: maximum amplification of quieter songs, from 0 to 12 dB (default 6). Set to 0 to allow attenuation only.
- `next`, `back`: skip keys, working on your own station you are tuned to. `back` restarts the song when more than 5
  seconds in, else goes to the previous song. A skip moves that station for everyone hearing it.
- `menu`: the key that opens the menu.
- `share`: `yes` or `no`, whether your friend hears your stations in co-op. Stations with an active commercial
  break timetable are excluded from co-op sharing for now.
- `adverts`: per-station `yes` or `no` (default `no`).
- `advert_folder`: a repeatable per-station path to advert audio. Blank paths are ignored.
- `advert_every_songs`: approximate number of songs between breaks, 1–20 (default 3).
- `adverts_per_break`: up to 1–4 adverts per break (default 2).
- Key names: F1 to F12, Home, End, Insert, Delete, Pause, PageUp, PageDown.

The plugin also keeps a `viceradio` folder next to it: the songs already read, where each station is after skips, and
the logos made from your pictures.

### Commercial breaks

Open the menu with `Home`, select a station and choose the Commercials tab. Enable Commercial breaks,
choose Add an advert folder and adjust the two break settings. Keyboard and controller navigation use the
existing menu controls. Advert settings are saved automatically; editing the INI is optional.

The plugin adds the following missing keys to each station on startup and when a station is saved, without replacing
existing values or paths:

```ini
adverts = no
advert_folder =
advert_every_songs = 3
adverts_per_break = 2
```

New stations start with adverts off. Removing the last advert folder restores a blank placeholder. Multiple
advert folders can be configured for one station. Use separate music and advert folders, for example:

```text
Personal FM/
  Music/
    Song01.m4a
  Adverts/
    Advert01.flac
    Advert02.m4a
```

Adverts support FLAC, MP3 and M4A (AAC-LC or ALAC), and use the existing decoder and loudness normalisation.
Use authorised local audio files. No music or game audio is included. While an advert is playing, the wheel and manager display
`Commercial break` rather than the file name or original advert metadata. Your source audio files and tags are not modified.

The live timetable shuffles music and adverts separately and inserts breaks after complete songs. Break frequency
is approximate because the schedule distributes breaks across a complete shuffled music programme. Tuning into a
station does not reset its clock, so a break may not happen exactly three songs after tuning in. The advert pool is
limited to 256 distinct usable files per station. If there are no usable adverts or songs, breaks are skipped.

The commercial break timetable is not currently supported by the co-op sharing protocol. Stations with active
advert schedules are not shared. Disable commercial breaks to use the ordinary sharing functionality.

### Song loudness

The library worker measures local tracks, including scheduled adverts, during idle intervals using EBU R128
integrated loudness and true peak.
Analysis is throttled to reduce CPU contention; the initial scan can still take time and use CPU. Until a song
has a valid measurement, it plays at its original level. A fixed gain is applied on the decoding thread,
preserving the song's dynamics. Measured true peak limits the gain to -1 dBTP before the game's mixer;
some quiet tracks may therefore remain below the target. Remote co-op audio is not normalised again.

The measurements are stored in `viceradio/loudness-v1.tsv`. The file contains original loudness and peak
measurements, not the adjusted playback levels. New or changed files are analysed on subsequent library loads.
Changing the target or maximum boost does not require clearing this cache. The cache contains local file paths
and should not be committed to Git. See `ViceHook.log` for measurements and applied gain.

For a quieter music library with no amplification, try these optional settings before the first station header:

```ini
volume = 0
normalize_loudness = yes
target_lufs = -16
max_gain_db = 0
```

The loudness targets are configurable starting points, not a measured Rockstar radio loudness standard.

### When something is wrong

Look for the vicewave lines in `ViceHook.log`, in the same folder. It says:

- which lines of `vicewave.ini` were ignored, and stations past 100;
- how many songs each station has, which folders cannot be read and which files cannot be played;
- `ViceWave v2.1.2`: confirms the new build has loaded;
- VH_COMPAT: using ViceHook textLabelSet for radio labels: the loader's supported label API is in use, without installing ViceWave's old text hook;
- stations on the radio beside the game's: confirms station registration, including the number of custom stations;
- textLabelSet refused a label: check that ViceHook's text labels are enabled and the loader supports this game build; audio setup is independent of this label operation;
- station creation: reports the exact failed step (title ID, endless track setup, or deck takeover);
- `Migrated viceradio.ini to vicewave.ini`: the old configuration was imported and the original retained;
- `commercial breaks: <station>: <n> ads, about every <n> songs (up to <n> ads)`: confirms the advert pool and schedule;
- `no usable adverts or music; skipping breaks`: may appear during initial loading before the scan completes.
  If it persists, check that commercials are enabled, the station has playable music, and the advert folder contains
  supported audio files;
- `the game function at 0x... does not match this game build`: the game was updated and ViceRadio has to be too. No
  station is added and the game runs as if ViceRadio was not there;
- `the game holds no more logos`: the game takes a slot for every logo loaded until it restarts; new logos show after
  a restart.

## Build

On Windows, install Rust stable with the MSVC toolchain and Visual Studio C++ x64 build tools.
Run `Build-ViceWave.cmd` from the extracted source folder (preferably from the x64 Native Tools Command Prompt).
It tests the project and produces `output\vicewave.asi`. Close the game, back up/remove any old `viceradio.asi` or `vicewave.asi`, and install the new ASI after a successful build.
Keep the existing INI and data folder.

For release packaging, use:

```powershell
cargo test --locked
powershell -ExecutionPolicy Bypass -File tools\build.ps1
```

`build.ps1` packages the release zip in `target\publish`. Pushing a matching `vX.Y.Z` tag to GitHub runs the Release
workflow. A tag pushed before the workflow existed can be published via Actions → Release → Run workflow.

The default logo is `assets\logo.png`, built into the plugin. The original upstream SVG is retained in
`assets\original-default-logo.svg`. User-supplied logos are not replaced.

### The code

| File | Job |
| --- | --- |
| `src/lib.rs` | loading, unloading and the loop that runs every frame |
| `src/stations.rs` | station list, library worker, advert pool scanning, configuration migration, loudness analysis and saved state |
| `src/station.rs` | one station: its timetable and its audio, decoded here or fed by another plugin |
| `src/timetable.rs` | live station clock, shuffle, song lengths, skips and commercial break integration |
| `src/advert_schedule.rs` | deterministic scheduling of commercial breaks between complete songs |
| `src/player.rs` | the thread that decodes the stations being heard and applies per-song gain |
| `src/loudness.rs` | background loudness analysis, measurement cache, peak-limited gain |
| `src/library.rs` | finding, reading and decoding the songs |
| `src/config.rs` | reading and editing `vicewave.ini`, including per-station advert defaults |
| `src/logo.rs` | pictures to square logos and to the game's texture pools |
| `src/menu.rs`, `picker.rs`, `canvas.rs`, `keys.rs` | the menu, including advert controls, folder and picture picker, drawing and keys |
| `src/share.rs`, `api.rs` | sharing stations in co-op, and the C interface below |
| `src/vicehook.rs`, `folder.rs` | the ViceHook functions used, and where the files are |
| `src/larp/` | everything that touches the game: no other file knows one of its addresses |
| `src/larp/radio.rs`, `block.rs` | putting the stations on the radio, and the memory each one lives in |
| `src/larp/sound.rs` | playing a station's audio on its one endless track |
| `src/larp/info.rs`, `text.rs` | logos, station names and songs on the wheel |
| `src/larp/tune.rs` | tuning the player's car to a station |
| `src/larp/memory.rs`, `hash.rs` | reading, writing and hooking memory, and the game's name hash |

Each station is one block of memory the plugin keeps for the whole game session, so reloading the plugins reuses
them. All of ViceRadio's stations share one of the game's 205 station timers, and their tracks live in their blocks,
not in the game's pools. A track uses the kind of sound the game has for the audio of its televisions and films, which
plays from a buffer of half a second. Every frame the game updates the track, and ViceRadio tops that buffer up from
the station's audio, decoded about 8 seconds ahead. The game does the rest: mixing, volume, effects and position.

Station and song information is refreshed every 100 ms, or immediately on a keyboard press, while input handling
and menu drawing remain frame-driven. PCM samples are copied in contiguous slices, including when the audio ring
buffer wraps, and stereo-channel settings are written only when they change. The native audio buffer is unchanged.

### After a game update

The addresses are constants at the top of each file of `src/larp/`. `KNOWN`, in `radio.rs`, `sound.rs` and `tune.rs`,
holds the first bytes of every function called, checked before anything is touched, and the log names the first that
moved. The `*_PROLOGUE` constants do the same for the names and logos, which the stations work without. The offsets
inside the game's structures are not checked: compare them too when the functions moved.

## ViceTwice interface

C exports of `vicewave.asi`, found with `GetModuleHandleW(L"vicewave.asi")` and `GetProcAddress`. The existing
`viceradio_*` export names and protocol version are unchanged. External co-op integrations that look up
`viceradio.asi` by filename need to also look for `vicewave.asi`; do not load an additional copy of the plugin.
Every function can be
called at any time from any thread; when nothing is there it returns 0 or does nothing. Audio is interleaved stereo
signed 16-bit PCM at 48000 Hz (about 1.5 Mbit/s uncompressed: how to compress it for the network is up to the caller).

ViceHook reloads every plugin at once and in no fixed order. Look the functions up when you first need them, keep
trying while the module is missing, drop them when you unload, and never call them from a thread that outlives a reload.

Each player shares their own eligible stations; the other one's appear after them, up to 100 in all. Stations with
an active commercial break timetable are excluded until the sharing protocol supports it. A station's hash is the
same in both games, so a car tuned to it can be matched by hash (`PUSH_ENTITY_RADIO_OVERRIDE` finds ViceRadio's
stations; `_CHANGE_ENTITY_RADIO_STATION` does not).

```c
uint32_t viceradio_version(void);
uint32_t viceradio_changes(void);
uint32_t viceradio_list(uint8_t *out, uint32_t size);
uint32_t viceradio_part(uint64_t key, uint8_t *out, uint32_t size);
uint32_t viceradio_read(uint32_t station, int16_t *out, uint32_t frames, uint64_t *cursor);

uint32_t viceradio_join(const uint8_t *list, uint32_t size, const char *player);
uint32_t viceradio_missing(uint64_t *out, uint32_t max);
int32_t  viceradio_add_part(uint64_t key, const uint8_t *data, uint32_t size);
uint32_t viceradio_wanted(uint32_t *out, uint32_t max);
uint32_t viceradio_feed(uint32_t station, const int16_t *pcm, uint32_t frames);
void     viceradio_leave(void);
```

- `viceradio_version`: the interface version, now 2. It changes whenever anything here changes.
- `viceradio_changes`: a counter that moves whenever the list to share changes (a station added, renamed, skipped,
  new songs, sharing turned off). Send a new list when it moves.
- `viceradio_list`: the list of your stations to send, a few hundred bytes. Returns its size and copies it only when
  `size` is enough, so call it once with `out` null to learn the size. Empty of stations when sharing is off.
- `viceradio_part`: a logo or a song list of your stations, by the key the other side asked for. Same rule for the
  size; 0 for an unknown key.
- `viceradio_read`: up to `frames` frames of your station's live audio from `*cursor` on; moves the cursor and returns
  the frames copied. It never reads past the live point, so calling it regularly streams in real time. Start with
  `*cursor = 0`: the first read begins 200 ms before live. Reading a station starts decoding it, whether or not you
  listen to it, and it stops a few seconds after the reads stop.
- `viceradio_join`: the list received from the other player, with their name. Their stations come on the radio once
  their song lists arrive. Call it again with each new list. Returns how many stations it holds.
- `viceradio_missing`: the keys of the logos and song lists still needed: ask the other side for them with
  `viceradio_part` and pass each to `viceradio_add_part`, which checks it and returns 1 when taken. Parts are kept
  by their content, so a part already received is never asked again.
- `viceradio_wanted`: the hashes of the other player's stations someone hears here: ask the other side to
  `viceradio_read` them and send the audio.
- `viceradio_feed`: queues audio received for one of the other player's stations and returns the frames taken: all of
  them, or 0 when more than 8 seconds are already waiting. Fed audio is heard about 750 ms after it arrives: 250 ms
  absorb the network's jitter and 500 ms are the game's buffer.
- `viceradio_leave`: the other player is gone; their stations leave the wheel (one being listened to goes silent and
  leaves once nobody hears it).

### A session

- Both sides: send `viceradio_list` when the session starts and whenever `viceradio_changes` moves; pass what arrives
  to `viceradio_join`. Answer the keys of `viceradio_missing` with `viceradio_part`.
- Every 20 ms or so, each side sends the stations of the other side's `viceradio_wanted`, read with one cursor per
  station, and passes what arrives to `viceradio_feed`.
- When the session ends or your plugin unloads: `viceradio_leave`.

Only the owner of a station can skip its songs; the other player hears the skip with the next list.

## Credits and license

Original ViceRadio by [Ember-ReD](https://github.com/Ember-ReD/ViceRadio) and contributors.
ViceWave / Enhanced edition: [Ghosty224/m4a-performance-improvements](https://github.com/Ghosty224/m4a-performance-improvements).

AGPL-3.0-only ([LICENSE](../LICENSE)). No original game audio is distributed with this project.

# ViceWave v2.1.1 — A New Frequency

**ViceRadio Enhanced Edition is now ViceWave.** Bring your own music to Vice City with a fresh identity, a redesigned radio manager and the same native radio experience.

## What's new

- New ViceWave branding and illustrated artwork.
- Cleaner in-game radio manager with separate Playback, Library, Commercials and Settings pages.
- Improved navigation and keyboard/controller input hints.
- Commercial breaks now display **Commercial break** instead of the file name.
- Renamed plugin and configuration: `vicewave.asi` and `vicewave.ini`.
- Automatic import of older ViceRadio settings, preserving the original INI as a backup.

Existing custom stations, artwork, M4A/FLAC/MP3 support, native audio, loudness normalisation and commercial controls are retained.

## How to install

1. Close the game.
2. Remove or back up the old `viceradio.asi` if upgrading.
3. Extract the tested release's `vicewave.asi` into your ViceHook mods folder.
4. Keep your existing INI, music and `viceradio` cache folder.
5. Launch the game and press **Home** to open ViceWave.

On first launch, your old settings are imported into `vicewave.ini` if that file does not already exist. Do not load the old and new ASI together.

## Compatibility

Requires a compatible game build and ViceHook. Existing VISE integration is retained. Co-op plugins that locate the ASI by its old filename may need to be updated. Stations with active commercial breaks are not shared over co-op.

**Validation:** 58 local source tests passed, including INI migration and menu layout tests. Windows and in-game validation are still required before publishing a tested binary.

No music or game audio is included.

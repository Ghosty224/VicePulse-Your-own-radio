# GitHub publishing kit

Everything needed to present ViceWave as a clean, easy-to-use GitHub project.

## Repository details

**Repository name:** ViceWave

**About description (copy and paste):**

Your music. Your stations. Your Vice City. Custom radio stations, native audio, commercial breaks and an easy in-game manager for GTA VI.

**Topics:**

`gta-vi` · `gta6` · `vicehook` · `viceradio` · `custom-radio` · `radio-mod` · `rust` · `asi-plugin` · `game-mod`

**Release title:** ViceWave v2.1.2 — Station Registration Fix

**Release tag:** v2.1.2

## Artwork

| File | Size | Use |
| --- | --- | --- |
| `assets/readme/banner.png` | 1920 × 600 | Automatically displayed at the top of the README |
| `assets/readme/social-preview.jpg` | 1280 × 640 | Repository social preview |
| `assets/readme/cover.png` | 1920 × 1080 | Mod listings and announcements |
| `assets/readme/icon.png` | 256 × 256 | Project icon and mod listings |
| `assets/readme/menu-playback.png` | 1920 × 1080 | Playback layout preview |
| `assets/readme/menu.png` | 1920 × 1080 | Commercials layout preview |

All artwork is the original ViceWave illustrated design; the interface images are sample layout previews, not game captures.

## Upload without losing your existing repository

1. Extract this kit. The `ViceWave` folder contains the entire repository source and documentation.
2. Make a backup of your existing repository or work on a new branch.
3. Copy the *contents* of the extracted `ViceWave` folder into the root of your existing repository, replacing matching files. Do not replace the hidden `.git` folder or delete unrelated files.
4. Review and commit the changes. Suggested commit title: `Fix native ViceHook label compatibility and station registration`.
5. Push using your normal GitHub workflow.
6. Optionally rename the repository to **ViceWave** in its settings. Check any external links and mod listings that use the old name.
7. Edit the repository's About section and set the description and topics above.
8. In the repository settings' social-preview section, upload `assets/readme/social-preview.jpg`.

The README uses relative image paths, so it works without a separate image host. Keep the assets and docs folders alongside it.

## Prepare a downloadable release

This kit is complete source, not a compiled ASI. It includes the existing Windows release workflow.

1. On your Windows PC, run `Build-ViceWave.cmd`.
2. Test `output\vicewave.asi` in your supported game build. Check menu navigation, station imports, playback, commercials and the installation with both ViceHook and VISE.
3. Use the existing release workflow by creating the tag `v2.1.2` on the tested commit, with the included release notes as the tag message. The workflow tests and builds the Windows release archive. Alternatively package the tested `vicewave.asi` in a ZIP for manual release.
4. Confirm that the downloadable ZIP contains **only the renamed ASI**, not the old plugin or a preset INI. The INI is automatically created or migrated by the plugin.
5. Use [RELEASE-NOTES-v2.1.2.md](RELEASE-NOTES-v2.1.2.md) as the GitHub release description; update the testing note after your own validation.

Do not publish private music libraries, user INI files, caches, logs or game assets. Preserve the upstream AGPL license and attribution.

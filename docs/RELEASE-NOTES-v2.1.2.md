# ViceWave v2.1.2 — Station Registration Fix

This update addresses an issue on ViceHook 0.34.0 where ViceWave could find your music and artwork but fail to register your station in the radio wheel.

## What's changed

- Audio deck creation no longer depends on the legacy text hook.
- Station names and track labels use ViceHook's supported text-label API when available.
- Existing VISE compatibility and verified legacy fallback are retained.
- Clearer diagnostics distinguish text-label problems from audio deck setup.
- All previous features, redesigned menus, artwork and settings are retained.

## Updating

1. Close the game.
2. Build the complete source with Build-ViceWave.cmd (or use the tested release ASI once published).
3. Replace the previous vicewave.asi with the new build.
4. Keep your vicewave.ini, music and existing cache folder unchanged.
5. Restart and check the radio wheel. Leave ViceHook text labels enabled.

Make sure the old ViceRadio ASI is not installed alongside ViceWave.
No game files or music are included.

## Validation

61 local Rust tests passed, including regressions for native label routing, SDK refusal, and the preserved VISE fallback. Win32 functions were stubbed in the Linux test environment; Windows compilation and live testing are required before claiming in-game compatibility.

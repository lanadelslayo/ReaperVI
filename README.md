# ReaperVI — Sovereign-Class Reaper for GTA VI (VISE)

A **320 m supertall Sovereign-class Reaper** patrolling hazard for single-player PC **GTA VI (`1.0.2.1`)** built as a native Rust [VISE](https://github.com/letilav0/VISE) plugin (`ReaperVI.asi`), with **zero base-game file overrides**.

## Features
- **320 m Articulated Rig (30 entities / 18 standalone `.zdr`/`.ztyp` add-ons):** Split into 16 rigid body parts (`hull`, `crest`, `claws`, `FrontClav`, and 12 articulated leg segments) driven by BioWare's real *Mass Effect 3* `SOV_Idle` and `SOV_Walk` animations plus an orbital "Take Earth Back" vertical descent pose.
- **Genuine Mass Effect 3 2K Textures:** Streams Sovereign's 2K diffuse + 1K normal maps at runtime through VISE `v0.9.0`'s `vise-textures.asi` (`.dgtex`), keeping matte-satin metallic specular with zero `.rpf` repacking.
- **Foot-Pinned 3D Step-Turning & Terrain IK:** 5-leg Law-of-Cosines 2-bone IK conforms every foot bottom to slopes/hills and pins planted feet to their world `(X, Y)` touchdown spot while lifted legs step into sweeping district patrol turns.
- **Twin Underside Front-Leg Beam Projectors:** Fires converging Destroyer-style crimson/white-pink beams strictly within the projectors' forward cone (`±14°`), with 3D LOS occlusion, volumetric world lights, molten impact explosions, and fire trenches.
- **3D Spatial Audio:** Companion VISE Luau script (`scripts/reaper_vi_audio.luau`) plays spatialized Reaper horn, footstep stomps, servos, and beam charge/sweep audio via XAudio2.
- **Zero Base-Game Overrides:** All add-on models load from `plugins/ReaperVI_assets/` and all runtime textures load from `mods/textures/reaper_vi/`.

## Requirements
- Owned PC copy of **GTA VI (`1.0.2.1`)** with **VISE `v0.9.0+`** (`vise-textures.asi` enabled).
- Owned PC copy of **Mass Effect 3 / Mass Effect Legendary Edition** (this repository ships **code only** — no BioWare or Rockstar game assets are included).
- Python 3.10+ (for extraction & asset conversion) and Rust (`msvc` toolchain + Visual Studio C++ Build Tools) to compile `ReaperVI.asi`.

## Quick Start (All-in-One Installer)
Double-click [`setup_reaper.cmd`](setup_reaper.cmd) or run [`setup_reaper.py`](setup_reaper.py) to handle the entire process start-to-finish: downloads open-source tools (VISE scripts, OpenRAGE, UE Viewer/`umodel`, `vgmstream-cli`, Pillow), extracts Sovereign's model, animations, 4K textures, and 5 spatial WAV clips from your local ME3 LE install, extracts the GTA VI prop donor, converts all 36 `.zdr`/`.ztyp` props + 5 `.dgtex` textures + `src/reaper_anims.bin`, compiles `ReaperVI.asi`, installs everything into `vodka-win64`, sets up the `vise-textures.asi` pool junction, and verifies the install:

```powershell
python setup_reaper.py
```

Pass paths explicitly if auto-detection doesn't find your installs (or add `--dry-run` to preview first):

```powershell
python setup_reaper.py `
  --me3-dir "G:\SteamLibrary\steamapps\common\Mass Effect Legendary Edition\Game\ME3" `
  --gta6-dir "G:\Games\GTA VI" `
  --vodka-dir "G:\Games\GTA VI\vodka-win64"
```

Useful flags: `--uninstall` (cleanly remove all ReaperVI files), `--skip-build` (assets only), `--skip-audio`, `--skip-install`, `--tools-dir`, `--work-dir`, `--force`, `--dry-run`.

## Manual Build Steps
If you prefer running each tool individually:
1. **Extract Sovereign from your own Mass Effect 3 LE install** using `umodel_64.exe` (`-game=massl -png -psk BioD_Cat002_080Reapers.pcc`):
   - `SovereignA_MDL.psk`, `BioAnimSetData_0.psa`, and `SovereignA_{Body,Legs}_{Diff,Norm,Spec}.png`.
2. **Extract the 5 spatial WAVs** with `python tools/resolve_me3_audio.py --me3-dir <ME3> --vgmstream <vgmstream-cli.exe> --out <dir>`.
3. **Extract the stock GTA VI prop donor** using `openrage`:
   - `Prop_Am_Camera_Action_01a.#dr` and `am_electronics.#typ`.
4. **Generate the 36 `.zdr`/`.ztyp` props, 5 `.dgtex` textures, and `src/reaper_anims.bin`**:
   ```powershell
   python tools/build_reaper_props.py --vise-dir <VISE> --psk <...> --psa <...> --tex-dir <...> --donor-dr <...> --donor-typ <...> --stock-pool <...>
   ```
5. **Build `ReaperVI.asi`** (from a Visual Studio x64 Developer Prompt):
   ```powershell
   cargo build --release
   ```
6. **Install into your VISE runner folder (`vodka-win64`):**
   - Copy `target/release/reaper_vi.dll` to `plugins/ReaperVI.asi`.
   - Copy generated `*.zdr` and `*.ztyp` to `plugins/ReaperVI_assets/`.
   - Copy generated `*.dgtex` to `mods/textures/reaper_vi/`.
   - Copy `scripts/reaper_vi_audio.luau` to `scripts/` and the 5 extracted `.wav` clips to `scripts/reaper_vi_audio/`.

## Controls & Configuration
- **`F8`** — Spawn / Despawn Sovereign (configurable via `hotkey_vk` in `plugins/ReaperVI.ini`).
- **`plugins/ReaperVI.ini`** — Auto-created on first launch (`patrol_radius_m`, `patrol_speed_mps`, `beam_interval_s`, `storm_weather`, `audio_volume`, `show_hud`).

## Credits & Disclosure
- Built on [VISE](https://github.com/letilav0/VISE) (`stream-prop`, `stream-texture`, `vise-textures.asi`) and [OpenRAGE](https://github.com/Two-Play/openrage).
- *Mass Effect* and Sovereign are trademarks of Electronic Arts / BioWare; *Grand Theft Auto VI* is a trademark of Rockstar Games. No proprietary game assets are distributed in this repository.
- Developed with AI coding assistance (Antigravity / universal-modder).

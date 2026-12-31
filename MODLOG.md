# ReaperVI MODLOG

## Target & Route
- **Host:** GTA VI build `1.0.2.1` (`game_scarlett_master.exe`) on VODKA at `G:\Games\GTA VI\vodka-win64\` with VISE `0.8.0` (`vise_core.dll`, `ViceHook.dll`, `vise-vfs.asi`, `vise-luau.asi`, `vise-mnk.asi`).
- **Source:** Mass Effect 3 (Legendary Edition) at `G:\SteamLibrary\steamapps\common\Mass Effect Legendary Edition\Game\ME3\BioGame\CookedPCConsole\`.
- **Goal (v1):** Skyscraper-scale (160 m tall) Sovereign-class Reaper patrolling hazard (ME3 Vancouver prologue style: cloud descent, storm weather shift, skyline patrol, 5 articulated ventral tendrils, 3D spatial Reaper horn/servos/beam audio, crimson magnetohydrodynamic beam sweeps causing explosions, fires, lighting, and camera shake).
- **Route:** Pattern 1 (Content Port / Asset Conversion) — offline ME3 LE extraction -> 8 standalone smooth-shaded RAGE9 `.zdr` + `.ztyp` add-on pairs in `plugins/ReaperVI_assets/` (zero base-game overrides; patched `CBaseArchetypeDef` `lodDist=2500m` + padded bounds) -> native Rust VISE `.asi` controller (`ReaperVI.asi`, which registers all 16 files via a non-`g:` `fiDeviceLocal` path to bypass Xbox Series X's hardcoded `_strnicmp(path, "g:", 2)` DirectStorage routing in `fiDevice::GetDevice`, then requests permanent `MapTypesStore` loads) + thin XAudio2 Luau bridge (`reaper_vi_audio.luau`).

## Backups
- **Full vodka-win64 snapshot:** `G:\Game Modding\_backups\vodka-win64-20261217\` (398,255 files, 22.39 GB, 0 failures).
- **VISE v0.7.1 pre-upgrade snapshot:** `G:\Game Modding\_backups\vise-v0.7.1-20261218\`.
- **Saves:** `%USERPROFILE%\.universal-modder\backups\gta6-reaper-lab\20261217-172632.zip` (16 files, 0.8 MB).
  - Restore saves: `%USERPROFILE%\.gemini\config\plugins\universal-modder\bin\um.cmd backup restore gta6-reaper-lab`

## Installed Files (Exact Uninstall List)
- `G:\Games\GTA VI\vodka-win64\plugins\ReaperVI.asi` (generates `ReaperVI.ini` and `ReaperVI.log` on first run)
- `G:\Games\GTA VI\vodka-win64\plugins\ReaperVI_assets\reaper_sov_{hull,fc_clav,fc_up,fc_lo,fl_up,fl_lo,fr_up,fr_lo,bl_up,bl_mid,bl_lo,br_up,br_mid,br_lo,eye,beam}.{zdr,ztyp}` (32 standalone add-on files; zero base-game files overridden)
- `G:\Games\GTA VI\vodka-win64\scripts\reaper_vi_audio.luau`
- `G:\Games\GTA VI\vodka-win64\scripts\reaper_vi_audio\{horn_land,horn_hunt_1..7,stomp,beam_charge,beam_sweep,servos}.wav` (12 files; `horn.wav` was removed 2026-12-20)

## Source Asset Provenance (Local ME3 LE Install Only; Never Committed)
- Mesh: `BioD_Cat002_080Reapers.pcc` -> `SkeletalMesh3/SovereignA_MDL.psk` (11,261 verts, 21,483 tris, 62 bones, 2000 m raw -> scaled by `0.0008` to 160.0 m; rigid +90 deg Z rotation to RAGE `+Y` forward, `+X` right, `+Z` up).
- Textures sampled for palette panel shading: `SovereignA_Body_Diff.png`, `SovereignA_Legs_Diff.png` (4096x4096).
- Audio:
  - `horn_land.wav` <- `BioP_Cat002.pcc` bank `Wwise_Cat002_Streaming` `Play_env_cat002_reaper_horn_01` (WEM `164148507`, 4.08 s)
  - `horn_hunt_1..3.wav` <- `BioP_Kro002.pcc` streams `env_kro002_reaper_horn_01..03_wav` (`wwise_kro002_nonstreaming.afc`, 2.78/4.36/4.86 s)
  - `horn_hunt_4..5.wav` <- `BioP_Cat002.pcc` `Play_env_cat002_reaper_horn_02/03` (WEM `816936894`/`90867293`, 3.88/4.61 s)
  - `horn_hunt_6..7.wav` <- `BioP_ProEar.pcc` bank `Wwise_ProEar_NonStreaming` `Play_lvlevnt_proear_reaper_walk_horn` (WEM `204759911`/`611019075`, 3.49/3.84 s)
  - (Was `horn.wav` <- `Play_cinedes_gth002_reaper_reveal_roar` WEM `1053518555`, 8.66 s: a Rannoch roar, not the horn. Kept at `_me3_reaper_extract\audio\old\horn_gth002_reveal_roar.wav`.)
  - `stomp.wav` <- `Play_cinedes_gth002_reaper_emerge_footstep_02` (WEM `412097578`, 3.73 s)
  - `beam_charge.wav` <- `cinedes_gth002_reaper_eye_on_wav` (`Wwise_Gth002_Cinedesign.afc`, 6.45 s)
  - `beam_sweep.wav` <- `env_cat002_reaper_gunships_wav` (`Wwise_Cat002_Streaming.afc`, 10.09 s)
  - `servos.wav` <- `env_cat002_reaper_walk_servos_wav` (`Wwise_Cat002_Streaming.afc`, 76.74 s)

## Model Hashes (`vise.mm3_64`)
- `reaper_sov_hull`: `0x863428612D83A869`
- `reaper_sov_leg_fc`: `0xF1CBEA54AACD863A`
- `reaper_sov_leg_fl`: `0xDC617A1BA09DB5C6`
- `reaper_sov_leg_fr`: `0x79B09463B993D239`
- `reaper_sov_leg_bl`: `0x927AAD95E54C4601`
- `reaper_sov_leg_br`: `0xC0B6482482F3EBEA`
- `reaper_sov_eye`: `0xA3417AB89FD738D8`
- `reaper_sov_beam`: `0xBFCAD593E5FF78B1`

## Build & Verification Log
- 2026-12-17: Backed up `vodka-win64` (22.39 GB) and saves (`gta6-reaper-lab`).
- 2026-12-17: Set up `VISE` (`stream-prop` 34/34 tests pass), `OpenRAGE v0.9.0`, `umodel_64`, `vgmstream-cli`; extracted GTA VI donor `Prop_Am_Camera_Action_01a.#dr` + `am_electronics.#typ`.
- 2026-12-17: Extracted `SovereignA_MDL.psk` + 5 Wwise WAV clips; segmented into 8 smooth-shaded RAGE9 `.zdr`/`.ztyp` props (all max_ext <= 90 m, well within RAGE9 128 m cluster cell limit; `CBaseArchetypeDef` patched with `lodDist=2500m`).
- 2026-12-17: Compiled `reaper_vi.dll` (0 errors, 0 warnings) and strictly validated `reaper_vi_audio.luau` (0 errors, 0 warnings). Deployed to `G:\Games\GTA VI\vodka-win64\`.
- 2026-12-17: Solved Xbox `G:` drive DirectStorage routing in `fiDevice::GetDevice`, `MapTypesStore` live derived vtable `0x061CEEA0`, `vise_core.dll+0x16F36` TLS AV, and `GET_CLOSEST_OBJECT_OF_TYPE` misses by polling exact 128-bit `Entity` handles (`q[5], q[6]`) directly from completed async `CREATE_OBJECT_NO_OFFSET` tasks. Live-verified full 10/10 spawn, cloud descent, skyline patrol, beam sweeps, and clean despawn.
- 2026-12-18: Pulled VISE `v0.8.0` (SHA-256 verified, 153 bundle checksums, `vise-manage doctor` 0 errors) and upgraded `G:\Games\GTA VI\vodka-win64\` (`--no-trainer`, preserving `vise.ini`, `Kerosene.asi` v0.13.1-alpha, `ReaperVI`, `modmee`, `WardrobeStudio`).
- 2026-12-18: Applied live-test polish pass — street-level multi-point ground sampling + `hover_clearance_m = -1.5`, slow colossal speed (`patrol_speed_mps = 4.2`), distance-driven alternating 5-leg stepping gait with footfall `stomp.wav` + camera shake + hull weight shift, anti-cull symmetric Drawable/Model/Archetype bounds (`±124 m`, `bsRadius = 217 m`, large-prop flags `0x01000000`, spatially sorted tight clusters), and upgraded 8x40 m churning helical crimson beam + spinning corona eye + 5-point volumetric glow chain + dense scorched trench.
- 2026-12-18: Major live-feedback overhaul (zero culling, real BioWare animations, close-up detail, authentic landing/landed stature):
  - **Culling root-cause fix:** Discovered RAGE9's per-geometry GPU OBB table at `Drawable +0xB0[4]` (12 x `0x50` bytes) and screen-area metric table at `+0xB0[0]` (12 x 16 bytes) still held the 8 cm donor camera bounds (`[-0.04..+0.04 m]`, `area=0.0159`), culling `reaper_sov_hull` whenever `hull_pos` exited the camera frustum. Patched all 12 OBBs to symmetric `[-sym_extent, +sym_extent]`, `area` to `6*(2*sym_extent)^2` (`511,042` on hull), and `+0xC8` `phBoundComposite`.
  - **Real Mass Effect 3 BioWare animations:** Split Sovereign into 14 articulated rigid body parts (`hull`, `fc_clav`, `fc_up/lo`, `fl_up/lo`, `fr_up/lo`, `bl_up/mid/lo`, `br_up/mid/lo` + `eye` + `8x beam` = 23 entities) and baked BioWare's `BioAnimSetData_0.psa` (`SOV_Idle` 6.67 s + `SOV_Walk` 47.1 s, 10 exact foot-plant stomp events, exact per-frame zero-slip planted-foot velocity avg `0.85 m/s`) plus the vertical "Take Earth Back" `LandingDescend` pose into embedded `src/reaper_anims.bin` (213 KB). Slowed patrol speed default to `0.9 m/s`, glacial turning (`0.08 rad/s`), ease-out descent unfolding from vertical pincer stature into Vancouver landed crouch (`SOV_Idle`), and heavy shock-absorber recoil on every foot plant.
  - **Close-up visual quality:** Removed flat matte 5x5 grey-triangle checkerboard; kept donor Shader 0's real glossy metallic `SPECULAR_TEX` + micro-normal detail maps, subdivided coarse triangles (`~36.6k` smooth tris across 14 armor parts), baked 4K `SovereignA_Body/Legs_Norm.png` into tangent-space perturbed vertex normals, baked 4K `SovereignA_Body/Legs_Diff/Spec.png` into per-vertex `COLOR0` AO, and skinned static hull upper claws/cables into authentic `SOV_Idle` pose.
- 2026-12-18 (Rev 2 — Armor finish, zero-spin marching, authentic ME3 beam):
  - **Hard-edged machined warship armor:** Replaced wet glossy camera specular + over-smoothed normals with `32 deg` crease-angle hard-edge vertex splitting, matte-satin `PALETTE_SHADER` finish, architectural cold dark-slate `(0,2)` + charcoal `(0,3)` + recessed near-black `(4,1)` panel shading, subtle 4K `COLOR0` AO, and cool blue-violet dorsal spine light (eliminating the wet organic/chitin look).
  - **Zero axis-spinning:** Replaced circular orbit spinning with straight-line `200 m` corridor marching (`world_yaw` 100% locked while near player; ultra-gentle `>110 m` radius re-entry arc proportional strictly to forward step distance when far past player), and froze `world_yaw` completely during `BeamCharge`/`BeamSweep` (targeting inside Sovereign's natural `±72 deg` forward firing cone).
  - **Authentic ME3 magnetohydrodynamic beam:** Replaced solid corkscrew barber-pole geometry with a sleek `0.52 m` straight core + 5-layer perspective-scaled translucent HDR crimson/orange/white-hot plasma beam projected via `GRAPHICS::GET_SCREEN_COORD_FROM_WORLD_COORD` in `on_hud`, plus classic Mass Effect 3 horizontal anamorphic eye & ground-impact lens flares, 8 volumetric world lights, molten explosion trench, and post-fire eye afterburn.
  - **Per-foot 2-bone terrain IK:** Probed exact street/terrain Z directly under all 5 animated foot bottoms every `0.16 s`, switched hull height from `min_gz` to 5-foot average with `hover_clearance_m = 0.0`, and applied analytic Law-of-Cosines 2-bone IK (`apply_foot_terrain_ik`) across all 5 articulated legs so knees bend deeper on slopes/uphill roads and extend on downhill ditches while keeping hips, knees, and rear ankles 100% locked with zero foot clipping.
- **Next:** Close GTA VI (if running) so updated `ReaperVI.asi` + 32 `.zdr`/`.ztyp` assets can finish deploying, relaunch, press `F8`, and inspect live via `vise_screenshot`.

## 2026-12-19 — 320 m Supertall Scale, Real ME3 2K Textures (`vise-textures`), Twin Underside Front-Leg Molten Projectors, Foot-Pinned Step Turning
- **Double Scale (160 m -> 320 m):** Scaled Sovereign to 320 m tall (`scale = 0.001600`) in `tools/build_reaper_props.py` and `src/reaper_anims.bin`. Split hull into `reaper_sov_hull` (lower/mid hull, max 70.4 m), `reaper_sov_crest` (upper dorsal spire, +120 m on Root, max 74.6 m), and `reaper_sov_claws` (folded side claws on Legs material, max 70.7 m) so every part stays inside RAGE9's +/-128 m cluster grid. Raised `lodDist = 8000 m`, `hdTextureDist = 4500 m`.
- **Genuine Mass Effect 3 2K Textures (VISE 0.9.0 `vise-textures`):** Encoded 5 DGTX v2 `.dgtex` files for `data\ttdb\props\ttdb_props_1_3.ttpf` (`body_diff` 2048x2048 BC1_SRGB with `Spec.B` blue-violet emissive lights, `body_norm` 1024x1024 BC1, `legs_diff` 2048x2048 BC1_SRGB, `legs_norm` 1024x1024 BC1, `molten_diff` 1024x1024 BC1_SRGB) and patched shader 0 `DiffuseTex` + `BumpTex` slots on all 18 `.zdr` models while retaining matte-satin `PALETTE_SHADER` `SpecularTex`. Deployed `.dgtex` files to `vodka-win64\mods\textures\reaper_vi\` and created directory junction `G:\Games\GTA VI\game\data` -> `G:\Games\GTA VI\data` so `vise-textures.asi` resolves stock `.ttpf` pools.
- **Twin Underside Front-Leg Projectors & Molten-Metal Beam:** Extracted exact left/right `FrontClav` lower projector barrels (`[-7.355, -4.434, -17.883]` and `[+7.355, -4.434, -17.883]`), spawned 2 glowing projector cores + 12 streaming 80 m molten-metal beam segments (6 per projector, 480 m reach each, scrolling downward at 220 m/s with undulating fluid shaft + braided molten-slag filaments), removed flat 2D HUD beam/circles from `src/ui.rs` (100% depth-tested 3D beam), and tuned lighting to molten orange-gold/crimson (`RGB(255, 110..125, 18..24)`).
- **Foot-Pinned Step-Turning & 320 m Stride Speed:** Upgraded `anim::apply_foot_3d_ik` for 320 m offsets (`[-11, +15] m` terrain conformance) + horizontal world-space foot pinning during stance so planted feet stay anchored while lifted legs step into sweeping district patrol turns (`max ~2.2 deg/s`, stride-coupled). Natural 320 m zero-slip `SOV_Walk` speed doubled to `1.70 m/s`; default `patrol_speed_mps = 2.4` in `ReaperVI.ini`.
- **Verification:** `cargo build --release --offline` succeeded with 0 warnings (`489,984 B`), `stream_texture.py slots` confirmed all shader 0 keys match the 5 `.dgtex` files; deployed 36 `.zdr`/`.ztyp` + 5 `.dgtex` + `ReaperVI.asi` + `ReaperVI.ini`. Pending live GTA VI restart test.

## 2026-12-19 — Native 628-Nit HDR Emissive Molten-Tinted Laser & Strict Forward Projector Cone
- **Live 320 m Verification:** User screenshot at 9 m confirmed all 5 ME3 2K/1K `.dgtex` textures rendered via `vise-textures.asi` (15 DirectStorage reads, razor-sharp rivets/hydraulics/armor, 30/30 parts). Two issues identified: lit diffuse beam looked like dark twisted ribbons in daylight, and wide `+-78 deg` cone allowed firing sideways across the front leg.
- **Native HDR Emissive Laser:** Extracted stock emissive donor `le_led_diode_02_red.#dr` (`0x00000F3B` / `0x000012C1`, shader `0xb755d549`, 628-nit HDR emissive) and fixed single-geometry model AABB handling (`len(model.geometries) == 1` omits per-geometry AABB before `g.desc`) plus 16-byte VB header prefix preservation in `tools/build_reaper_props.py`. Transplanted `reaper_sov_beam` (clean straight `1.05 m` laser cylinder, no floating strands) and `reaper_sov_eye` (`2.5 m` orb tucked forward to `-3.10 m` in `FrontClav`) onto `0xb755d549`, patching both `DiffuseTex` (`0xC8E8C282`) and `EmissiveTex` (`0x8E0D63EE`) to the bright crimson/molten-gold `molten_diff.dgtex`.
- **Forward Projector Cone (`src/reaper.rs`):** Restricted beam targeting strictly to `+-28 deg` (`+-0.49 rad`) forward of the twin projectors (`120..380 m` ahead) with sweep endpoints clamped inside `+-32 deg`, preventing sideways shots across the front leg.
- **Deployed:** Updated `ReaperVI.asi`, `reaper_sov_beam.{zdr,ztyp}`, `reaper_sov_eye.{zdr,ztyp}`, and `molten_diff.dgtex` to `vodka-win64`.
- **Crash Fix (`le_led_diode_02_red.#dr` revert):** `ReaperVI.log` confirmed crash during `REQUEST_MODEL` on the new `le_led_diode_02_red.#dr` donor (`am_electronics.#typ` archetype mismatch). Reverted `reaper_sov_eye` and `reaper_sov_beam` back to proven `Prop_Am_Camera_Action_01a.#dr` donor (`47,840 B` / `51,936 B`) while keeping the straight `1.05 m` laser cylinder, bright molten-tinted crimson/white-gold `molten_diff.dgtex`, recessed `2.5 m` projector orbs, and `+-28 deg` forward firing cone.

## 2026-12-19 — Destroyer-Style Smooth Gaussian Crimson/White-Pink Beam, Strict `+-10 deg` Cone, Red Atmospheric-Entry Lightning
- **Destroyer Beam FX (`src/reaper.rs`, `src/ui.rs`, `tools/build_reaper_props.py`):** Matched user's Mass Effect 3 Destroyer Reaper reference: sleek `0.45 m` white-pink 3D core cylinder (`Prop_Am_Camera_Action_01a.#dr`, crash-free) paired with a single continuous 14-pass silky Gaussian crimson-to-white-pink beam (zero stair-steps, zero hard bullseye rings), 14-pass Gaussian projector orbs + iconic ME3 cool blue-violet/rose horizontal anamorphic lens flare, crackling crimson-white plasma tendrils off the twin projectors, 3D LOS occlusion checks (`probe_los` against buildings/terrain/vehicles/peds), and bottom-left minimap exclusion.
- **Strict Forward Cone (`src/reaper.rs`):** Tightened twin projector center aim to `+-8 deg` (`+-0.14 rad`) and absolute sweep limits to `+-13.8 deg` (`+-0.24 rad`) at `155..350 m` straight ahead so beams never fire sideways across the legs.
- **Red Atmospheric-Entry & Landing Lightning (`src/natives.rs`, `src/reaper.rs`, `src/ui.rs`):** Added `MISC::_FORCE_LIGHTNING_STRIKE_AT_COORDS` (`0x2E86_A683_986B_CAC8`), blood-red storm cloud illumination lights (`range = 340..480 m`, `intensity = 2600..6000`), crackling 3D-projected jagged crimson-white lightning bolts with forked branches arcing around Sovereign's 320 m hull/pincers and into the ground during `OrbitDescend` + touchdown surge in `LandedBrace`.
- **Verification:** `cargo build --release --offline` succeeded with 0 warnings (`502,272 B` deployed), 36 crash-free `.zdr`/`.ztyp` + 5 `.dgtex` deployed to `vodka-win64`.

## 2026-12-20 — In-game test of the beam changes (Claude Code)
- **Deployed:** `target/release/reaper_vi.dll` (built 2026-12-19 23:50, 509,440 B, sha256 `252b3f84…`) -> `vodka-win64\plugins\ReaperVI.asi`. That build had not been deployed: the game still had the 23:32 build (sha256 `850e4698…`). Backup: `ReaperVI\backup\ReaperVI-20261219-2332.asi` (+ previous log `ReaperVI-20261219-2326.log`).
- **Setup:** VISE 0.9.1, VODKA 0.8.1, launched via `vodka-launcher.exe` (auto-play). Player at (-4918, 2839, 34). `F8` sent with `um win drive`. Observed through the DevBridge (`vise_debug.py screenshot/eval`, port 19660).
- **Passed:** Spawn 30/30 parts with no crash and no WARN/ERROR. OrbitDescend -> touchdown 14.2 s -> LandedBrace -> SOV_Walk patrol. ME3 textures are good and the storm weather works. Beam cycles every ~37.6 s. Every charge logged `rel=-4.0deg dist=225m` (inside the ±8° cone). Charge glow and projector orbs render on the front claw. Firing state lasts about 4.8 s.
- **Beam direction verified (no bug):** On the first sweep (target (-4995,2946)->(-5041,2974)), the 2D beam showed as two thin, flat lines running from the projectors to the right edge of the screen. At first this looked wrong, but **`CAMERA::GET_FINAL_RENDERED_CAM_ROT` returns radians** (z=2.066 = 118.4°, facing WSW). Earlier I read it as 2° north. With the right yaw:
  - Projector midpoint (-5134,2769), worked back from the two targets (both 225 m away, 0.24 rad apart): 225 m ahead and 40 m right of the camera, so x≈0.61 on screen. That matches the orbs drawn on the claw.
  - Target: 19 m ahead and 130 m right of the camera, close to the player. A beam from about 48 m above the camera, coming toward it and down, keeps a constant screen height, so it projects as a flat line off the right edge. The aim, the LOS probe and the 2D projection are all consistent.
  - The impact, explosions and fire were off-screen on both observed sweeps. The second sweep's target was behind the camera. Every sweep used the straight-ahead branch (`dist=225m`): the player was outside the ±13.8° cone.
  - Still to see in game: the impact point itself, with the camera pointed at `sweep_start`.
- **Lightning off on purpose:** Red entry/landing lightning and the muzzle tendrils are switched off in `build_visual_fx` ("disabled for now"). The user had them disabled because they looked wrong. The 2026-12-19 entry describes them as built, but they're not active.
- **Gotcha:** GTA VI 1.0.2.1 rotation natives (`GET_FINAL_RENDERED_CAM_ROT`, `SET_ENTITY_ROTATION`) use radians.
- **Tooling note:** `um win record` failed (`No such filter: 'gfxcapture'`) even after `um win setup` reported the Chocolatey ffmpeg as gfxcapture-ok. It picks up a different ffmpeg on PATH. **Fixed:** the only ffmpeg was Chocolatey 7.1.1 essentials (no gfxcapture), and setup's check false-positives on "Unknown filter 'gfxcapture'". `um win setup --force` installed the SHA-256-checked BtbN build (N-130314, gfxcapture + ddagrab, h264_nvenc) to `%LOCALAPPDATA%\universal-modder\ffmpeg`. A test recording (3 s, h264) worked.
- **Captures:** `ReaperVI\captures\20261220-*.png/jpg`.

## 2026-12-20 — In-game check of the beam impact, explosions and fire (Claude Code)
- **Build:** same deployed `ReaperVI.asi` as the entry above (23:50 build, 509,440 B). No code or asset changes.
- **Setup:** The user launched the game and played (moved the player and camera themselves). Claude only observed. A passive script (`scratchpad/beam/watch.sh`) waited for each `charging twin` log line. Then it called `GET_ENTITY_COORDS` on the player and `GET_FINAL_RENDERED_CAM_ROT` (radians), and logged how far and at what angle the sweep start and end were from the camera. Then it took 10 DevBridge screenshots about 1.6 s apart. No input was sent to the game.
- **Log:** Rig ready 30/30 at 67.8 s. Touchdown at 81.8 s. Patrol from 84.8 s. Charges at 110.9 / 148.6 / 186.3 / 215.9 / 243.6 s; the interval varies from 27.7 to 37.7 s. Every charge logged `rel=-4.0deg dist=225m` (straight-ahead branch). 0 WARN/ERROR.
- **Geometry by cycle (bearing relative to camera yaw, + = left; about ±44° fits on screen):**
  - C1: start 230 m at -47°. Off-screen.
  - C2: start 194 m at -108°. Off-screen.
  - C3: start 120 m at -18°, end 138 m at +5°. On screen, but forest blocked the view. Only a distant beam segment is visible.
  - C4: start 94 m at -30°, end 116 m at -3°. **Seen clearly.**
- **Passed (C4):**
  - **Charge:** red charge glow and twin orbs on the front claw (`captures/20261220-c4-charge.png`).
  - **Beam:** two parallel beams from upper left down to the target area.
  - **Impact:** a tall grey-white spray column at `sweep_start`, with an orange flash at its base. The ground there is swamp, so explosion type 0 gives a water/debris splash, not a fireball (`20261220-c4-impact-plume.png`).
  - **Fire:** `START_SCRIPT_FIRE` left two strips of ground fire along the sweep path. They were still burning about 11 s after the charge (`20261220-c4-fire-trail.png`).
  - **Boss bar:** `SOVEREIGN | FIRING BEAM SWEEP (184 m)`, then `Colossal Patrol`.
- **Observations, not yet fixed:**
  - In `20261220-c4-impact-beam-end.png` the 2D beam ends at a parked vehicle by the road, at x≈495/960. The burning hit point is at x≈605 and the spray column at x≈650-850. The 2D stream may stop where the camera-side LOS hits the vehicle, which is correct occlusion. Or the screen end may not follow `hit`. **Cause (from code):** `build_stream_2d` (`src/reaper.rs:588`) samples only 5 points along proj->hit (t = 0, .25, .5, .75, 1). It ends the line at the last point where `has_los(cam, wp)` passes. Here the hit at t=1 failed the camera LOS (vehicle or vegetation in the way), so the line stopped at t=0.75, about 50 m short of the impact, and it jumps in 25% steps. The same gate hides the 2D hit glow (`fx.hit_visible`). The orange flash in the frame is the game's own explosion and fire. Possible fix: bisect between the last visible and the first hidden sample to find the real occlusion edge.
  - Under storm light the beams read as flat, opaque, salmon-brown bars with little glow. That's a judgement on looks for the user.
- **Captures:** `ReaperVI\captures\20261220-c4-*.png`, `20261220-c4-impact-sheet.jpg`, `20261220-c3-sheet.jpg`.
- **Pending:** Decide on the `build_stream_2d` end-point fix (bisect the occlusion edge). Get the user's verdict on the beam's look in storm lighting.

## 2026-12-20 — Helicopter view of the beams; independent projectors, hunting AI, red-lit rods (Claude Code)
- **Helicopter observation** (user flying; passive watcher, no input). Charges at 453.5 / 491.1 / 528.8 / 566.4 s. Camera at 170 m and 132 m altitude for C1/C2, under the hull for C3/C4.
  - Captures: `captures/20261220-heli-beam-from-above.png`, `-heli-beam-V-converge.png`, `-under-beam-exit.png`, `-heli-h1..h4-sheet.jpg`.
- **Cause of the brown beams:** the 12 `reaper_sov_beam` 3D rods (`rig.rs` `apply_single_stream`, 6 × 80 m per projector) use the lit `Prop_Am_Camera_Action_01a.#dr` shader. The emissive donor crashed (2026-12-19). Under grey storm light the `molten_diff.dgtex` rods render tan/brown.
  - The existing 9 beam lights sat on the beam axis. Light from the axis only grazes the rod surfaces, which run parallel to the beam, so it never lit them.
  - From above, the 2D glow is too thin to cover the rods (`base_core_px` is clamped to 2.2 px at range).
- **Cause of the V:** both 2D beams and both rod streams ended on one shared `last_beam_hit`.
- **User decisions:** light the rods red rather than drop them. Then: each projector has its own cone, aim and timing, picks its own target, and keeps walking while it fires. Targets go player, then vehicles, then peds. Sovereign hunts targets rather than walking a ring.
- **Change (`src/reaper.rs`):**
  - `Phase::BeamCharge`/`BeamSweep` removed. The body stays in `Patrol` while the projectors fire.
  - New `Projector` struct (`guns: [Projector; 2]`, `[0]` = left/`pl`, `[1]` = right/`pr`). Each has its own `GunState` (Ready, Charging 2.8 s, Firing 4.8 s).
  - Each projector has a randomised cooldown of `beam_interval_s × 0.6..1.4`. First shots at 14 s and 21 s. Each has its own target, `sweep_axis` and `hit`.
  - **Cones:** centre `world_yaw ± 0.16 rad` (`CONE_BIAS_RAD`, left = +yaw), half-width `0.26 rad` (`CONE_HALF_RAD`), range `130..380 m` horizontal from the projector.
  - `pick_target`: current hunt target if inside the cone, then the player (`target_player`), then `GET_CLOSEST_VEHICLE`, then `GET_CLOSEST_PED`. Searches are radius 150 m around the cone centre at 255 m. It never takes the other projector's current target. Fallback: a random ground point in the cone, 170..330 m.
  - `track_target` follows a live target while it stays in the cone. The beam sweeps ±22 m (`SWEEP_HALF_M`) across the target, perpendicular to the line of fire.
  - Explosions and fires come every 0.11 s per projector at that projector's own LOS `hit`. Logged as `reaper: L|R projector charging -> <Kind> at (x,y) rel=..deg dist=..m`.
  - `light_beam_rod`: 6 red lights per firing rod (range 26 m, intensity 1400, `255,26,34`), placed 9 m off the beam axis toward the gameplay camera so they light the side of the rod you see. They replace the 9 on-axis lights.
  - **Hunt AI** (`pick_hunt` / `update_hunt`): picks the player (weight 0.45), the closest vehicle (0.35) or the closest ped (0.20) within 900 m. Vehicles and peds are searched within 350 m of a point 260 m ahead.
    - A target just dropped gets ×0.25 weight. Commits for 20..35 s.
    - Drops the target when it's gone, >1000 m away or the commit time is up, then re-picks every 3 s.
    - Steering: head straight at the target above 300 m, hold a 0.30 rad arc at 170..300 m, swing 1.25 rad aside under 170 m. Turn cap `min(step/100, 0.06·dt)`, up from `min(step/135, 0.038·dt)`.
    - The old ring around the player (`follow_player_district`) is now only the fallback when there's no target.
  - Logged as `reaper: hunting <Kind> at (x,y) d=..m for ..s`. Auto-fire only in `Patrol`. "Force Beam Sweep" (`TriggerBeam`) charges the next Ready projector.
- **`src/natives.rs`:**
  - `get_closest_vehicle` (`0xC9BAE7E4AD0BA2FC`, `v3,f32,u64 0,i32 71->h`).
  - `get_closest_ped` (`0x58807E9B3CC54789`, 10 cells with a 16-byte aligned out-handle).
  - Both call patterns are copied from VISE `compat/vicehook/src/vicehook_dll.cpp`.
- **`src/rig.rs`:** `apply_dual_beams(active: [bool; 2], proj_l, proj_r, hit_l, hit_r, ..)`.
- **`src/ui.rs`:**
  - Per-projector beam, impact orb and projector orb, using the new `BeamStream2D.glow/firing/prelock/hit_*` fields.
  - Muzzle orb haze is now 3.4× (was 7.2×, radius clamp 320 to 160 px). The anamorphic streak is 8× core (was 18×, max 22% of the width, was 48%) at half the alpha, and only shows while firing.
  - Projector orb radius when firing is 2.2 (was 3.2).
  - HUD banner shows `FIRING BEAM` / `Charging Projector` / `Hunting You|Vehicle|Pedestrian`.
- **Build:** `cargo build --release --offline`, 0 warnings, `target/release/reaper_vi.dll` 518,656 B, sha256 `34dd2ea2a4290ffb…`. **Deployed** 13:22 to `vodka-win64\plugins\ReaperVI.asi` (sha256 `34dd2ea2a4290ffb…` verified) after the user closed the game. Previous log saved as `backup\ReaperVI-20261220-1320.log`. The deployed asi is still the 23:50 build (`252b3f84…`). Backup of that build: `ReaperVI\backup\ReaperVI-20261219-2350.asi` (sha256 `252b3f84…`).
- **Not verified in game yet.** To check:
  - the projectors fire independently
  - `GET_CLOSEST_PED` and `GET_CLOSEST_VEHICLE` return entities (log lines show `Vehicle`/`Ped`)
  - the rods read red
  - the hunt steering engages
  - the light count is OK (up to 2 × 8 lights plus spine lights)
- **Pending (user request):**
  - Double Sovereign's size (640 m). The assets already take `setup_reaper.py --height 640`. The Rust side needs one `SCALE` for the hard-coded 320 m constants: projector sockets, `BIOWARE_BASE_WALK_SPEED_MPS`, IK chains and stride clamp, light offsets, spawn drop, cones and standoff. Check GTA VI draw/LOD culling for a 640 m prop.
  - Later: a Destroyer-class Reaper (smaller, more nimble, dwarfed by Sovereign) sharing that scaled code.

## 2026-12-20 — Crash on second shot: `GET_CLOSEST_VEHICLE` fault; switched to the player's nearby lists (Claude Code)
- **Symptom:** the user reported a game crash "the 2nd time it tried to fire".
  - `ReaperVI.log` ends at `[199.451s] L projector charging -> Ground`.
  - Earlier events were fine: patrol at 179.3 s, `hunting Vehicle ... d=143m`, L→Ground and R→Player charges.
- **Cause (`vise.log`):** `live native trampoline faulted (handler=0x00007FFE84EE24C0): EXCEPTION_ACCESS_VIOLATION reading 0x8 at larp-image+0x4AAD563`.
  - The image base was `0x7ffe80460000` (from `maptypes` in `ReaperVI.log`). Handler RVA `0x4A824C0` = `VEHICLE::GET_CLOSEST_VEHICLE`.
  - The fault is in the callee `0x4AAD3A0` region that the VISE RE docs list as `GET_CLOSEST_VEHICLE`'s worker.
  - The call was made with model `0` (any), flags 71 and radius 150/350 m. It had worked about 3 times before. Likely cause: walking the vehicle pool over an entry the beam explosions had just wrecked, or model 0 not being safe on this build. `GET_CLOSEST_PED` was never confirmed safe either.
  - Logs kept: `backup\ReaperVI-20261220-1325-crash.log`, `backup\vise-20261220-1325-crash.log`.
- **Fix (`src/natives.rs`, `src/object_spawn.rs`, `src/reaper.rs`):**
  - `get_closest_vehicle` / `get_closest_ped` removed.
  - New `get_ped_nearby_vehicles` (`0x05DEF27D30079634`, `ped, &out`) and `get_ped_nearby_peds` (`0x8173B594DC070A03`, `ped, &out, -1`). VISE tested both live on 1.0.2.1 (`docs/re-deep/entity-lifecycle-1.0.2.1.md`). They return the game's own lists of up to 32 entities within about 50–66 m of the player.
  - `read_nearby_array` copies the script array in the same tick. Every read goes through `ReadProcessMemory` (`object_spawn::safe_read`, now `pub(crate)`), so a bad pointer gives an empty list instead of a fault.
  - Count: the u64 at `+0x10` (vise-menu/Kerosene layout), or the u32 at `+0x08` when `+0x10` is the element size `0x10` (VISE doc layout). Rejected if over 64. Handles start at `+0x28`.
  - The first scan logs the raw headers (`reaper: nearby lists: N vehicles (hdr ...)`) to confirm which layout this build uses.
  - `scan_candidates` excludes the player and vehicles within 6 m of them (their own vehicle).
  - `pick_target` takes the in-cone vehicle nearest the cone centre, then the nearest ped. `pick_hunt` takes one random vehicle and one random ped from the lists.
  - Limit: entity targets are now only those near the player, not anywhere in the world.
- **Build:** 0 warnings, 521,216 B, sha256 `fbb6fcc768ad000b…`. Deployed 13:28 (game closed; only `vodka-launcher.exe` was running).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.

## 2026-12-20 — In-game check of the nearby-list build; beams kept out of Sovereign's legs; 3D rods off (Claude Code)
- **Session 15:40 (user played, freecam; log kept as `backup\ReaperVI-20261220-1540.log`):**
  - No crash and no VISE fault. The game exited normally (no Application error events, no new crash dump).
  - `reaper: nearby lists: 3 vehicles (hdr 0x2000000003 0x10 0x81), 6 peds (hdr 0x2000000006 0x10 0x81)`. That's the VISE-doc layout: u32 count at `+0x08`, capacity `0x20` in the high half, element size `0x10` at `+0x10`. `read_nearby_array` already handles it.
  - 14 independent L/R charges over about 150 s with Vehicle, Ped, Player and Ground targets. 8 `hunting` picks across Vehicle and Player.
  - User feedback (screenshot from freecam above the head):
    - "it still fires through the leg"
    - "it still ends up looking brown"
- **Cause, leg:** Sovereign's props have no collision, so the LOS probes (`probe_los`) neither stop the beam at a leg nor hide the 2D beam behind one.
  - An offline geometry check (`cargo test`, idle and walk poses) put the front-centre leg (FrontArm01, capsule from (0,40,59) to (0,62,20)) about 14 m from each projector.
  - That leg covers the inner ~40% of both cones (inner 2 of 7 yaw columns, all ranges). The outer part of each cone is clear.
- **Cause, brown:** the 12 lit 3D rods. `molten_diff` is already white-pink (255, 120–252, 130–252), but the only donor that loads safely is lit, so storm light darkens it to tan. The red side lights (previous entry) didn't overcome that.
- **Fix:**
  - **`src/anim.rs`:** new `leg_capsules_local(pose)` and `LEG_CAPSULE_COUNT = 12`. Each segment runs joint to joint (or to the foot bottom). Radii: upper 7 m, middle 5 m, lower 3.5 m.
  - **`src/reaper.rs`:**
    - `update_leg_caps` stores the capsules in world space each frame, after the foot IK.
    - `seg_seg_dist` (Ericson 5.1.9) and `beam_blocked` test the segment from 4 m out from the projector to the target. Clearance is radius + 1.5 m. A capsule that contains the projector is skipped and logged once, so a wrong radius can't stop all fire.
    - `sweep_clearance` checks the target and both sweep ends. It returns the full ±22 m sweep, ±7.7 m, 0, or `None` if the centre is blocked.
    - `pick_target` now returns `Option` and skips blocked hunt, player, vehicle and ped targets. It tries up to 6 random ground points.
    - If everything is blocked, the projector holds fire and re-checks in 0.75 s.
    - At the end of the charge, a projector whose target has moved behind a leg stands down.
    - While firing, the burst ends early (cooldown 0.4 × interval) once the hit point is blocked.
    - Refusals and cut-short bursts are logged as `reaper: ... a leg is in the line of fire (N so far)` on the 1st and every 10th.
    - `Projector.sweep_half` holds each shot's sweep length.
    - 2D overlay: `has_los` also runs `sight_blocked_by_legs`. That tests the camera's line of sight against the leg capsules, stopping up to 10 m short of the point so the projectors aren't hidden by their own leg.
    - `build_stream_2d` now takes 7 samples and keeps the longest visible run instead of first..last visible. So a leg in front of the beam hides that part, and an occluded middle is no longer drawn. It refines the far end with 2 bisection steps, which also fixes the beam stopping up to one sample short of the impact (first entry of today).
  - **`src/config.rs`:** new `beam_rods` option, default `false`. The 3D rods (`apply_dual_beams`) and their side lights (`light_beam_rod`) are only used when `beam_rods = true` is added to `ReaperVI.ini`. The beam is now only the 2D overlay (white-pink core, crimson aura) plus the projector, hit lights and fire. The live ini has no `beam_rods` line, so it defaults to off.
- **Build:** `cargo build --release --offline`, 0 warnings, 531,456 B, sha256 `83a15c2b6d0809ea…`.
  - Backup of the previous deployed build: `backup\ReaperVI-20261220-1328.asi` (sha256 `fbb6fcc768ad000b…`).
  - Deployed 15:47 to `G:\Games\GTA VI\vodka-win64\plugins\ReaperVI.asi` (game closed).
- **Not verified in game yet.** To check:
  - no beam passes through a leg
  - the beam reads red/white, not brown
  - the beam is hidden where a leg crosses in front of it
  - how often `holds fire` appears
  - frame time: up to 9 sync LOS probes per firing projector per frame, was 5
- **Note:** while hunting, the 170–300 m arc offset (0.30 rad) keeps the target out of the blocked inner cone. Straight-ahead targets (when the target is beyond 300 m) sit behind the front-centre leg for both projectors, and the projectors will hold fire.
- **Pending (unchanged):** double Sovereign to 640 m; then the Destroyer class.

## 2026-12-20 — 2D beam drawn when its ends are off-screen; impact easier to see (Claude Code)
- **User report:** "It's hard to tell where the beams are hitting now because the laser only shows at certain angles."
  - Screenshot (freecam, FOV 80): the beam reads red/white now, not brown. It is correctly hidden where it passes behind the front leg.
- **Cause:** with the 3D rods off, the beam is only the 2D overlay. `build_stream_2d` projected its two clipped ends with `world_to_screen` (`GET_SCREEN_COORD_FROM_WORLD_COORD`), which returns false for off-screen points.
  - So the beam was drawn only when the projector end and the impact end were both on screen.
  - Close up, or looking at either end, nothing was drawn.
  - The impact orb's LOS test aimed at the hit point itself, which sits on the surface. At low camera angles the ray grazed the ground and the orb was hidden.
- **Fix:**
  - **`src/reaper.rs` `build_stream_2d`:**
    - 17 screen samples (cheap), and sync LOS probes only on on-screen samples: every 2nd one, with odd samples inferred from their neighbours.
    - The longest run that is on screen and visible is kept.
    - Each open end is bisected towards its outside neighbour: an off-screen end with 5 screen-test steps, an occluded end with 2 LOS steps.
    - An end that leaves the screen is extended along the projected 2D line to the screen edge (`extend_to_screen_edge`, 0..1 with a 0.02 margin). A straight 3D line projects to a straight 2D line.
    - If no sample lands on screen (camera close to the beam, looking across it), it tries the beam point nearest the camera's forward ray. It uses the new `natives::get_final_rendered_cam_rot` (`0x7A22D9359FD97A42`, rotation order 2, radians, `[pitch, roll, yaw]`; free and scripted cams included) and `seg_seg_closest`.
  - **`build_visual_fx`:** the impact LOS test aims 3 m above the hit point.
  - **`src/ui.rs`:** the impact orb size is now 5.5 m world (8–72 px), was 3.2 m (5–56 px).
- **Build:** 0 warnings, 534,528 B, sha256 `db2ce78559064892…`.
  - Backup of the previous build: `backup\ReaperVI-20261220-1547.asi` (sha256 `83a15c2b…`).
  - Deployed 15:54 (game closed).
- **Not verified in game yet.** To check:
  - the beam stays visible with either end off-screen, and close up
  - the beam's end at the screen edge doesn't jump around
  - the impact orb is visible from low angles
  - frame time (up to about 13 sync LOS probes per firing projector per frame in the worst case)

## 2026-12-20 — 2D beam tapers with perspective; narrower glow close to the camera (Claude Code)
- **User screenshots (freecam, FOV 80):**
  - The off-screen extension works: the beams now stay drawn when they pass the camera.
  - A beam passing near the camera came out as a flat, constant-width red slab with square ends. Each beam was drawn at one width, taken from the distance at its middle, with a 9× aura up to 130 px.
  - In one shot both beams ran almost level across the view. The camera was at about beam height, between Sovereign and its targets, so the beams passed either side of it.
- **Fix:**
  - **`src/reaper.rs`:**
    - `BeamStream2D` gains `start_inv_d` and `end_inv_d`: 1/camera-distance at the drawn ends.
    - `build_stream_2d` measures them at the two clipped on-screen points. It extrapolates linearly along the screen-space line to the edge-extended ends (1/depth is affine in screen space under perspective). Clamped to 6–4000 m.
    - New `lerp_unclamped`.
  - **`src/ui.rs` `draw_destroyer_beam`:**
    - The beam is drawn in up to 16 pieces of about 60 px, overlapping by 15% so there are no seams. Each piece has its own core width (`1.35 m × inv_d`, 2.2–44 px).
    - The aura multiplier drops from 9× to about 2.5×, and its alpha by up to 55%, as the core widens from 6 to 36 px.
    - Prelock is unchanged.
- **Build:** 0 warnings, 536,064 B, sha256 `f1e34a7d22150df3…`.
  - Backup of the previous build: `backup\ReaperVI-20261220-1554.asi` (sha256 `db2ce785…`).
  - Deployed 16:05 (game closed).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.

## 2026-12-20 — Fewer interrupted bursts; beam leaves the muzzle face (Claude Code)
- **Session 16:10** (log kept as `backup\ReaperVI-20261220-1610.log`): the user reported the tapered beam is "definitely better".
  - 11 charges and 10 leg blocks in about 90 s. The two blocks the log shows (1st and 10th) were the R projector cutting its burst short.
  - No faults and no ReaperVI perf hitch.
- **User requests:**
  - fix the interruptions
  - can the projectors rotate?
  - the beam seems to come from inside the projectors, not from the emitter
- **Barrel geometry** (`SovereignA_MDL.psk`, FrontClav vertices below z -14 m, 320 m scale, PCA):
  - Per side: 152 vertices, axis `(+-0.066, 0.519, -0.852)` (about 58° below horizontal, forward-down), length about 7.5 m, radius 2.0 m.
  - Muzzle-face centre `(+-7.47, -3.01, -19.97)`.
  - The old socket `(+-7.355, -3.100, -17.883)` was the centroid, about 3 m inside the barrel.
  - Targets sit 7–20° below horizontal, so the beam leaves about 40° off the barrel axis.
- **Fix:**
  - **`src/rig.rs` `PROJ_L/R_ON_FCCLAV_M`:** `(+-7.503, -2.750, -20.396)`, 0.5 m past the muzzle face along the axis. The projector orb (`reaper_sov_eye`, r 1.85 m) and the beam now start at the muzzle.
  - **`src/reaper.rs`:**
    - `CONE_BIAS_RAD` 0.16 → 0.34 and `CONE_HALF_RAD` 0.26 → 0.24, so each cone spans about 6–33° to its own side. An offline `cargo test` with the leg capsules (temporary, removed) gave:
      - idle: 0/42 sample directions blocked per side (was 14–18/42 with the old cones)
      - 12 walk phases: 0–24/42. The front side legs swing through the cones mid-stride.
    - Firing: a leg-blocked hit point no longer ends the burst. The beam holds at `last_clear_hit` (the leg's edge), and the burst ends only after 1.2 s blocked in a row (`blocked_t`). The log line is now `... ends its burst (target behind a leg)`.
    - End of charge: the stand-down test uses the aim centre, not the sweep start. Firing seeds `last_clear_hit` with the aim centre.
    - Hunt steering: from 450 m in (was 300 m), Sovereign holds the target `CONE_BIAS_RAD` (19.5°) off its heading, inside one projector's cone. Under 170 m it still swings 1.25 rad aside.
- **Build:** 0 warnings, 536,064 B, sha256 `022448988666c016…`.
  - Backup of the previous build: `backup\ReaperVI-20261220-1605.asi` (sha256 `f1e34a7d…`).
  - Deployed 16:15 (game closed).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.
- **Proposed, not started: aiming barrels.** Split each barrel's faces (FrontClav, z < -14 m, |x| > 3 m) out of `reaper_sov_fc_clav` into new props `reaper_sov_proj_l/r`, with the pivot at the barrel root `(+-7.11, -6.58, -14.61)`.
  - Rotate them each frame towards the aim point, clamped and slewed.
  - The emitter then follows the rotated muzzle.
  - Needs: an asset rebuild (`setup_reaper.py`), 2 new models in `UNIQUE_MODELS`/`PARTS`, and registration in `maptypes.rs`.
  - Risk: a gap or overlap at the pivot once the barrel turns 30–40° from rest.

## 2026-12-20 — Sovereign doubled to 640 m (Claude Code)
- **Request:** double Sovereign's size. It was too small, and a future Destroyer class should be dwarfed by it.
- **Limit found:** VISE `scripts/stream-prop/drawable_write.py` stores cluster centres on a 1/16 m grid in 12 bits. That allows only ±128 m from a model's origin (`a part of the model is too far from its origin`). Vertex positions themselves are fixed point over the part's bounds, so they have no limit. At 640 m the hull, crest and claws reach past 128 m.
- **`tools/build_reaper_props.py`:**
  - `CREST_SPLIT_Z_M` / `CREST_ORIGIN_Z_ON_ROOT` are scaled by `--height / 320`.
  - New `split_for_clusters`: any part reaching beyond `CLUSTER_SAFE_M = 118 m` from its origin is split, by triangle centroid along its longest axis. Each half's origin is its bounding-box centre, recursively. The first sub-part keeps the original name, the next ones get `_b`, `_c`, ….
  - Body props are built from the bone-relative triangle records. The per-part `origin_on_bone_m` is written to `reaper_rig_meta.json`.
  - New `write_parts_gen_rs` writes **`src/parts_gen.rs`** (generated): `HEIGHT_M`, `BODY_PARTS` (name, mm3_64, pose index, origin in the bone frame), and the eye/beam hashes.
- **Build at 640 m:**
  - Run: `python tools/build_reaper_props.py --height 640 --out _me3_reaper_extract\rage9_stream_640 --dgtex-out _me3_reaper_extract\dgtex_out_640`, 8.8 s.
  - Splits: hull → `reaper_sov_hull` + `reaper_sov_hull_b`; crest → `reaper_sov_crest` + `_b`; claws → `reaper_sov_claws` + `_b`. That makes 19 body parts and 21 models.
  - Largest reach from an origin: 109.9 m (`bl_up`/`br_up`).
  - Animations re-baked into `src/reaper_anims.bin` (213,396 B, walk 3.39 m/s).
  - The textures don't depend on height and were not reinstalled (same keys).
  - Existing model hashes are unchanged; the new ones are `hull_b 0xAA2F84565DC69609`, `crest_b 0x3375535D7E886130`, `claws_b 0x949DC6EF625F0823`.
- **Rust:**
  - **`src/rig.rs`:** new `pub const SCALE = parts_gen::HEIGHT_M / 320`. `UNIQUE_MODELS` and `PARTS` are built in const blocks from `BODY_PARTS` plus eye and beam. `IDX_CREST`/`IDX_CLAWS`/`IDX_FC_CLAV` and `CREST_ORIGIN_ON_ROOT_M` removed. `apply_anim_pose` places every body part at `pose[pose_idx].pos + rot(pose[pose_idx].quat, origin)`. Projector sockets, spawn staging height and eye-hide offset are ×`SCALE`.
  - **`src/anim.rs`:** `BIOWARE_BASE_WALK_SPEED_MPS`, foot-bottom offsets in `LEG_IK_CHAINS`, IK clamps (vertical −11/+15 m, stride 12 m) and leg-capsule radii are ×`S`.
  - **`src/reaper.rs`:** ×`S` applied to:
    - targeting: projector ranges (now 260–760 m), sweep (±44 m), ground-target band, hunt range/drop distances, near-player gate, standoff distances (170/450 m), turn-rate divisors
    - patrol: radius, and speed (`patrol_speed_mps` stays a 320 m-equivalent setting, so the walk cycle runs at the same rate)
    - landing and spawn: spawn drop height and offset, descent speed, unfold, IK fade
    - ground following: foot-pin stride, ground-jump filter
    - camera shake, light and audio: shake radii, spine light positions/ranges, hull audio point
    - leg tests: leg-sight and beam start offsets
  - **`src/ui.rs`:** the beam core width and projector orb radius are ×`SCALE`.
  - **`src/lib.rs`:** `mod parts_gen`.
- **Build:** 0 warnings, 536,064 B, sha256 `0e442f34fc71c143…`.
- **Install** (game closed, 16:23):
  - Backed up the 36 320 m prop files to `backup\320m\ReaperVI_assets\`, the previous asi to `backup\320m\ReaperVI-20261220-1615.asi` (sha256 `02244898…`), and the 320 m `reaper_anims.bin` / `reaper_rig_meta.json` to `backup\320m\`.
  - Replaced `plugins\ReaperVI_assets\reaper_sov_*.zdr/.ztyp` with the 42 files from `rage9_stream_640\addon` and installed the asi.
  - **Rollback:** copy `backup\320m\ReaperVI_assets\*` back over (and delete the three `_b` pairs), restore the asi, and rebuild with `--height 320` (or restore the two `backup\320m` files and rebuild the asi) so `parts_gen.rs` matches.
- **Not verified in game yet.** To check:
  - all 21 models register and the 31 entities spawn
  - the split parts line up with no seams
  - LOD/culling at 640 m (`lodDist` 8000, bounds inflated by 1.65×)
  - foot IK and ground contact, walk speed vs feet
  - beam ranges and leg blocking at the new size
- **Defaults:** `setup_reaper.py --height` and `TARGET_HEIGHT_M` in the builder are now 640.

## 2026-12-20 — 640 m in game; striped beam aura fixed (Claude Code)
- **Session 16:27** (log `backup\ReaperVI-20261220-1627-640m.log`; user screenshots from freecam and on foot):
  - 640 m Sovereign spawned: 33 `spawned part` lines (19 body + 2 cores + 12 rods; PART_COUNT is 33, not 31 as written in the previous entry).
  - Split parts line up with no visible seams. Feet on the ground, walking. Beams fire.
  - No VISE fault. One perf hitch of 38 ms in ReaperVI, during the spawn.
  - One `L projector stands down` leg block.
- **Bug:** the beam aura showed evenly spaced red bars along its length. Cause: `draw_destroyer_beam` overlapped its perspective pieces by 15%, so the translucent aura passes drew twice in each overlap.
- **Fix (`src/ui.rs`):** pieces now abut exactly (they are collinear, so butt ends leave no seam). Pieces are about 40 px long, up to 24 (was 60 px, up to 16), for smoother width steps.
- **Build:** 0 warnings, 536,064 B, sha256 `c69535aa27ac1ed3…`.
  - Backup of the previous build: `backup\ReaperVI-20261220-1623.asi` (sha256 `0e442f34…`).
  - Deployed 16:28.
- **Open:** in the on-foot screenshot both beams are drawn over the front-right leg near the projectors. The leg-sight test uses straight joint-to-joint capsules and ignores the last 10 × S m before each point, but the ME3 legs are arched. Better: fit several capsules per leg part from the mesh in the builder and emit them into `parts_gen.rs`.

## 2026-12-20 — Every visible stretch of a beam is drawn, not just the longest (Claude Code)
- **User report** (second 640 m screenshot): "there are still issues with parts of the beam being missing".
  - The projector orb is visible and the far stretch to the impact is drawn. The stretch leaving the projector, before the beam passes behind the front-right leg, is missing.
- **Cause:** `build_stream_2d` kept only the longest continuous visible run of its 17 samples. A beam that leaves the projector, goes behind a leg and comes out again lost its shorter stretch.
- **Fix:**
  - **`src/reaper.rs`:**
    - New `BeamSeg2D` (endpoints, 1/distance at each end, mid distance). `BeamStream2D` gains `extra[3]` and `extra_count`. The existing start/end fields hold the longest stretch.
    - `build_stream_2d` collects every visible run (longest first, up to 4), then refines and edge-extends each one as before.
    - A stub starting at the projector is kept down to 0.15% of the screen; other stretches below 0.4% are dropped.
    - LOS probes: each extra run's open ends cost up to 2 more bisection probes.
  - **`src/ui.rs`:** draws each extra stretch with the same perspective-tapered beam drawing.
- **Build:** 0 warnings, 546,304 B, sha256 `e1265f280baae7d3…`. Deployed 16:31.
  - Backup of the previous build: `backup\ReaperVI-20261220-1628.asi` (sha256 `c69535aa…`).
  - Deployed (game closed).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.
- **Still approximate:** whether a stretch is hidden depends on the straight leg capsules (see previous entry), so some hidden or shown stretches near arched legs can still be wrong.

## 2026-12-20 — Leg capsules fitted to the meshes (Claude Code)
- **User report** (freecam, storm): "still some minor issues with the beam". The R beam, starting behind the front-right leg, was drawn over the leg's outer arch for its first few metres, with a hard start.
- **Cause:** the occlusion capsules were straight joint-to-joint chords (radius 7/5/3.5 m × S). The ME3 upper legs are arched and splayed (`fl_up`/`fr_up` reach 44 m sideways at 640 m), so the chord missed the bulge. The sight test also skipped the last 10 m × S before each point.
- **Fix:**
  - **`tools/build_reaper_props.py`:**
    - New `fit_capsules`, run for the 12 leg parts. PCA axis of the part's vertices, 5 nodes at the vertex centroids of bands along that axis, so the chain follows the arch.
    - 4 capsules per part. Radius = 92nd percentile of the band's vertex distances to its segment.
    - Emitted into `src/parts_gen.rs` as `LEG_CAPSULES` (48; `pose_idx`, a, b, r in the bone frame). Radii run from 3.1 m (lower feet) to 20.5 m (back hips).
    - The prop files are byte-identical to the installed ones (hull `.zdr` sha256 `e8a87991…` both), so only the asi was redeployed.
  - **`src/reaper.rs`:**
    - `update_leg_caps` transforms `LEG_CAPSULES` by their pose bone each frame.
    - `beam_blocked` (firing) uses the leg core: 0.7 × r, no margin. An offline check over idle and 8 walk phases at 640 m: with full radius plus 1.5 m, 5–29/42 sample directions were blocked per cone. With 0.7 × r, 0/42 idle and at most 6/42 mid-stride.
    - Screen occlusion (`sight_blocked_by_legs`) uses the full radius. Its pull-back from the tested point is cut from 10 to 5 m × S.
  - **`src/anim.rs`:** `leg_capsules_local` and `LEG_CAPSULE_COUNT` removed.
- **Build:** 0 warnings, 546,816 B, sha256 `7b7995afa654848a…`.
  - Backup of the previous build: `backup\ReaperVI-20261220-1631.asi` (sha256 `e1265f28…`).
  - Deployed 17:14.
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.

## 2026-12-20 — Self-lit 3D beam rods: emissive donor repaired (Claude Code)
- **Watching:** DevBridge screenshots (`vise_debug.py screenshot`, one every 4 s for 3 min; no input sent to the game) during the user's play, read alongside `ReaperVI.log`.
- **User reports (frames f004, f008, f014, f021, f028 of that run):**
  - The 2D beam drops out where nothing covers it.
  - It shows as dashes behind trees.
  - It starts a few pixels clear of a leg.
  - It is drawn over foliage.
- **Cause:** the overlay can't depth-test. Its visibility is sampled:
  - 17 LOS probes along the beam, 2 bisection steps.
  - Probes hit poles and branches but not leaves.
  - Round leg capsules don't match the flat blade legs.
  - VISE 0.9.1 has no depth-tested world line, and GTA VI has no `DRAW_LINE` native.
  - The user agreed: "If we have to go back to a physical 3d beam that's fine as long as it can maintain its look", and "if we can stop the game's lighting and weather from affecting them".
- **Root cause of the 2026-12-19 emissive crash (not the archetype):**
  - `_tools\donor\le_led_diode_02_red.#dr`, and `le_strip_led_diff_01_fresnel.#dr` too, have their graphics section 16 bytes later than the system pointers say.
  - Read 16 bytes on, the vertex header is the standard layout (part table word 0 `0x4042`, `0x200` at +92, lo at +96, scale at +112). Positions then decode exactly to the LED's box (±0.0098 m).
  - The lost tail is padding (the lod1 index buffer ends at gfx 4784 of 4800).
  - The old `_vb_preserve_prefix` hack wrote a header shifted by 16 bytes, so `REQUEST_MODEL` crashed.
  - The `_wb_safe` hack was right: in a one-geometry model, `ball + 32 == g.desc`.
- **Fix (`tools/build_reaper_props.py`):**
  - `load_emissive_donor` detects the shift (word 0 doesn't name offset 128, but the word 16 bytes on does) and repairs it in memory. The file on disk stays as extracted.
  - The `_vb_preserve_prefix` hack is removed.
  - New `set_emissive_multiplier`. Shader 0 `0xb755d549` has 71 params. `EmissiveMultiplier` (`0x5EEBED48`) is at number block (`shader+8`) +8 +0x18, value 628; it is left at 628.
  - `reaper_sov_eye` (r 3.7 m) and `reaper_sov_beam` are now on the emissive shader.
  - Beam rod: 220 m × r 2.0 m (16 sides, 4 rings).
  - New texture `beam_red.dgtex` (255, 34, 46), key `0xFFFF9ACAC4B08831`. The existing 5 texture keys are unchanged.
  - `parts_gen.rs` gains `BEAM_SEG_LEN_M`.
  - Output checked by re-parsing:
    - beam: 80 verts, lod0/lod1, decodes to ±2.0 × ±110.0 m
    - eye: 176 verts, 3 clusters
    - EmissiveMultiplier 628 in both
- **Rust:**
  - `rig.rs` `apply_single_stream`: rods are laid end to end (no scroll), up to 6 × 220 m. The last rod is pulled back to end at the hit.
  - `config.rs`: `beam_rods` replaced by `beam_3d` (default true) and `beam_2d_glow` (default true). The old key is not read, so the installed ini's state doesn't matter.
  - `ui.rs`: with `beam_3d`, the overlay draws only the outer 8 of 14 passes, at 0.8 alpha (glow, no 2D white core). `beam_2d_glow = false` drops the 2D beam entirely.
  - `reaper.rs`: `light_beam_rod` removed (it only existed to stop the lit rods reading brown).
- **Build:** 0 warnings, 545,792 B, sha256 `ced8d9dff2ffe1b7…`.
- **Installed** (game closed):
  - `ReaperVI.asi`
  - `ReaperVI_assets\reaper_sov_{beam,eye}.{zdr,ztyp}` (beam zdr `c24cfd25…`, eye zdr `5b07fc0d…`)
  - `mods\textures\reaper_vi\beam_red.dgtex` (`00a4a67e…`)
  - All 38 other prop files and 5 textures are byte-identical to the installed ones.
- **Backup:** `backup\pre-emissive-20261220\`. It holds the asi (`7b7995af…`), the four beam/eye files, `ReaperVI.ini` and the watch-session log.
- **Rollback if `REQUEST_MODEL` crashes:**
  - Copy the backup's five files back.
  - Delete `mods\textures\reaper_vi\beam_red.dgtex`.
- **Not verified in game yet.** Risk: the first load of the repaired emissive donor.

## 2026-12-20 — Emissive crash, second cause: the donor's section split (Claude Code)
- **18:35:** the game crashed right after `rig: IS_MODEL_VALID=true … starting 33-part 640m … spawn`, before any `spawned part`. Log: `backup\ReaperVI-20261220-1835-emissive-crash.log`, with a perf hitch of 50 ms (ReaperVI) just before.
  - Rolled back at once from `backup\pre-emissive-20261220\` (asi `7b7995af…`, beam/eye files) and deleted `beam_red.dgtex`.
- **Real cause:** the previous entry's "16-byte graphics shift" was misread. The donor's section sizes were wrong, not its data.
  - `EMISSIVE_DR_FLAGS = (0xF3B, 0x12C1)` split the file as 3,888 B system + 4,800 B graphics.
  - A system pointer leads to `0xF38`, so the system part is really 3,904 B (`0xF40`) and the graphics part 4,784 B. The lod1 index buffer ends exactly at graphics 4,784.
  - The 2026-12-19 build read 16 bytes of system data as graphics.
  - My "repair" cut those 16 system bytes (`00000100010002000000010001000200`), leaving pointers at sys `0x820` and `0x830` dangling. Both crashed in `REQUEST_MODEL`.
- **Fix (`tools/build_reaper_props.py`):**
  - `EMISSIVE_DR_FLAGS = (0xF4B, 0x12B1)`.
  - `load_emissive_donor` reads the file as it is and checks its size.
  - New `check_resource_pointers` runs on the donor and on every exported `.zdr`, body parts included. It fails the build if any pointer lands up to 64 KiB past the end of its part. It flags `0x820`/`0x830` with the old split and passes the new one; all 21 parts pass.
  - `set_emissive_multiplier` now skips the 16-byte resource header (unused; it multiplier stays at 628).
- **Output:** beam and eye `.zdr` are version `0x1FB1`, 3,904 B system with the tail intact. They decode to the same shapes as before.
- **Build:** 0 warnings, 545,792 B, sha256 `84df2ff3b99b6b5f…`.
- **Installed again** (game closed):
  - asi
  - `reaper_sov_beam.{zdr,ztyp}` (zdr `92234b9e…`), `reaper_sov_eye.zdr` (`0555e950…`)
  - `beam_red.dgtex`
- **Backup and rollback:** as in the previous entry (`backup\pre-emissive-20261220\`).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.

## Pending (user's order, 2026-12-20)
1. **Verify the self-lit 3D beam in game** (previous entry). Then tune its look: rod radius, `EmissiveMultiplier`, 2D glow strength.
2. **Aiming projectors.**
   - Split the barrel faces out of `fc_clav` into `reaper_sov_proj_l/r`, pivoted at the barrel root (320 m figures: root centre (∓7.11, -6.58, -14.61), muzzle (∓7.47, -3.01, -19.97), axis (∓0.066, 0.519, -0.852)).
   - Slew them towards the aim point, and emit the beam from the rotated muzzle.
3. **Horn on landing and periodically while hunting.**
   - The code already sends `reaper_vi:audio` `horn` events: on the `Spawning` → `OrbitDescend` switch, and every 34 s in the phase at `reaper.rs` ~1609.
   - `scripts\reaper_vi_audio.luau` (2026-12-17) never logs its `"spatial XAudio2 bridge ready"` line in `vise.log`, so it most likely isn't loaded or `vise.audio` isn't there. Find out why.
   - Then add the horn to the hunt (`hunt_active`) on its own timer.

## 2026-12-20 — Self-lit beam verified in game; thinner and darker (Claude Code)
- **Verified in game:**
  - All 33 parts spawned, including the emissive `reaper_sov_eye` ×2 and `reaper_sov_beam` ×12. No crash, no fault. Log: `backup\ReaperVI-20261220-emissive-ok.log`.
  - DevBridge watch: 50 frames, 3 s apart.
  - The rods read solid red under storm light (not brown).
  - A rod is hidden by the front-right leg near the projector and reappears past it (engine depth, no drop-out).
  - A beam knocked the player down (Player target).
- **User:** "reduce the diameter of the beam a little and maybe make the colour a bit darker".
  - Frames f004/f013 also showed the 2D glow ballooning into a wide red cone when the beam passes near the camera.
- **Changes:**
  - Rod radius 2.0 → 1.4 m (`0.7 × height/320`).
  - `beam_red` (255, 34, 46) → (178, 14, 24). Same key `0xFFFF9ACAC4B08831`.
  - `ui.rs` with `rods_3d`: glow core width 1.35 → 1.0 m × S, aura ×9 → ×6, glow alpha 0.8 → 0.7.
- **Build:** 0 warnings, 545,792 B.
- **Installed (game closed):**
  - asi `e6c95f4265355b30…`
  - `reaper_sov_beam.zdr` `8b9690ae…` (the `.ztyp` is unchanged)
  - `beam_red.dgtex` `b5679a7c…`
- **Backup:** `backup\pre-thin-20261220\`.
- **Not checked in game yet.**

## 2026-12-20 — Aiming projector barrels (Claude Code)
- **User:** the beam is fine for now ("They can be improved upon at a later time"). Next: "the projectors being able to aim".
- **Thin/dark beam check (16:5x session):**
  - 33/33 parts spawned, no faults. Log: `backup\pre-aim-20261220\ReaperVI-thin-beam-session.log`.
  - Watch frames: thinner darker rods, clean occlusion. Up close the rod is a solid red tube, not a 2D cone.
- **Barrel geometry:** measured along the barrel axis from the FrontClav mesh at 320 m (scratchpad `proj\barrel_profile.py`).
  - For t < 0 the clavicle body has radius 4–8 m.
  - From t = 0.5 to 7.5 the barrel radius is 1.1–1.75 m (r_max 2.87 at t = 1). The muzzle ring is at t ≈ 7.
- **Builder (`tools/build_reaper_props.py`):**
  - Constants `BARREL_ROOT_320` (±7.11, -6.58, -14.61), `BARREL_TOWARD_320` (±7.47, -3.01, -19.97), cut t 0.6, max t 9.0, max r 2.6 (×height/320).
  - `split_projector_barrels` moves FrontClav triangles lying wholly in a barrel into `reaper_sov_proj_l` / `_r` (256 tris, 385 verts each). Their origin is the pivot on the axis at the cut.
  - The per-part export is now the nested function `export_body_part`.
  - The barrels share FrontClav's pose index (1), so the 14-bone anims are unchanged.
  - `parts_gen.rs` gains `PROJ_PART` [7, 8], `PROJ_PIVOT` (±14.287, -12.496, -30.217), `PROJ_AXIS` (±0.0558, 0.5535, -0.8310) and `PROJ_MUZZLE` (±15.049, -4.942, -41.558). The muzzle is the barrel tip + 0.5 m × S, 12.6 m from the pivot.
  - Body parts: 19 → 21. Models: 23. Entities: 35.
- **Rust:**
  - `rig.rs`:
    - `PROJ_L/R_ON_FCCLAV_M` replaced by `barrel_pivot_axis_local` and `muzzle_local`.
    - `projector_world_positions` and `apply_anim_pose` take `aim: &[[f32; 4]; 2]`. Barrel parts are placed with `aim[side] * bone.quat` about their pivot.
    - `PROJ_MAX_AIM_RAD` = 0.96 (55°).
  - `reaper.rs`:
    - New field `proj_aim` and new function `update_proj_aim`, run before the pose is applied.
    - Target: the hit point while Firing, `aim_center` while Charging, otherwise rest.
    - Shortest-arc rotation from the rest axis, clamped to 55°. Slews at 0.9 rad/s while tracking and 0.35 rad/s back to rest.
    - The beam and the projector-core orbs start from the turned muzzle.
- **Offline check (temporary `cargo test`, removed):**
  - At idle the barrels rest about 51° down, with the pivot about 100 m up at 640 m.
  - A ground target 500 m out and 20° outward needs 39.8°/40.2°; after the turn the axis misses by 0.0°.
- **Build:** 0 warnings, 550,912 B, sha256 `31a488ca4fd3003c…`.
- **Installed** (game closed): asi, `reaper_sov_fc_clav.zdr` (barrels cut out), and the new `reaper_sov_proj_{l,r}.{zdr,ztyp}`. `ReaperVI_assets` now holds 46 files; uninstall must also remove the 4 new ones.
- **Backup:** `backup\pre-aim-20261220\` (asi, `fc_clav.zdr`, session log).
  - Rollback: restore those two files and delete the 4 `proj_*` files.
- **Not verified in game yet.** Check whether a barrel turned 40–55° clips into the clavicle.

## 2026-12-20 — Projector aiming: move the whole lower arm, not just the barrel (Claude Code)
- **User report:** "the projector splits in half while aiming". The shared screenshot link served only a 6×5 px image, so the diagnosis was made offline from the mesh.
- **Cause:** found by renders made with PIL from `SovereignA_MDL.psk` (scratchpad `proj\islands.py`, `seam2.py`).
  - FrontClav is 3 mesh islands: one 864-tri arm per side and an 84-tri centre piece.
  - Each arm is jointed: a mount on the body, a hinge disc on the outboard side, then a collar, the lower arm and the barrel.
  - The first cut moved only the barrel (t ≥ 0.6 along its axis). So the collar and lower arm stayed fixed, and the arm visibly broke where the barrel turned.
- **Fix (`tools/build_reaper_props.py` `split_projector_barrels`):**
  - Each moved part is now the whole lower arm: the triangles with FrontClav-local z < `ARM_CUT_Z_320` (-9.3) and either |x| < `ARM_DISC_X_320` (8.3) or z < `ARM_DISC_BOTTOM_Z_320` (-12.5). `ARM_MIN_X_320` (2.0) keeps the centre island out. All values ×height/320.
  - Of those, only the piece joined to the barrel tip through shared mesh points is kept: 427 of the 430 candidate tris, 3 stray tris left on the mount.
  - Pivot = centroid of the arm's points within 0.6 m×S of its top (the top of the collar): (±11.487, -8.226, -19.126). The muzzle is 22.9 m from it.
  - `reaper_sov_proj_l/r`: 427 tris, 660 verts each. `reaper_sov_fc_clav`: 968 tris.
- **Rust:**
  - `reaper.rs` `update_proj_aim`: the muzzle sits off the pivot, so the turn is solved from the muzzle in 3 refining passes. Offline check: 0.00° miss for targets at 300–800 m.
  - `rig.rs`: `muzzle_local` is now public. `PROJ_MAX_AIM_RAD` is 0.79 (45°, was 55°), because the longer arm swings further. Far targets 35° to the side need about 50°, so the arm stops about 5° short there.
- **Build:** 0 warnings, 553,472 B, sha256 `be1fbe161d01bb52…`.
- **Installed** (game closed): asi, `reaper_sov_fc_clav.zdr`, `reaper_sov_proj_{l,r}.zdr` (the ztyps are unchanged).
- **Backup:** `backup\pre-aim-arm-20261220\` holds the barrel-only build (asi, the 3 zdrs) and its session log (no faults).
- **Verified in game by the user** ("I like that a lot more"): the arm turns as one piece.

## 2026-12-20 — Reaper horn: landing and hunting, scaled range, audio logging (Claude Code)
- **User:** "the iconic horn sound effect being added when it's landing, and periodically while it's hunting".
- **Findings:**
  - `scripts\reaper_vi_audio.luau` loads: `vise.log` line 182 shows "spatial XAudio2 bridge ready". The earlier note that it never loaded was wrong.
  - A DevBridge eval showed the audio path works:
    - `vise.audio.play_at("reaper_vi_audio/horn.wav", …)` returned id 56.
    - `vise.events.emit("reaper_vi:audio", {cmd="play", clip="horn", …})` was delivered to 1 listener.
    - vise-luau parses the plugin's JSON payload into a table (`plugin.cpp` `Runtime::on_host_event`).
    - `ViseHostApiV1` field order matches `vise.h`.
  - `horn.wav` is 16-bit stereo, 48 kHz, 8.66 s.
  - Likely reason it went unheard: near/far (260/2400 m) were not scaled for the 640 m Reaper, and the horn sounds 240 m up on the hull.
  - The arrival horn sounds at spawn, about 1,280 m above the ground.
- **`src/reaper.rs`:**
  - New `HORN_NEAR_M` = 450×S, `HORN_FAR_M` = 4000×S, `HORN_GAIN` = 1.5, `HORN_MIN_GAP_S` = 12.
  - New `sound_horn()`: emits the horn at the hull, shakes the camera within 650×S, logs `reaper: horn (<why>), N m from the player`, and sets `last_horn_t`.
  - The horn sounds at arrival (Spawning → OrbitDescend) and at landing (`landing_horn_done`, once the legs start to unfold, remaining ≤ 145×S).
  - A hunt's start sounds a horn if 12 s or more have passed since the last one.
  - While `hunt_active`, the horn repeats every 22–34 s. It no longer repeats every 34 s in all of patrol.
  - The UI horn button uses the same range and gain.
- **`scripts/reaper_vi_audio.luau`:** logs each horn (id, distance from the listener, near/far/vol) and up to 20 failed plays to `vise.log`.
- **Build:** 0 warnings, 554,496 B, sha256 `6120883a1c985a81…`.
- **Installed** (game closed): asi and script.
- **Backup:** `backup\pre-audio-log-20261220\` holds the previous script, the arm-aim asi and its session log.
- The game was closed by the user at 19:27:21, before the script copy at 19:27:31. It was not a crash.
- **Not verified in game yet.**

## 2026-12-20 — The real ME3 Reaper horn: a landing horn and 7 random hunting horns (Claude Code)
- **User:** the old clip was "not the correct sound". The reference was a YouTube video titled "Mass Effect 3 - Reaper Horn".
  - The old `horn.wav` was the Rannoch cinematic roar (`Play_cinedes_gth002_reaper_reveal_roar`).
  - Root cause: `map_hirc_events` collects every WEM in a bank, because it follows any id, parents included. So the event→WEM pairing behind the old pick was wrong.
- **Search:**
  - Name tables of all 3,229 non-LOC ME3 packages (scratchpad `horn\scan_names.py`, results in `hits.txt`).
  - Horn events found: `Play_env_cat002_reaper_horn_01..03`, `Play_env_kro002_reaper_horn`, `Play_lvlevnt_proear_reaper_walk_horn`, `Play_env_end001_reaper_horn*`, `Play_env_gth002_reaper_horn`, `Play_env_krogar_reaper_horn`, `Play_env_nor_dreams_reaper_horn`, `Play_env_end001_harbinger_horn`.
  - Horn streams found: `env_kro002_reaper_horn_01..03_wav`, identical to `source_reaper_vox_horn_2/5/4_wav`.
  - Each event's Bank property is an import (`Wwise_Cat002_Streaming`, `Wwise_ProEar_NonStreaming`). The bank exports are in `BioP_Cat002.pcc` and `BioP_ProEar.pcc`.
  - A strict walk (event → action target → container children that name the container as parent → sound → DIDX WEM; scratchpad `horn\walk.py`) gives 1 WEM per London event and 2 for the Earth event. Each decoded length equals the event's `DurationSeconds` (4.08/3.88/4.61 s; Earth 3.84 s).
  - The clips are 36 kHz, peak 0 dBFS, RMS -7.9 to -10.1 dBFS. The old roar was -17 dBFS.
- **User's choice:** all of them are good. "Horn 1" (`london_horn_01`) plays while landing; the rest play periodically while hunting.
- **`tools/resolve_me3_audio.py` `REAPER_AUDIO_PACK`:** `horn.wav` replaced by `horn_land.wav` plus `horn_hunt_1..7.wav` (sources listed at the top of this log).
  - Regenerated from the install: `resolve_me3_audio.py` → `_me3_reaper_extract\audio\final`. The md5s equal the clips the user approved.
  - The old roar was moved to `audio\old\`.
  - `setup_reaper.py` now expects 12 wavs.
- **`scripts/reaper_vi_audio.luau`:** clip `horn_land` plays the landing horn. Clip `horn` picks one of `horn_hunt_1..7` at random, never the same one twice running. Plays of both are logged.
- **`src/reaper.rs`:**
  - `sound_horn(clip, …)`.
  - Landing: `horn_land` once the legs start to unfold (remaining ≤ 145×S). The arrival horn at the Spawning → OrbitDescend switch was removed.
  - Hunting: `horn` at each hunt's start (if 12 s have passed since the last horn) and every 22–34 s while `hunt_active`. The menu's horn button also plays `horn`.
  - `HORN_GAIN` 1.5 → 1.0, because the new clips are about 8 dB louder.
- **Build:** 0 warnings, 554,496 B, sha256 `e701ea0f1dbd6879…`.
- **Installed** (game closed): asi, script, `horn_land.wav`, `horn_hunt_1..7.wav`. Removed `scripts\reaper_vi_audio\horn.wav`.
- **Backup:** `backup\pre-horns-20261220\` (asi, script, old `horn.wav`).
- **Not verified in game yet.**

## 2026-12-20 — Repo and setup script brought up to date, v0.2.0 (Claude Code)
- **User:** "update the entire repo", including the script that recreates and installs the whole mod from an ME3 LE and a GTA VI + VISE install.
- **`tools/build_reaper_props.py`:** new `--emissive-donor` option (the LED donor path was hard-coded). The description no longer says 320 m.
- **`setup_reaper.py`:**
  - Docstring rewritten for the current pipeline.
  - `EMISSIVE_DONOR_RPF_PATH` = `levels.rpf/levels/americas/props/lighting/am_lights_emitters.rpf/le_led_diode_02_red.#dr`. The OpenRAGE extract is byte-identical to `_tools\donor\le_led_diode_02_red.#dr`.
  - `extract_gta6_donor` now extracts 3 donors. `convert_reaper_assets` passes `--emissive-donor`.
  - `audio_pack_names()` reads `REAPER_AUDIO_PACK` (12 clips); it was a fixed list of 5.
  - `expected_model_count()` = the `BodyPart` entries in `src/parts_gen.rs` + 2 (23 today). `EXPECTED_DGTEX` = 6. The old checks expected 18/18/5.
  - Install removes clips that are not in the pack (the old `horn.wav`) and checks the counts dynamically.
  - `USER_AGENT` 0.2.
- **`README.md`:** rewritten for 640 m, the self-lit beams, aimable arms, horns, the 3 donors, the manual steps, the ini keys and uninstall.
- **`Cargo.toml`:** 0.1.0 → 0.2.0.
- **Verification:**
  - `setup_reaper.py --dry-run --non-interactive` detects ME3, GTA VI and vodka-win64.
  - Steps 2–5 were run from scratch with the local tools into the scratchpad `setup_work`: umodel export (50/50), audio (12 clips), OpenRAGE (3 donors), conversion ("Verified 23 .zdr + 23 .ztyp + 6 .dgtex").
  - The output is byte-identical to the installed mod: 46 props, 6 textures and 12 wavs. `src/parts_gen.rs`, `src/reaper_anims.bin` and `reaper_rig_meta.json` are unchanged.
  - `install_to_vodka` was run into a throwaway folder that has its own `data\ttdb`, so no junction was made. Result: 46/46 props, 6/6 textures, 12/12 wavs, old `horn.wav` removed.
- **Build:** 0 warnings, 554,496 B (v0.2.0).
  - Not installed yet, because GTA VI was running (PID 31092). The installed asi (`e701ea0f…`) is the same code labelled 0.1.0.
- While searching OpenRAGE's CLI, `openrage-gui.exe` was launched by mistake (a `find` picked it). The user saw the window open. It was closed by stopping that task. Only `openrage.exe` is called now.

## 2026-12-21 — Harbinger, 960 m, v0.3.0 (Claude Code)
- **User:** add Harbinger, "notably taller than the sovereign class reaper". The Destroyer comes much later, after Harbinger fully works. A picture of ME3's Harbinger was given as reference (six amber eyes with long horizontal streaks).
- **Source:** `HarbingerA_MDL` in `BioD_End001_900Facility.pcc` (umodel `-export -game=massl -png -psk <pcc> HarbingerA_MDL SkeletalMesh`).
  - 5,085 points, 9,316 triangles (Sovereign has 21,483), 38 bones, same raw height as Sovereign.
  - The skeleton is Sovereign's without the front-centre leg, so `SOV_Idle`/`SOV_Walk` apply directly, scaled by 1.5. The textures and materials are Sovereign's.
  - Muzzles and eyes are at the world positions of BioWare's own emitters (211–1,156 cm off the front plate). Their bone-relative values are wrong. Side pairs are averaged.
- **`tools/build_reaper_props.py`:** new `--class sovereign|harbinger`. Harbinger's props are `reaper_har_*`, its table is `src/parts_har.rs`, its metadata `reaper_har_meta.json`. New texture `har_eye` (`reaper_har_eye_amber_2719`). Both tables now hold a `ReaperModel`.
- **`src/model.rs` (new):** `CLASSES` sets each class's size, legs, projector cones, ranges and sounds.
- **`src/anim.rs`, `src/rig.rs`, `src/reaper.rs`:** the fixed 640 m scale is now a per-Reaper value; one controller per class.
  - Harbinger: 23 body parts, 3 fixed projectors (cones +0.34, 0, -0.34 rad), 8 beam rods each, 50 entities. Range 195–1,140 m.
  - Both can be out at once. The storm and the sounds stop only when the last one leaves. A second spawn turns aside if the other stands there, and they steer around each other (170 m × the sum of their scales).
- **`src/ui.rs`:** a banner per Reaper, menu buttons per Reaper, and Harbinger's amber eye streaks (seen from the front only, with one line-of-sight probe).
- **`src/config.rs`:** `hotkey_harbinger_vk`, default `0x72` (F3). F9 was the first choice, but it opens VODKA's performance overlay; VODKA uses F5–F11.
- **Sounds:** 10 new clips from `BioP_End001.pcc`: `har_laser_attack`, `har_laser_a`, `har_laser_b` (played together, as the ME3 events do) and `har_vox_1..7`. While hunting it picks horns or growls at random. The growls are about 12 dB quieter than the horns, so they play at gain 2.0. The user hasn't heard these clips yet.
- **`setup_reaper.py`:** builds both classes, `--harbinger-height`, 48 models, 7 textures, 22 wavs.
- **Checks outside the game:**
  - Sovereign's 46 props, 6 textures and `reaper_anims.bin` are byte-identical to the installed ones.
  - The setup script's extract and convert steps, run into the scratchpad, give the same 96 props and 7 textures.
  - Harbinger's shots clear its own leg capsules 98–100% of the time over the walk cycle (Sovereign 35–52%).
  - Rendered in the idle, walk and landing poses: feet within 7.1 m below ground level before IK.
- **Build:** 0 warnings, 570,368 B, sha256 `500deb3a2683bf03…`.
- **Installed** (game closed): asi, 96 prop files, 7 textures, script, 22 wavs. All compared equal to the build.
- **Backup:** `backup\pre-harbinger-20261221\` (asi, ini, log, assets, textures, script, wavs).
- **Not verified in game yet**, including Sovereign on the new code and the horns from 2026-12-20.
- **Pending:** in-game check of Harbinger and Sovereign, then both together. The Destroyer class only after that.

## 2026-12-21 — Harbinger's first in-game test: eyes and lens flare fixed (Claude Code)
- **User's session (18:24–18:31, asi `500deb3a…`):** Harbinger spawned with F3 (50/50 parts in 3 s), landed, walked, hunted and fired all three projectors. Sovereign (F8) was then out at the same time. No warnings in `ReaperVI.log`, no crash dump and no Windows error event. The horns and growls played (`vise.log`), but the user hasn't commented on them.
- **User's picture:** the eye streaks were flat tan bars and no glowing eyes were visible. The user pointed out that ME3's streaks are lens flare.
- **Cause (eyes):** `make_projector_core_mesh` winds its faces inwards (0/288 outward), so the game culls the near side and the hull hides the far side. The eyes were not buried (0.3–0.7 m off the plate) and `har_eye` was being read. The earlier winding check covered only the body parts.
  - Sovereign's projector cores have the same fault and have only ever been seen as the overlay's orb. They are unchanged, because the user approved that look.
- **Cause (flare):** the overlapping passes were too thick and too opaque, and their profile had no taper.
- **`tools/build_reaper_props.py`:** `make_projector_core_mesh(outward=)`, used for Harbinger's eyes and cores. The eyes are now round, 1.0 instead of 0.8 radius (at 320 m), and peach-white `(255, 214, 160)`.
- **`src/ui.rs`:** `draw_eye_streak` replaced by `draw_eye_flare`: an amber halo and a thin 16-pass tapering streak, 150 m half-length at 960 m. It keeps at least 7% of the screen width and dims with distance.
- **`src/reaper.rs`:** `world_los` split out of `has_los`. Harbinger's legs hide each eye separately, and the glow eases in and out.
- **Checks outside the game:** eyes and Harbinger's cores 288/288 faces outward. The flare was simulated on the user's picture and compared with the ME3 reference.
- **Build:** 0 warnings, 571,392 B, sha256 `32f390e93f41dfc4…`.
- **Installed** (game closed): asi, `reaper_har_eyes.zdr`, `reaper_har_core.zdr`, `har_eye.dgtex`.
- **Backup:** `backup\pre-harbinger-eyes-20261221\` (those files, plus the session's logs).
- **Not verified in game yet:** the new eyes and flare.
- **Pending:** that check, and the user's verdict on Harbinger's sounds. The Destroyer class only after Harbinger is fully approved.

## 2026-12-21 — Harbinger's eyes and flare approved in game (Claude Code)
- **User:** "looks great", after a session on asi `32f390e93f41dfc4…` (log ends 18:59:13): Harbinger spawned (50/50 parts), landed, and was despawned after about 3.5 minutes. No warnings or errors.
- The user hasn't commented on Harbinger's growls and laser sound.
- **Pending:** commit and push v0.3.0 when the user asks. Then the Destroyer class.

## 2026-12-21 — v0.3.0 pushed and zipped (Claude Code)
- **User:** "push the latest to github, and package it in a zip".
- Committed to `main` and pushed to `origin` (code and notes only; the assets are git-ignored).
- `G:\Game Modding\ReaperVI-v0.3.0-installed.zip`: a personal copy of the installed mod (asi `32f390e93f41dfc4…`, 96 props, 7 textures, audio script, 22 wavs). It contains ME3-derived assets, so it must not be shared.
- **Pending:** the Destroyer class, when the user says so.

## 2026-12-21 — Solid bodies and building impacts, v0.4.0 (Claude Code)
- **Asked for:** the user noticed Harbinger passing through buildings, and wants the whole body solid "incase I decided to crash things into them".
- **Cause:** every part was spawned with collision disabled (`rig.rs`), and the props still carried the donor camera's small shapes.
- **Collision format (donor `Prop_Am_Camera_Action_01a.#dr`, system offsets):** composite at drawable `+0xC8` (0x36A0), 16 children. Pointers: children `+0x70`, transforms `+0x78`/`+0x80` (64 B each), flags `+0x88` (16 B each), name table `+0x90` (child `+0x18` hash to index), `+0xA0` (0x3DC0: its own min/max/centre). Box = type 3, 0x70 B. The full layout is in the header of `tools/collision_boxes.py`.
  - **Not rebuilt:** the quantisation scale at 0x3DC0`+0x30`/`+0x40` and the 31 nodes it points to at 0xD50 still describe the donor. Their meaning isn't confirmed. If solid parts are hit only in places, or not at all, look there first.
- **Props:** new `tools/collision_boxes.py` fits 16 oriented boxes per body part, and `make_solid()` in `build_reaper_props.py` writes them over the donor's 16 shapes in place (hashes kept, flags `0x3E` / `0x2007F33E40` copied from donor child 2). 43 `.zdr` files changed (21 Sovereign, 22 Harbinger); the other 53 props and all textures are identical.
- **Code:** new `src/buildings.rs` (leg impacts, footholds on roofs up to 18 m x scale, turning away from towers). `natives.rs`: `probe_los` no longer tests objects (mask 16), so beams and sight lines don't hit the Reapers. `rig.rs`: only cores, eyes and rods have collision disabled; parts now wait at least 450 m above the player while spawning (Sovereign's waited at 150 m). `config.rs`/`ui.rs`: `solid_body` and `buildings`, both on by default.
- **Backup:** `backup/pre-solid-20261221/` (asi `32f390e9…`, ini, log, all 96 props).
- **Installed:** `ReaperVI.asi` 577,536 B, sha256 `6bdc840b59c300bbfabeda271fd30614cf3522bcc60e3e8a1124980eea4466cb`, 0 warnings, plus the 43 props.
- **Checked offline:** the collision read back from all 43 generated files is well formed, and every mesh vertex lies inside a box. The boxes stand 1-2 m off the legs and 3-9 m off the hull on average, more at the hull's corners.
- **Not checked in game yet:** whether the game accepts the shapes, whether vehicles hit them, and all the building behaviour.
- **Pending:** the in-game test, one Reaper first. Commit only when the user asks. Then the Destroyer class.

## 2026-12-21 — First solid-body session, lookup tree rebuilt (Claude Code)
- **User:** "so far so good", and "they're certainly solid to impacts, I crashed my heli into them a bunch of times". Both Reapers out together, no crash, no warnings.
- **Found through DevBridge (read-only probes):**
  - Shape-test rays (masks 16 and -1) went through all 22 Harbinger parts, although vehicles collide with them and the engine reports physics on and collision enabled.
  - No leg hit a building all session. Map collision is loaded only about 150-250 m around the player, and not at all while flying at 237 m, so far legs have nothing to hit.
- **Tree format (composite `+0xA0`, donor 0x3DC0, nodes at 0xD50):** decoded and matched against all 16 donor shapes. 31 depth-first nodes of 16 B: i16 min[3], i16 max[3], then (subtree node count, 0) or (child index, 1). It is documented in `tools/collision_boxes.py`. This replaces the "not rebuilt" note in the previous entry.
- **Fix 1:** `collision_boxes.py` now rebuilds the tree (`_build_tree`, `_write_tree`). Offline check of all 43 files: every box inside its leaf, every leaf inside its parents, all 16 shapes present. That rays now hit is a hypothesis until tested.
- **Fix 2:** `buildings.rs` `load_collision` calls REQUEST_COLLISION_AT_COORD for every foot each tick while patrolling, and logs every 20 s how many feet have map collision (HAS_COLLISION_LOADED_AROUND_POSITION `0xEC63BA54940423B9`). Whether the game honours it at distance is untested. If not, try SET_ENTITY_LOAD_COLLISION_FLAG `0x12B7F8D164611CE5`.
- **Backup:** `backup/pre-tree-20261221/` (first v0.4.0 asi `6bdc840b…`, log, 96 props).
- **Installed:** `ReaperVI.asi` 579072 B, sha256 `a91299029d19592ff296b629859de2e6795f181694ebe9878c89d3862ea40f63`, 0 warnings, plus the 43 props.
- **Pending:** in game: shoot a leg, crash a helicopter again, walk one through a built-up area. Then low roofs and tower steering, which nobody has seen working yet.

## 2026-12-21 — Legs no longer count themselves as buildings (Claude Code)
- **User:** "shooting the legs hit them, it certainly seems like the legs are exploding at the joints". The rebuilt lookup tree is confirmed: bullets and shape-test rays now hit the parts.
- **Cause of the joint blasts:** the parts are filed under shape-test mask 1 (map), like buildings, so `leg_impact` hit the Reaper's own legs. Map hits also report an entity, so an empty handle doesn't mean "building". Most of the 33 logged impacts, and probably all beyond about 250 m, were this.
- **Fix:** `natives.rs` keeps the handles of all solid parts (`OWN_PARTS`, filled and cleared by `rig.rs`), and `probe_mask` carries on past any hit on one. Beams, sight lines, footholds and tower checks use it too. `get_ground_z` now uses the same probe instead of GET_GROUND_Z, which might return a solid foot; the two agreed at every point sampled on this build.
- **Distant map collision:** REQUEST_COLLISION_AT_COORD did nothing (two requested points at 280 m and 450 m stayed empty over 25 calls, like two unrequested ones; feet reported 0/5 most of the time). Removed. The `_lo` leg parts now get SET_ENTITY_LOAD_COLLISION_FLAG `0x12B7F8D164611CE5` instead. **Untested**; the "map collision around n/N feet" log line shows whether it works.
- **Backup:** `backup/pre-own-parts-20261221/` (asi `a9129902…`, log). Props unchanged.
- **Installed:** `ReaperVI.asi` 581120 B, sha256 `1cd83102d65799ef77d98e8124b99512f8cc155a790beffbcb1409f270a607c9`, 0 warnings.
- **Pending:** in game: no blasts at the joints, impacts in nearby buildings, beams and eye glow still right, feet on low roofs, steering round towers.

- **Zip:** `G:\Game Modding\ReaperVI-v0.4.0-installed.zip`, a personal copy of this installed build (asi `1cd83102…`, 96 props, 7 textures, audio script, 22 wavs), at the user's request. It contains ME3-derived assets, so it must not be shared. Rebuild it if testing changes the build.

## 2026-12-22 — Destroyer class: preliminary survey (Claude Code)
- **User:** start on the Destroyer, the ME3 variant **without** the cannon on its back. It should be canon size and more nimble than Sovereign and Harbinger. Pay attention to where its laser projector and head are. The user is at work, so nothing was built, installed or tested in game.
- **Source:** the "NKDa" (naked, no cannon) Destroyer is the same in `BioD_Gth002_999Reaper.pcc`, `BioD_Kro002_875Reaper.pcc` and `BioD_End001_780APCArrival.pcc` (same export sizes). It is split into 4 skeletal meshes that share one 200-bone skeleton:
  - `RPR_BOS_NKDa_MDL`: body, shell and head. 20,987 points, 39,405 triangles. Materials Shell, Head, Leg and `RPR_BOS_Emis_MAT_1a` (504 self-lit triangles).
  - `RPR_BOS_Leg_F_NKDa_MDL`, `RPR_BOS_Leg_R_NKDa_MDL`: front and back leg pairs, about 20,880 points and 39,192 triangles each.
  - `RPR_BOS_Tubes_NKDa_MDL`: 1,760 points of cabling.
  - Textures `RPR_BOS_{Shell,Head,Leg,Foot}_{Diff,Norm,Spec}` (Leg 4096², the rest 2048², from `CharTextures5.tfc`).
- **Export:** `umodel_64 -export -game=massl -png -psk -path=<CookedPCConsole> BioD_Gth002_999Reaper.pcc <mesh> SkeletalMesh` into `_me3_reaper_extract\umodel_out\BioD_Gth002_999Reaper\`. Animations: a whole-package `-export -nomesh -notex` of `BioD_Kro002_875Reaper.pcc` gives `AnimSet\BioAnimSetData_5.psa` and `AnimSet\RPR_BOS_Kro002.psa`, copied to `_me3_reaper_extract\umodel_out\BioD_Kro002_875Reaper\AnimSet\`.
  - `BioAnimSetData_5`: `CB_Idle` (5.00 s), `CB_Walk` (5.00 s), `CB_WalkStart` (2.50 s), `CB_WalkStop` (2.17 s), `CB_Fire` (2.17 s), `CB_OpenMouth` (1.00 s), `CB_OpenMouthPose`, all at 30 fps.
  - `RPR_BOS_Kro002`: `CB_TurnRight` (20 s), `HoldLeft`, `HoldRight`, `Idle_Left2Right`, `Idle_Right2Left`, `CB_Idle2HoldLeft`, `StompLeft_1/2/C`, `StompRight_1/2/C` (2.57 s each).
  - The PSAs leave out 113 helper bones (`*_adj`, wires, `GunProcedural`, claws, feet). Those keep their bind-pose local transform; the FK in `renders\destroyer\scripts\anim.py` does this.
- **Layout (ME3 cm, front = −X, Z up):**
  - Size: 168 m tall in bind pose and 157.5 m in `CB_Idle`; 82 m long, 115 m wide at the feet. The ME codex gives 160 m, so the native mesh is canon size: a height of 160 m means a scale of about 1.0 against ME3, and `scale()` = 0.5 against the 320 m constants. Sovereign's and Harbinger's native meshes are 2,001 m and 1,999 m.
  - Four legs (FrontL/R, BackL/R), each ending in a three-claw pincher.
  - The shell rises up and back to the 168 m tip. The **head** (`Head` bone, (−3533, 0, 5179) in bind pose) is the long lobe low at the front, between the front legs, with face plates and a mouth of five claws hanging below it.
  - **Laser projector:** the `Emis` triangles form a ring-shaped emitter about 4 m across and 5 m tall, deep in the lower front of the head at (−4369…−3967, ±309, 5051…5581). It sits on the `Gun`/`GunProcedural` bones ((−4126, 0, 4746) in bind pose). It is not visible from outside in any pose rendered.
  - Ray test at `CB_Fire` frame 40, from the emitter's centre: rays straight ahead (yaw 0, pitch −30° to +15°) leave the head without a hit; rays 10° to the side hit the head within 1.8–3.5 m. So the beam leaves through a narrow vertical slit on the head's centre line, and it fires straight ahead of the head.
  - `CB_Fire` lunges the head forward and down. The `Gun` bone moves from (−4072, 0, 5360) to (−5037, 0, 4592) at frame 40, then back by frame 60.
  - Mesh sockets: `Socket_Gun` on `Gun` (0, 0, 0); 8 `Projectile*` and 8 `ProjectileLow*` sockets on `Head` (missile points; not needed for the beam).
- **Walk:** `CB_Walk` has no root motion. The two lowest feet move backward at a median of 20.4 m/s (p25 9.2, p75 26.6) at native size and speed. Sovereign walks at about 3.4 m/s at 640 m. The pincher tips stay 6.4–30 m above Z = 0, so the foot points for IK must come from the claw or `*_Foot` bones, not `*_PincherTip`.
- **Renders** (untextured lighting with texture colours sampled per triangle): `G:\Game Modding\_me3_reaper_extract\renders\destroyer\`: `dest_front_side.png`, `dest_34.png`, `dest_anims.png`, `dest_head.png`, `dest_fire.png`, `dest_projector.png`, `dest_size.png`; the scripts are in `scripts\`. Sent to the user.
- **What the code needs (plan):**
  1. **Builder:** `--class destroyer` in `tools/build_reaper_props.py`. Merge the 4 meshes, split them into rigid parts by weighted bone (head, gun, face plates, mouth claws, shell, the 4 legs × base/mid/tip/pincher), and write `src/parts_des.rs`. Reuse the textures, `make_solid` collision and the projector-core and beam props.
  2. **Animation:** `anim.rs` assumes Sovereign's 14-part `Pose14` bank, its 5 leg chains and `SOV_*`. The Destroyer needs its own bank (part count, leg chains, foot offsets) baked from `CB_Idle`, `CB_Walk`, `CB_Fire` and the Kro002 stomps and turns, plus a landing pose.
  3. **Class entry:** `DESTROYER` in `model.rs` with legs FL/FR/BL/BR, one fixed projector at the emitter centre aimed along the head's forward axis, and `CB_Fire` played as the charge (head lunge, then the beam). Nimbleness: walk at the measured zero-slip speed instead of the scaled Sovereign speed, a turn rate several times higher, a shorter charge than `CHARGE_S` = 2.8 s and a shorter minimum range. A hotkey that VODKA doesn't use (F5–F11 are taken).
  4. **Sounds:** find the Destroyer's own laser and horn events (Rannoch `gth002`, Tuchanka `kro002`).
- **Pending:** the user's verdict on the renders and on canon size (160 m), then step 1. ReaperVI v0.4.0's in-game test and the VODKA/VISE update check are still outstanding.

## 2026-12-22 — Destroyer class built and installed (Claude Code)
- **User:** "go ahead and start building the Destroyer" (the no-cannon NKDa variant from the survey above: canon size, more nimble, projector and head placed right; pictures as it goes). The user is at work, so this is **not yet checked in game**.
- **New files:**
  - `tools/build_destroyer.py`: the Destroyer's builder, called by `build_reaper_props.py --class destroyer` (profile `reaper_des`, 160 m, `parts_des.rs`, `reaper_des_meta.json`, `reaper_des_anims.bin`). `--destroyer-dir` names umodel's output folder (default `_me3_reaper_extract\umodel_out`).
  - `tools/preview_destroyer.py`: renders the built parts posed by the baked bank, placing them exactly as the plugin does (`pose.pos + rot(pose.quat, v)`). `DES_PREVIEW_ONLY=1` stops the builder after the bake and writes `des_preview.pkl` to `--dgtex-out`.
  - `src/parts_des.rs` (generated), `src/reaper_des_anims.bin` (generated, git-ignored: ME3-derived), `reaper_des_meta.json`.
- **Builder (`build_destroyer.build`):**
  - Merges the 4 NKDa meshes (one 200-bone skeleton, checked identical) and skips the LOD materials. Turns everything 180° about Z (ME3 builds it facing −X) before the usual UE3 → RAGE mapping.
  - 14 pose slots, the same count as Sovereign's bank: 0 body (`Pelvis`), 1 head (`Head`, which carries the whole shell), then hip/up/lo per leg = `LegBase`/`LegMid`/`LegTip` for FL 2–4, FR 5–7, BL 8–10, BR 11–13. Every other bone (face plates, mouth claws, `GunProcedural`, pinchers, pistons, cables) is folded rigidly into the nearest slot bone above it, in its `CB_Idle` frame 0 shape. A triangle goes to the slot most of its corners belong to.
  - Each slot is exported once per ME3 texture (shell, head, leg, foot), because a prop has one diffuse and the shell and foot UVs tile past 0..1: 34 body parts, e.g. `reaper_des_shell_head` (11,612 tris, reaches 110.7 m from the head bone; under `CLUSTER_SAFE_M` = 118, no split needed), `reaper_des_head_head` (21,159 tris), `reaper_des_foot_fl_lo` (10,652 tris). Lower legs end in `_lo` so they get load collision. 16 collision boxes per part (`make_solid`); 48 leg capsules (4 per leg slot).
  - **Projector:** the 504 `Emis` triangles become `reaper_des_projector_glow` (self-lit, double-sided, on the head) at (0.06, 6.63, −4.89) m in the head's frame. The muzzle is 3.3 m further forward at the slit's lip, (0.06, 9.94, −4.89), axis +Y (straight ahead of the head): one fixed `GunMount` (`part: None`, `pose_idx` 1).
  - Core `reaper_des_core` (r 1.48 m) and beam rod `reaper_des_beam` (r 0.56 m, 220 m segments).
  - **Animation bank, format RVI3:** RVI2's header plus `fire_n`, the height (160.0) and the 5 leg chains (up slot, lo slot, ankle −1, foot offset at 320 m; entry 0 is a copy of FL, unused). Then landing, `CB_Idle` (50 frames at 10 fps), `CB_Walk` (50 frames with per-frame zero-slip speed), 6 stomps, `CB_Fire` (22 frames). 48,688 B.
    - Feet = the lowest pincher points at idle frame 0; the ground is set to the lowest of them (FL rests 2.14 m up in `CB_Idle`).
    - Walk speed: median backward speed of planted feet, 17.65 m/s on average (its canon pace). `CB_Walk` carries the body 1.23 m higher than `CB_Idle`, so the walk is lowered by that much; planted feet then sit at −0.31…0.13 m.
    - Landing pose: idle frame 0 with each `LegBase` swung 34° about the forward axis (legs hang below the body while it descends).
  - Textures: 8 new `.dgtex` (shell/head/leg/foot × diffuse 2048² BC1 sRGB + normal 1024² BC1): `reaper_des_shell_diff_98031` `0xFFFD490FC83E4761`, `reaper_des_shell_norm_20675`, `reaper_des_head_diff_3875`, `reaper_des_head_norm_1760`, `reaper_des_leg_diff_28162`, `reaper_des_leg_norm_28597`, `reaper_des_foot_diff_39433`, `reaper_des_foot_norm_14970`. No spec-map lights: its materials set `Emissive_color` to 0,0,0. `build_dgtex_suite(destroyer_tex=…)` adds them; keys come from names, and the 7 shared textures came out byte-identical to the installed ones.
- **Plugin:**
  - `anim.rs`: one `AnimBank` per skeleton (`anim::sovereign()` reads `reaper_anims.bin` (RVI2) with the old constant chains; `anim::destroyer()` reads RVI3). The samplers, `foot_tips_local`, `apply_foot_3d_ik` and `check_stomp` are now `AnimBank` methods. New `sample_fire` / `fire_duration_s`. Sovereign's and Harbinger's numbers are unchanged (base walk 1.70 m/s at 320 m, same chains, same scale).
  - `model.rs`: new per-class fields `anims`, `planted_z_320` (0.675; Destroyer 2.4), `walk_rate` (`None` = old `patrol_speed_mps` rule; Destroyer `Some(1.0)` = its canon pace × `patrol_speed_mps`/2.4), `turn_rate` (1; Destroyer 4), `charge_s`/`fire_s` (2.8/4.8; Destroyer 1.4/3.4), `range_max_320` (380; Destroyer 720, i.e. 360 m), `spine_lights` (Destroyer off). `DESTROYER` = 2, `CLASS_COUNT` = 3; gun "M", cone straight ahead, `hunt_offset` 0, `range_min_320` 70, `swing_aside_320` 90, clips `horn` / `beam_sweep` for now.
  - `reaper.rs`: `CHARGE_S`/`FIRE_S`/`RANGE_MAX_320` became per-class (`Projector.charge_s`/`fire_s`, `class.range_max_320`). New `graft_fire_head`: while a projector charges, the head plays `CB_Fire` up to its firing pose (frame 40 of 65) as the charge completes, holds it through the burst, then plays out; only the head's motion relative to the body is used, so it rides on the walk. Turn caps × `turn_rate`; spine lights only if `spine_lights`.
  - `rig.rs`: parts ending `_glow` never collide (like `_eyes`).
  - `config.rs`/`lib.rs`: `hotkey_destroyer_vk`, default `0x70` (**F1**). F5–F10 are VODKA's, F4 Kerosene's menu, F6 Phone2D, F8 Sovereign, F3 Harbinger.
- **setup_reaper.py:** `extract_me3_destroyer` (the 4 meshes from `BioD_Gth002_999Reaper.pcc`, and a whole-package `-nomesh -notex` export of `BioD_Kro002_875Reaper.pcc`), a third conversion run with `--destroyer-dir`, `--destroyer-height` (160), `EXPECTED_DGTEX` 15, and the Destroyer anim bank in the check.
- **Build:** `cargo build --release --offline`, 0 warnings, `reaper_vi.dll` **641,024 B**, SHA-256 `a41983fbf269c408…`.
- **Backup:** `backup/pre-destroyer-20261222/` (asi `1cd83102…` 581,120 B, `ReaperVI.ini`, `ReaperVI.log`). Nothing else was overwritten.
- **Installed** (game closed): `plugins\ReaperVI.asi` (`a41983fb…`), 72 files `plugins\ReaperVI_assets\reaper_des_*.{zdr,ztyp}` (36 models, 42.6 MB), 8 `mods\textures\reaper_vi\des_*.dgtex`. Uninstall: remove those 80 files and restore the asi from the backup.
- **Checks done offline:** the leg-chain foot points from the bank land at z = 0.04/−0.00/0.03 m at idle (FL 2.14 m by design of `CB_Idle`). Renders of the built parts posed by the baked bank (idle, walk, fire, landing) were sent to the user: `built_idle.png`, `built_fire.png`, `built_walk.png` in the session scratchpad `dest\`.
- **Not verified in game.** To check when the user is back: press **F1**; the log should show `rig: spawned part[..] reaper_des_*` for 34 parts + core; then the landing, the walk (feet pinned, no sliding), the turn rate, the beam leaving the head's slit, the head lunge on charge, and building impacts.
- **Pending:** in-game test of the Destroyer, then its own sounds (Rannoch `gth002`, Tuchanka `kro002` laser and horn events). ReaperVI v0.4.0's in-game test and the VODKA/VISE update check are still outstanding.

## 2026-12-22 — Destroyer: opening face plates and moving mouth claws (Claude Code)
- **User:** sent an ME3 still of the Destroyer's front: "the part circled in red is the actual "head" where it would see from while the part circled in yellow is obviously where the laser projector is stored under the panels", then "Yes please. If we're going to do it we're better doing it right." The user is at work, so this is **not yet checked in game**.
- **Cause:** the skeleton agrees with the user. The yellow area is four armoured face plates (`Top{L,R}_FacePlate_Tip`, `Bottom{L,R}_FacePlate_{Shoulder,Elbow,Tip}`) over `Gun`/`GunProcedural` and the `Emis` emitter. The red area is `mouthBase` with five three-segment claws (`{Center,TopL,TopR,BottomL,BottomR}_MouthClaw{Base,Elbow,Tip}`). The first build folded all of them rigidly into the head, so the plates never opened (the beam left through their closed seam) and the claws never moved. Measured on `BioAnimSetData_5.psa`:
  - The plates don't move in `CB_Idle`, `CB_Walk` or `CB_Fire`. ME3 opens them with the separate pose `CB_OpenMouthPose`: the top plates translate 9.3 m and turn 12.6°; the bottom plates' elbows turn 141° and their tips move 10.1 m.
  - The claws move in every clip: up to 33° in `CB_Idle`, 24° in `CB_Walk`, and 37–40° at the elbows in `CB_Fire`.
- **Builder (`tools/build_destroyer.py`):**
  - `SLOTS` now has 38 entries: the same 14, then 14–21 the plates (`plate_tl`, `plate_tr`, `plate_{bl,br}_{sh,el,tip}`) and 22–37 the mouth (`mouth`, `claw_{c,tl,tr,bl,br}_{base,elbow,tip}`). `HEAD_KIDS` = 14..37, `PLATE_SLOTS` = 14..21.
  - New open clip, 11 frames: every `FacePlate` bone (the vertex-less hinges included) has its local rotation slerped and its translation lerped from `CB_Idle` frame 0 to `CB_OpenMouthPose`, then FK. So each plate swings about its own hinge rather than sliding in a straight line. New `Skeleton.local()` and `fk(override=…)`, and a `qslerp` helper.
  - **Bank format RVI4:** RVI3 plus, after the leg chains, `u32 open_n, u32 n_kids, n_kids × u32, u32 n_plates, n_plates × u32`, and the open clip's poses at the end. Every pose has 38 slots. `src/reaper_des_anims.bin` is 143,188 B, SHA-256 `266104816b1e39dd…`.
  - New parts, 27 (34 → 61 body parts; 63 models with the core and beam):
    - Plates: `reaper_des_shell_plate_tl`/`_tr` (560 tris each), `reaper_des_shell_plate_bl_tip`/`_br_tip` (640), and `reaper_des_{head,leg}_plate_{bl,br}_{sh,el}` (80 to 788).
    - Mouth: `reaper_des_head_mouth` (1,998) and 15 `reaper_des_head_claw_*` (756 to 1,742).
    - `reaper_des_leg_head` (the plates' leg-textured triangles, formerly on the head) is no longer made.
  - **Muzzle:** it now sits at the emitter's front face rather than the closed plates' seam. The emitter centre is at (0.06, 6.63, −4.89) m in the head frame and its front face is 1.89 m ahead. The head's own geometry reaches 1.93 m ahead within 1 m of the axis (the housing rim), so the muzzle is at (0.06, **8.86**, −4.89), 1.08 m further back than before, with axis +Y.
- **Plugin:**
  - `anim.rs`: `Pose14` became `Pose` = `[PartTransform; POSE_SLOTS]` with `POSE_SLOTS` = 40. A bank fills its own slot count (`read_pose(b, o, n)`), and the rest stay at the identity (`PartTransform::default()` is now the identity quaternion, not all zeros).
    - `parse` reads RVI2, RVI3 and RVI4. `AnimBank` gained `open`, `head_kids`, `plates` and `sample_open(u, s)`.
    - New `PartTransform::relative`, `compose` and `lerp`.
    - Sovereign's RVI2 bank (14 slots) parses as before.
  - `reaper.rs` `graft_fire_head`:
    - Before the head moves, it takes each head child relative to the head, blends the claws toward `CB_Fire`'s by `fire_anim_w`, and poses the plates from the open clip at `smoothstep(plates_open)`. It then grafts the head as before and puts the children back on the moved head.
    - New field `plates_open` (reset in `start_spawn`): it rises over `PLATES_OPEN_S` = 0.8 s while a projector charges or fires, so the plates are fully open well inside the 1.4 s charge, and falls over `PLATES_CLOSE_S` = 1.6 s after the burst.
    - Sovereign and Harbinger have no fire clip, so the function returns at once for them, as before.
  - First unit tests (`anim::tests`), passing via `cargo test --release --offline --lib`, 2/2:
    - Sovereign's bank parses with no head children, no open clip and no fire clip, and its slots 14+ stay at the identity.
    - The Destroyer bank has 24 head children, 8 plates and 11 open frames. Each plate starts the open clip exactly where it sits in idle (< 1 cm), so it doesn't jump, and each one really moves (more than 0.5 m or 5°; the bottom shoulders turn 8.6°). Every head child stays within 40 m of the head in `CB_Fire`.
- **Previews (`tools/preview_destroyer.py`):** reads RVI4. New kinds `open` (the open clip) and `firing` (a `CB_Fire` frame with the plates fully open, as the plugin shows it). An optional 5th field `half_m` gives a close-up around the muzzle, and the textures are sampled at 1024². The ground band is skipped when it's off-screen. Sent to the user: `plates_1.png` (closed, half open, firing from the front, firing at 40°) in the session scratchpad `dest\`.
- **Beam clearance (scratch `beamclear.py`):** in all 22 firing frames with the plates open, no Destroyer vertex comes within 25 m of the beam axis from the muzzle out to 120 m. The nearest is the FL lower leg at 25.4 m. Only the emitter and its rim sit within 0.6 m, behind the muzzle.
- **Build:** 0 warnings. `reaper_vi.dll` is **742,400 B** (+101 KB, mostly the bigger embedded bank), SHA-256 `13b5a105245985c0…`.
- **Backup:** `backup/pre-plates-20261222/` holds the previous `ReaperVI.asi` (`a41983fb…`, 641,024 B) and the 72 previous `reaper_des_*` props.
- **Installed** (game closed): `plugins\ReaperVI.asi` (`13b5a105…`) and 126 `plugins\ReaperVI_assets\reaper_des_*.{zdr,ztyp}` (63 models, 60.9 MB), all hash-checked against the build output. The stale `reaper_des_leg_head.{zdr,ztyp}` were removed. The 8 `des_*.dgtex` came out byte-identical and were left alone. Uninstall: remove the 126 props and the 8 textures, and restore the asi from `backup/pre-destroyer-20261222/`.
- `setup_reaper.py --dry-run --non-interactive` passes. Its model count comes from `parts_des.rs`, so it now expects 63 Destroyer models (111 in all). README updated: 61 parts, 63 models, plates and claws.
- **Not verified in game.** To check: press **F1**. The log should show 61 `reaper_des_*` parts plus the core. Then watch for: claws moving in idle and walk; plates swinging open in the first 0.8 s of each charge, exposing the red emitter; the beam leaving the emitter; plates closing about 1.6 s after the burst; and no plate or claw left behind while it walks or turns.
- **Pending:** that in-game test; the Destroyer's own sounds; ReaperVI v0.4.0's in-game test and the VODKA/VISE update check.

## 2026-12-22 — Destroyer in-game test (autonomous), beam fixes, tower avoidance rework (Claude Code)
- **User:** asked for an autonomous in-game test (launch through `vodka-launcher.exe` → its PLAY button, wait for the shader cache, Enter on the grey "ACCOUNT PICKER / PLAYER" screen, W to take control). Mid-test they asked: "I think we need to make sure they can see large buildings and just completely avoid them, and are the claws supposed to be rigid while it walks?"
- **Driving the game:**
  - VODKA v0.9.0 launcher. PLAY is at client (1190, 990) in the 1361×1029 launcher window. The game window is process `vodka`, titled "Americas".
  - **Plain virtual-key events aren't reliable here.** An Enter sent as a VK press was ignored twice, and the user had to press it themselves. `um win drive --proc vodka "focus" "scanmode on" "hold 0x0D 150"` worked every time once the grey screen had been up for a few seconds; earlier presses are dropped. W (`hold 0x57 400`) and F1 were sent the same way.
  - Pictures came through DevBridge screenshots and scripted cameras made with Luau eval: `CAMERA::CREATE_CAMERA` (`u32,b->i32`), `ATTACH_CAM_TO_ENTITY` / `POINT_CAM_AT_ENTITY` (`i32,h,v3,b->`) on a part's 16-byte handle (taken from the `rig: spawned part[..] handle=A:B` log line and packed as 4 little-endian u32s), then `RENDER_SCRIPT_CAMS`. The game's idle cinematic camera takes over after a while, so re-assert the camera before each shot. `_G` is read-only in DevBridge eval.
  - The game was closed between builds with `um win kill <exact pid>` (the launcher then says "closed unexpectedly", which is expected).
- **Verified in game (build `13b5a105…`):**
  - F1 spawned the Destroyer: 64/64 parts, then OrbitDescend, then the landing horn, then LandedBrace, then the hunt. No WARN/ERROR in about 10 minutes and 14 charge cycles.
  - **Face plates:** shut while it walks. They open during the charge to bare the red emitter and core (much like the user's ME3 reference still), stay open while it fires, and close after the burst. Contact sheets `burst1.jpg` and `burst1_face.jpg` are in the session scratchpad `dest\`.
  - The beam leaves the face. Legs register building impacts ("leg hit a building").
  - **Claws:** they move. Sampling the `reaper_des_head_claw_c_tip` prop against `reaper_des_shell_head` 8 times about 1.3 s apart, the tip's distance from the head ran 30.7–32.3 m; a rigid claw would keep it constant. In the bank, `CB_Walk` swings the claws 22–30° relative to the head (the centre claw's tip 52°), and `CB_Idle` 12–37°. At 160 m that is a ±1–2 m motion, so it reads as subtle from a distance.
- **Bug 1, a stray beam line out of the back of the head:** a thin red line ran from the muzzle in the opposite direction to the beam (`c8`/`c9`, `v5`). The cause is `rig.rs` `apply_single_stream`: a beam shorter than one rod is pulled back behind the muzzle so its end lands on the target. Sovereign's 220 m rods hide that inside its 640 m hull. The Destroyer used the same 220 m rod (`B.BEAM_SEG_LEN_M`), but its beams are about 100 m, so about 120 m of rod stuck out of its back.
  - **Fix:** `tools/build_destroyer.py` `DES_BEAM_SEG_LEN_M` = 20.0 for the beam mesh, the meta and `parts_des.rs` `beam_seg_len_m`. `write_parts_gen_rs` gained a `beam_seg_len_m` argument (default `BEAM_SEG_LEN_M`, so Sovereign and Harbinger are unchanged). The rig now allocates 14 rods per beam (76 parts in all), and at most 20 m can sit behind the muzzle, inside the head. Only `reaper_des_beam.{zdr,ztyp}` changed.
  - **Verified in game:** in `burst4.jpg` (`h0`) the beam runs from the face to the impact with nothing behind the head.
- **Bug 2, the 2D overlay mirroring points behind the camera:** in `reaper.rs`, the beam's screen sampling (`build_visual_fx`) now drops any point less than 0.5 m in front of the camera (`cam_fwd` from `GET_FINAL_RENDERED_CAM_ROT`) before `world_to_screen`. `GET_SCREEN_COORD_FROM_WORLD_COORD` can return a mirrored position for such points. The new `to_screen` closure replaces all 5 calls in that function. This matters whenever a beam runs past the camera.
- **Tower avoidance rework (`src/buildings.rs`, `src/reaper.rs`):**
  - The old `tower_turn` cast 3 rays at hull height (66 m × scale; 33 m for the Destroyer) along the centre line within ±12.6°, out to 240 m × scale, and smashed on through when boxed in. It doesn't cover the Destroyer's legs, which sit about 50 m out to each side.
  - It is replaced by `Buildings::steer`:
    - It scans 15 headings, 0.35 rad apart, up to ±140° around the goal heading. Each heading gets 5 level rays from the body's centre: one straight ahead to `LOOK_320` (300 × scale), two to the leg lines (±`HALF_WIDTH_320` = 110 × scale) at that distance, and two to the leg lines at 40% of it. The rays are spread over ticks, 8 probes a tick.
    - It takes the clear heading nearest the goal. A detour is held for 1.5 s, on the same side. If no heading is clear, it takes the most open one, and `boxed_in()` makes `reaper.rs` ease its walk speed down to 35% (walk and ground speed scale together, so the feet stay pinned).
    - Avoidance turns run at twice the normal turn rate.
    - `reaper.rs` now works out the goal heading first (round the other Reaper, else the hunt, else the patrol), then applies `tower_detour`.
  - The look distance is no longer capped at the hunt target's distance: hunting a car 19 m away, it had walked straight through buildings.
  - **Iterations in game:**
    1. Rays started at the leg lines were blinded when a leg already stood against a building (every heading looked blocked about 10 m out, and f2 shows it walking into a 15-storey block). They now start at the centre.
    2. Leg hits per minute: old code 2.3 (`ReaperVI-test1.log`) and 3.1 (test2); new code at 33 m probe height 4.6 (test3) and 3.5 (test4). No improvement. The hits were on blocks 24–57 m tall.
    3. `TOWER_Z_320` 66 → 40 (20 m for the Destroyer, 80 m for Sovereign), build `fe85ab0d…` (743,936 B, 0 warnings, tests 2/2). It is now "hemmed in" almost everywhere in that district: the nearest obstacle is 3–16 m away and it swings ±100–140° looking for a gap. **The legs span about 100 m, wider than the streets, so avoiding every 20 m building confines it to parks, water and wide roads.** Waiting on the user to choose how strict avoidance should be.
- **Builds installed during the test:** `6dc876c1…` (beam fixes), `cdec2a14…` (centre rays), `573a714a…` (5 rays, no cap), `fe85ab0d…` (20 m, boxed slow-down; installed now). Backups: `backup/pre-avoid-20261222/` holds `ReaperVI.asi` `13b5a105…`, the old `reaper_des_beam.{zdr,ztyp}` and the test logs `ReaperVI-test1..4.log`.
- **Outcome:** the user chose: "It should be able to walk on smaller buildings while avoiding massive ones". See the next section.

## 2026-12-22 — Destroyer walks on small buildings and round big ones (Claude Code)
- **User:** "It should be able to walk on smaller buildings while avoiding massive ones."
- **Leg reach** (new `#[ignore]` test `anim::tests::print_leg_reach`, run with `cargo test --release --offline --lib print_leg_reach -- --ignored --nocapture`):
  - Destroyer at s = 0.5: hips 26.7–34.5 m up, upper leg 22.8 m, lower leg 51.0–52.3 m.
  - Sovereign at s = 2: hips 106–142 m up, legs 89–99 m + 41–88 m.
- **Per-class heights (`src/model.rs` `ReaperClass`):**
  - New `step_on_320`: roofs up to this tall are walked on.
  - New `tower_z_320`: buildings taller than this are walked round.
  - Sovereign and Harbinger: 18 / 66, the old constants (36 / 132 m for Sovereign, 54 / 198 m for Harbinger).
  - Destroyer: 70 / 70, i.e. 35 m (about 11 storeys). Nothing is left in between to wade through.
  - The old `buildings.rs` constants `STEP_ON_ROOF_320` and `TOWER_Z_320` are gone.
- **Feet on roofs:**
  - `buildings::foothold_z` now takes the step-on height in metres.
  - In `reaper.rs`, a swinging (unpinned) foot takes the higher of the foothold where it is and the one 12 m × scale ahead, so it rises before it reaches the wall. A planted foot still uses its pin point.
  - The gate on a foot's new height is now `max(36 × s, step_on + 10 × s)` from the body's ground (it was 36 × s). For the Destroyer that is 18 → 40 m.
  - `AnimBank::apply_foot_3d_ik` gained `max_lift`, set to `max(step_on_320 − 3, 15) × s`. That is unchanged for Sovereign and Harbinger, and 33.5 m for the Destroyer (it was 7.5 m).
- **Probe bug found on the way (`natives::probe_mask`):**
  - After hitting one of the Reapers' own parts, the probe restarted 1 m to 12 m further along. A probe coming down onto a planted foot therefore restarted inside the roof under it and missed the roof.
  - Now it restarts 5 cm past the hit, with that part as the probe's ignore entity.
  - This applies to every `probe_mask` and `probe_los` call. The only caller with its own ignore entity passes the hull, which is one of our own parts anyway.
- **Leg impacts:** `Buildings::leg_impact` takes `step_on` and skips a hit that is on (or within 4 m under) the top of a roof it may walk on, so standing on one doesn't set off blasts.
- **Tower scan:** it now runs from street level (`min(get_ground_z, ground_z)`, so roofs under its feet don't lift it over towers) at `tower_z`.
- **Log lines:**
  - "reaper: destroyer standing on roofs: N planted feet, up to H m above its lowest foot" (every 6 s at most). It measures from the lowest foot because `natives::get_ground_z` returns low roofs as the ground: a temporary diagnostic showed "street" readings of 16–39 m under feet that were on roofs.
  - A detour line is repeated every 2 s while detouring, and says "hemmed in" when no heading is clear.
- **Verified in game (Destroyer):**

  | Build | What changed | Run | Leg hits | Roofs | Hemmed in |
  |---|---|---|---|---|---|
  | `fe85ab0d` | tower 20 m | ~60 s | 3 | — | most scans |
  | `a0ce03d5` | step-on / tower 35 m | 154 s | 2 | — | 0 |
  | `5b4dea45` | roof log v1 | 263 s | 2 | 0 (log measured from the wrong level) | 0 |
  | `b3d4026a` | probe fix | ~200 s | 5 | 0 (same) | — |
  | `e398b8ec` | diagnostic | ~100 s | 0 | feet held at 12–39 m while others at 2–3 m | — |
  | `6a1a7828` | final | 85 s+ | **0** | **10 lines, up to 28 m** | 3 |

  - The final run had 30 detour lines and 0 WARN/ERROR.
  - Pictures: `roofwalk3.jpg` (y2, y3: astride a multi-storey car-park roof; y5–y7: walking between the high-rises) and `roofwalk2.jpg`, both in the session scratchpad `dest\`.
  - Earlier comparison: about 3.5 leg hits a minute with the old avoidance.
- **Not retested this round:** Sovereign and Harbinger. Their heights are unchanged, but they now use the wider scan, the boxed-in slow-down and the probe fix.
- **Build:** `target/release/reaper_vi.dll` is 744,960 B, SHA-256 `6a1a7828acf1cf71…`, 0 warnings, tests 2/2 (+1 ignored). It is installed as `vodka-win64\plugins\ReaperVI.asi`. Earlier asi: `backup/pre-avoid-20261222/ReaperVI.asi` (`13b5a105…`). Test logs: `ReaperVI-test1..9.log` there.
- **Pending:**
  - A quick Sovereign and Harbinger check of the new steering.
  - Claw motion: possibly exaggerate it, as asked of the user.
  - The Destroyer's own sounds.
  - The v0.4.0 in-game test.

## 2026-12-22 — Feasibility study: Sovereign's projector arms on Harbinger (no changes to the mod)
- **User:** Harbinger's beams seem to come from nowhere. They sent an ME3 still of the ending run to the beam, with Harbinger firing at Shepard, which shows a bright flare where the beam starts. They asked whether Sovereign's projectors could be added to Harbinger, three of them for its three beams, as a study only, not in game yet.
- **What ME3 has:** no projector geometry on Harbinger. The beams start at particle emitters (`Emitter_HarbingerBeam{Left,Middle,Right}`, `BioD_End001_900Facility.pcc`) 2–5 m in front of the lower lip of the face plate, 14–21 m below the lowest eyes. Ours start at those points, but only show a 5.5 m core there while firing. In the user's still, the visible "something" is the emitter's flare.
- **Study script:** `scratchpad\har_proj\feasibility.py` and `hang.py` (session scratchpad, not in the repo). They read only `SovereignA_MDL.psk` and `HarbingerA_MDL.psk`. They cut Sovereign's arms with `build_reaper_props`' own `ARM_*` and `BARREL_*` rules, ray-test them against Harbinger's front at 960 m, and render front and side views (`sheet.jpg`, `sheet_hang.jpg`).
- **Sovereign's arm:** 427 triangles (collar, lower arm and barrel). At 640 m it is 22.9 m from pivot to muzzle and its box is 11.2 × 12.3 × 23.9 m. The two pivots are 23 m apart.
- **Results:**
  - **Muzzles on BioWare's emitter points:** 59–91% of each arm's points end up inside the face plate, because the arm hangs down from its collar and the emitters sit on the plate's bottom edge. At 1.5× (Sovereign's proportions) the arms touch: 0.5 m clearance. Not workable.
  - **Collars under the plate's lower lip, barrels hanging into the arch between the front legs** (like Sovereign's under its face): clear of the hull and of each other.
    - 1.2×, ±16 m apart: about 27 m arms, collars right at BioWare's side emitters, 7–8.5 m apart.
    - 1.5×, ±18 m: about 34 m arms, 8–10 m apart.
    - At ±24 m the side collars land on the plate's front face instead (the lip curves up there).
    - The muzzles move 25–40 m down from BioWare's emitter points.
- **What it would take:**
  - `build_reaper_props.py --class harbinger` also loads Sovereign's mesh and cuts the arms with the existing `split_projector_barrels`. It places a symmetric copy for the middle one, since Sovereign's arms lean outward. It exports `reaper_har_proj_{l,m,r}` with Sovereign's textures, which Harbinger already uses.
  - Harbinger's `GUNS` become aimable (`part: Some`, collar pivot, barrel axis, barrel-tip muzzle), and the cores are seated in the barrels.
  - `reaper.rs` `update_proj_aim` already handles any number of aimable mounts (`MAX_GUNS` = 3). That adds 3 entities, 50 → 53.
- **Status:** the user decided against the arms ("I think it may be fine as it is"). Nothing built or installed.

## 2026-12-22 — Harbinger muzzle flare (ME3-style bloom and streak)
- **User:** asked to see a lens flare at Harbinger's muzzles before deciding, then chose style B of three mock-ups.
- **Mock-ups:** with the game running (launched by the user, Harbinger spawned with F3), a scripted camera attached to `reaper_har_hull` looked at the face plate from 150–420 m. DevBridge screenshots were taken while it fired. Camera position, rotation and FOV plus the three `reaper_har_core` positions were read in the same eval and projected to pixels; that matched the visible cores within 2 px. The flare was composited there in PIL: A soft glow, B ME3-style bloom and streak, C big bloom and long streak. Scripts and sheets are in `scratchpad\flare\` (`mk3.py`, `proj.py`, `flare.py`, `flare_e3_sheet.jpg`, `flare_d2_sheet.jpg`). The scripted camera was released afterwards (`RENDER_SCRIPT_CAMS false`, `DESTROY_CAM 42`).
- **Change:**
  - `src/model.rs`: new `ReaperClass::muzzle_flare` (true for Harbinger only).
  - `src/reaper.rs`: `VisualFxData::muzzle_flare`, filled from the class in `build_visual_fx`.
  - `src/ui.rs`: new `draw_muzzle_flare`, which ports style B. It draws an orange haze (11 m × s), a hot orange body (3.6 m × s) and a white centre (1.3 m × s), each clamped to a minimum and maximum size on screen. It adds a tapering horizontal streak (31 m × s, 9–26% of the screen width, dimming with distance like the eyes' flare) and a faint diagonal four-point star. In `draw_visual_fx` step 3, a firing muzzle with `muzzle_flare` gets this instead of `draw_gaussian_orb`. The charge-up glow is unchanged, and so are Sovereign and the Destroyer.
- **Build:** `target/release/reaper_vi.dll` is 749,056 B, SHA-256 `1bd48f7e6af9a45c…`, 0 warnings. **Not installed yet:** the game was running.
- **User feedback, same session:** the beams and charge-ups need a rework ("The more I see them the less I like them as they are"). They asked what could be pulled from ME3 for them.
- **Pending:**
  - Install and check the flare in game.
  - Research ME3's beam and charge-up VFX for that rework.
- **Installed (same day, after the user closed the game):** `vodka-win64\plugins\ReaperVI.asi` is now 749,056 B (`1bd48f7e6af9a45c…`). Backup of the previous one (744,960 B, `6a1a7828acf1cf71…`) and the mock-up session's log: `backup/pre-flare-20261222/`. Not yet checked in game.

## 2026-12-22 — Study: ME3's Reaper beam, charge-up, impact and flare effects (no changes to the mod)
- **User:** "For the beams and charge ups, is there anything you can pull from me3 and convert into the game?", as an offline study first.
- **Tools (session scratchpad `me3vfx\`, not in the repo):** `pcc.py` is a small ME3 LE package reader (names, imports, exports, UE3 tagged properties, reusing `decompress_pcc` from `tools/extract_me3_audio.py`). `dump.py` and `summ.py` print a ParticleSystem's emitters and modules, `matp.py` prints materials. Textures were exported with `_tools/umodel/umodel_64.exe -export -png` from `BioD_End001_900Facility.pcc` and `SFXGame.pcc`. `recon.py` and `charge.py` rebuild the beam and charge-up in 2D from the data. Sheets: `me3_vs_ours.jpg`, `tex_sheet.jpg`. ME3 assets stay in the scratchpad and are not committed.
- **Where the effects are:**
  - `BioVFX_Crt_OCU.Particles.Reaper_Beam_Attack`, `ReaperBeam_Attack_Imp` and `Reaper_eye_Harbringer` are in `BioD_End001_900Facility.pcc` (the finale; exports #457, #459 and #458).
  - `Reaper_Beam_Attack_Charge`, `Reaper_Beam_Env`, `Reaper_eye` and `ReaperBeam_Attack_Imp_Gth002` are in `BioD_Gth002_310OnFoot.pcc` (Rannoch). The charge also appears in `BioD_Gth002_300Chase.pcc`.
  - `Reaper_Beam_Attack_Far` is in `BioD_Cat002_080Reapers.pcc` (Earth).
- **Beam (`Reaper_Beam_Attack`), all Beam2 emitters with taper 0.8 (partial) and 4 sheets.** Sizes are in UE units; colours are HDR:
  - `Rpr_Beam_01` (additive; `fx_Fractal_05` noise × `GradientTopandBottom`): 160 wide, colour (10, 0.1, 0.1). A second copy is 100 wide, (5, 1, 1), alpha 5: the hot core.
  - `BeamMAT02` (additive; `wispyflat` noise, `fx_Distort_02` distortion): 300 wide, (2, 0.05, 0.02), alpha 10.
  - `ReaperBeam_Secondary` (+ `_02`, `_03`; additive; `fx_Fractal_07_B2` × `GradientFrame_Clamped`, Offset 0/50/100): four emitters 800 wide, (2, 0.05, 0.02). Alpha ramps 0 → 10 over lives of 1/0.7/0.5/0.25 s, three start 0.5 s late, and they grow 1.5× over life: a faint pulsing aura.
  - `Rpr_Beam_dark` (translucent; `Inky_Tile`): 120 wide, black. Dark smoke through the core.
  - At the muzzle: `Dot_Math` glow, 200, (50, 0.5, 0.5), alpha 0 → 20 → 0 over 1 s. `FlatEnergy`: the `funnel_ocu` mesh with `EnergyWave_ocu`, scale 34 → 3.5 over 0.8 s.
- **Charge-up (`Reaper_Beam_Attack_Charge`):** the same `Dot_Math` pulse, plus `Reaper_Electric` sprites (`electricSprite`) at 0–6 a second for 2.5 s. They are 15–20 m sprites from a 15-unit cylinder that drift 20 units/s, grow 0.5 → 1.8×, fade in late and are tinted red. A darker red copy (`Reaper_Electric_dark`) and the funnel are disabled there.
- **Impact (`ReaperBeam_Attack_Imp`):** an 8×8 flipbook explosion (`Exp_02_Add_mat`, 200–400, (50, 4, 2)), two `Biotic_Fizz` 4×4 bursts and a disabled warp and smoke.
- **Harbinger's eye and flare:**
  - Eye: a 1500 `Dot_Glow`, (8, 3, 1).
  - Flare materials: `ME_Flare_Streatched_Har` (`StretchedFlare_06`, colour (3, 1.5, 0.5)), `ME_Flare_Streak_Rpr` (`FX_ME3_Flare_Box_Lines_METR`, red; texture not found in `SFXGame` or `Startup`) and `ME_Flare_Twinkle` (`ME_UberFlare_2`).
- **What carries over and how:**
  - **Textures (`.png` → `.dgtex`):** the beam noise, wisps, inky smoke, electric sprite and stretched flare.
  - **Numbers:** widths, colours, alpha curves and timings.
  - **Not directly:** Cascade particle systems and material graphs (scrolling UVs, distortion, HDR bloom).
- **Rebuilding in GTA, options:**
  1. **3D beam rods** (`reaper_*_beam`) textured with ME3's noise, in layers like ME3's: core, body, glow, and an alpha-blended inky dark sleeve. Spinning each rod about its own axis fakes ME3's scrolling.
  2. **Overlay sprites** (`draw_image`, axis-aligned only): `StretchedFlare_06` for the flare, electricity and glow for the charge-up.
  3. **GTA's own particle effects** for sparks, smoke and the impact.
- **Status:** sheets sent to the user. Nothing changed in the mod.

## 2026-12-22 — Beam rework, part 1: ME3's beam texture on camera-facing rods, ME3 glow and aura
- **User:** "Go ahead with the Beam rework", after the ME3 VFX study above.
- **Builder (`tools/build_reaper_props.py`):**
  - New `generate_beam_me3_png` bakes `reaper_beam_me3` (1K, BC1, `TPL_DIFF_1K`) from ME3's own beam textures: `fx_Fractal_05` (noise of `Rpr_Beam_01`) and `Inky_Tile` (smoke of `Rpr_Beam_dark`). Across u it holds ME3's layers as seen across the beam's width (u = 0 middle, 0.25 and 0.75 the edges):
    - red noise body, HDR (10, 0.1, 0.1) × 0.35, its rim kept at 25%
    - hot core, 62.5% of the width, (5, 1, 1) × 2.0, from a flipped copy of the noise
    - dark smoke multiplied in over 75% of the width (65%)
    - tonemapped (1 − e^−x) and scaled by 0.82
  - The ME3 textures are found next to `--tex-dir` (`umodel_out/SFXGame/Texture2D`, `umodel_out/Startup/Texture2D`). If they're missing, the texture falls back to flat crimson.
  - `make_molten_beam_mesh`: a seam column of vertices (u = 1) and v repeating every 30 radii. Before, the last strip ran u 15/16 → 0 and sampled the whole texture backwards, which a flat colour hid. 85 vertices, 128 triangles.
  - The Sovereign and Harbinger beams (and `tools/build_destroyer.py`'s Destroyer beam) use `beam_me3`. `beam_red` stays for the Destroyer's projector glow.
- **`setup_reaper.py`:** new `extract_me3_beam_textures` (umodel `SFXGame.pcc fx_Fractal_05 Texture2D` and `Startup.pcc Inky_Tile Texture2D`), run after the Harbinger mesh. `EXPECTED_DGTEX` 15 → 16. README: 16 textures.
- **Rust:**
  - `src/rig.rs`: new `face_camera_roll` turns each rod about its own axis so local +X (u = 0) faces the rendered camera. It assumes R = Rz(yaw) Rx(pitch) Ry(roll), rotation order 2. The rod's old constant spin (`clock × 3.5`) is replaced by a small jitter (±0.10 and ±0.05 rad at 23 and 61 rad/s) for flicker. `apply_beams` takes the camera position; `reaper.rs` passes `get_gameplay_cam_coord` (final rendered camera first).
  - `src/model.rs`: `ReaperClass::beam_r_320` (0.7 Sovereign and Harbinger, 1.12 Destroyer, matching the builder's radii). `VisualFxData::beam_r_m`.
  - `src/ui.rs`: with `beam_3d`, `draw_destroyer_beam` now calls the new `draw_beam_glow_me3` per perspective piece instead of the outer 8 crimson passes.
    - A wispy deep red glow, 1.9× → 1.1× the rod's on-screen width, 5 passes.
    - A faint aura, 5× the rod's width, swelling to 1.5× and fading in over 0.7 s and 1.0 s cycles (two staggered), like ME3's `ReaperBeam_Secondary` emitters.
    - Both fade to 40% when the rod is wide on screen (close to the camera).
  - The 2D-only path (`beam_3d = false`) is unchanged.
- **Build:** 0 warnings. `ReaperVI.asi` 751,616 B (`004450b9a75d7c23…`), with the Harbinger muzzle flare.
- **Props:** all three classes rebuilt into `_me3_reaper_extract\rage9_stream` and `dgtex_out`. Compared with the installed files, only `reaper_{sov,har,des}_beam.zdr` differ (10,528 B each: `cf195a56…`, `5c2e6d49…`, `0c36c35c…`). The other 219 props and the 15 existing textures are byte-identical, and so are `src/parts_*.rs` and the anim banks. New: `beam_me3.dgtex` 700,928 B (`92ff9c8f…`).
- **Installed:** the asi, the three beam `.zdr` files and `mods\textures\reaper_vi\beam_me3.dgtex`. Backup: `backup\pre-me3beam-20261222\` (asi `1bd48f7e…`, the three old beam `.zdr` files). Rollback: copy those back and delete `beam_me3.dgtex`.
- **Not verified in game yet.** To check:
  - the rods' noise and hot middle face the camera from every side (if the roll sign is wrong, the middle shows at the wrong angle)
  - the glow and aura strength
  - the muzzle flare
- **In-game check (2026-12-22 18:30, Harbinger, DevBridge screenshots and a scripted camera):** no crash with the new beam `.zdr` and `beam_me3.dgtex`. The rods' bright middle faces the camera, so the roll sign is right. Flare B shows while a projector fires. The user still disliked the three white balls under the head and saw the beam glow and flare through some objects. Both are fixed in the next entry.

## 2026-12-22 — Charge-up rework (ME3 glow and crackle), core balls removed, overlay occlusion
- **User:** "I still don't like the charging balls, and I've noticed the beam and the lens flare are sort of visible through some objects", then "it's those 3 balls that are seemingly always there that I don't like" (with a screenshot of Harbinger charging, three white-pink balls under the head).
- **Cause, balls:** the self-lit projector cores (`reaper_har_core` etc.) were shown whenever any projector had glow above 0.05 (`eyes_visible` in `Controller::update`), which with three projectors cycling is almost always.
- **Cause, glows through objects:** the overlay's light-of-sight test (`world_los` → `probe_los`, mask 1|2|4|8) passed through the Reapers' own parts, loose objects and foliage. So the beam glow, the muzzle flare, the projector orbs and Harbinger's eye flares were drawn over Harbinger's own hull and claws, props and trees. Occluded beam ends were also found with only 2 bisection steps.
- **Fix (all three classes; the code is shared):**
  - `src/reaper.rs`: `eyes_visible` is always false, so the cores stay hidden. `BeamStream2D::charge` (0..1 through the charge, else 0) is new.
  - `src/natives.rs`: new `MASK_OCCLUDE` (1|2|4|8|16|256: objects and foliage added, using GTA V's flag values; GTA VI's are assumed the same) and `sight_clear`. In it, a Reaper's own part blocks the view unless the hit is within a margin of the target point, the housing a projector or eye sits in. `world_los` uses it with an 8 m × scale margin. Occluded beam ends are now bisected 3 times instead of 2.
  - `src/ui.rs`: new `draw_charge_me3`, after ME3's `Reaper_Beam_Attack_Charge`, drawn while a projector charges (and as the afterburn fades) in place of the white-pink orb. It has a deep red `Dot_Math`-style bloom that swells with the charge and pulses about 1.6 times a second, with no white disc. It also has `Reaper_Electric`-style red arcs (2 to 8, five jagged segments each), longer and more frequent as the charge builds, re-rolled 14 times a second with 30% dropped for flicker. Firing is unchanged: Harbinger's flare B, and the firing orb for Sovereign and the Destroyer.
- **Build:** 0 warnings, `target/release/reaper_vi.dll` 757,760 B (`f86f8e555272b24e…`).
- **Installed** 18:42 as `vodka-win64\plugins\ReaperVI.asi` (hash checked). Backup: `backup\pre-charge-20261222\` (asi `004450b9…`, the previous log). No asset changes.
- **Verified in game (18:50, Harbinger):** the user: "ok those are so much better". The balls are gone and the charge glow and crackle show. Occlusion behind props and trees was not checked separately.

## 2026-12-22 — Destroyer: flight fold that unfolds on landing, slower walk, less foot slide
- **User:** "in canon it has a folded up configuration for use while in flight and it unfolds while landing, can we see if there are animations for that and use them if they exist? It also moves far too quickly, and it doesn't look like it's walking, on its legs, it looks like it's sliding around while the legs move." After the findings below: "Go ahead with all 3." The user is looking for reference material on the Destroyer's flight configuration.
- **Search for a fold or flight clip (session scratchpad `desfold\`, `scan.py`/`scan2.py`):** all 1,794 non-localised ME3 LE packages were decompressed and their name tables searched, first for `RPR_BOS`/`CB_`/`Destroyer`, then for the Destroyer skeleton's bone names (`FacePlate_Tip`, `MouthClaw`, `PincherTip`, `LegBase`), which any animation on that skeleton carries. 19 packages use the skeleton. Its only animation sets are:
  - `RPR_BOS_CB_Reaper` (`CB_Idle`, `CB_Walk`, `CB_WalkStart/Stop`, `CB_Fire`, `CB_HitReact`, mouth clips)
  - `RPR_BOS_Gth002` (Rannoch: `Idle_In_Hole`, `ClimbOut_A/B/D`, `ClimbOutLoop_A/B`, `CB_OrbitalHit`, `CB_BreakRocks`, `CB_HitReact_Fire`)
  - `RPR_BOS_Kro002` (Tuchanka stomps and turns)
  - **ME3 has no flight, fold or landing animation for the Destroyer.**
  - Sovereign does have `SOV_Flight`, `SOV_Land` and `SOV_TakeOff` (`BIOG_SOV_A`, e.g. in `BioD_ProEar_140Invasion.pcc`); not used yet.
  - Renders of the Rannoch clips: `climb_sheet.png` (sent to the user). In `Idle_In_Hole` the Destroyer lies in a pit with its legs tucked against the shell.
- **Flight fold (`tools/build_destroyer.py`):**
  - New `des_fold_psa` finds `RPR_BOS_Gth002.psa` (from `BioD_Gth002_220ReaperAwakes.pcc`) under `--destroyer-dir`.
  - The 56 leg bones (`FrontL_`/`FrontR_`/`BackL_`/`BackR_`, those in that set) take `Idle_In_Hole` frame 0's local transforms on the upright `CB_Idle` frame 0 body. Head, plates, mouth and shell stay as in idle. The legs sweep back and tuck under the body; the lowest foot is 7.1 m up.
  - New unfold clip, `FOLD_FRAMES` = 16: each leg bone's local rotation is slerped (translation lerped) from the fold to `CB_Idle` frame 0, smoothstepped, then FK. So the legs unfold joint by joint.
  - The landing pose is now the fold (frame 0). Without that animation set, the builder keeps the old 34° hip landing pose and writes no clip.
  - **Bank format RVI5:** RVI4 plus `u32 unfold_n` after the plate slots, and the unfold poses at the end. `src/reaper_des_anims.bin` 160,216 B, SHA-256 `29134a3e3cbbc20e…` (was 143,188 B `266104816b1e39dd…`; kept in `backup\pre-fold-20261222\`).
- **Slide (`build_destroyer.py` walk bake, measured with scratch `walk.py`/`slip.py` on the baked bank):**
  - ME3's `CB_Walk` has slip built in: its planted feet don't all move back at one speed, so no single body speed holds every foot still.
  - The old bake used the upper median of feet within 1.2 m of their own planted height. Worst slip per foot per stance: FL 8.6, FR 11.2, BL 15.0, BR 6.3 m. The plugin's pins let a foot lag only 14 × s = 7 m before dragging it, so the larger slips showed as sliding.
  - Now the body's speed per frame is the true median (`statistics.median`) of the backward speed of the feet the plugin pins (tip below `PIN_Z_320` = 2.4 × scale = 1.2 m once the walk is lowered), with a 1-2-1 smoothing. Worst slip: FL 9.4, FR 5.3, BL 4.5, BR 5.5 m. Canon pace 15.56 m/s (was 17.65).
  - `src/model.rs`: new `ReaperClass::pin_slack_320` (14 for Sovereign and Harbinger, unchanged; 26 for the Destroyer, i.e. 13 m), used by the pin clamp in `reaper.rs`. That covers the remaining slip.
- **Speed:** the Destroyer's `walk_rate` 1.0 → 0.4: about 6.2 m/s at the default `patrol_speed_mps` and a 12.5 s step cycle (Sovereign walks about 3.4 m/s at 640 m).
- **Plugin:**
  - `src/anim.rs`: parses RVI5; `AnimBank::unfold` and `sample_unfold(u, s)` (0 folded, 1 standing).
  - `src/reaper.rs` `OrbitDescend`: with an unfold clip, the pose is `sample_unfold(unfold_t)`, eased into the live idle over the last 20% (the clip ends on idle frame 0). The unfold runs over the last 145 m × scale of the descent (72.5 m for the Destroyer), as before. Sovereign and Harbinger still blend their landing pose to idle.
  - New test `anim::tests::destroyer_unfolds_into_its_idle`: the clip ends on idle frame 0 (< 1 cm), the landing pose is the fold, folded feet are more than 5 m up and standing feet less than 3 m, and the body and head don't move. Sovereign's bank has no clip.
- **`setup_reaper.py`:** `extract_me3_destroyer` also exports `BioD_Gth002_220ReaperAwakes.pcc` (`-nomesh -notex`) and expects `BioD_Gth002_220ReaperAwakes\AnimSet\RPR_BOS_Gth002.psa`. That layout was checked with the same umodel command into `_me3_reaper_extract\umodel_out`. `--dry-run --non-interactive` passes.
- **`tools/preview_destroyer.py`:** reads RVI5 and has the kind `unfold`. `built_unfold.png` (the built parts at frames 0, 5, 10 and 15, side and three-quarter views; copy in `backup\pre-fold-20261222\`) shows the unfold with no part left behind.
- **Build:** 0 warnings, tests 3/3 (+1 ignored). `reaper_vi.dll` 776,192 B, SHA-256 `1bcff2aee18bec9b…`. Only the bank changed among the generated files; the Destroyer's props, `parts_des.rs` and meta are unchanged.
- **Installed** 19:08 (game closed) as `vodka-win64\plugins\ReaperVI.asi` (hash checked). Backup: `backup\pre-fold-20261222\` (asi `f86f8e55…`, the previous log, the old bank).
- **Not verified in game yet.** To check with F1:
  - the Destroyer descends folded and unfolds over the last 72 m
  - the walk pace
  - feet holding still while planted (no sliding)
  - turning
- The user may send flight-configuration references; the fold can be reworked to match them.

## 2026-12-22 — Destroyer: gliding approach with a flare, and the beam's start moved onto the emitter
- **User:** "So you've got it coming straight down like sovereign and harbinger and I don't think its design or folded animation suits it well. Maybe have it come down with some forward momentum and a shallower angle and a tilt more towards facedown until it goes to unfold where it shifts to point the legs down in the direction of travel to absorb the impact?" Also: "I also noticed the destroyers laser comes from just above and just infront of the projector".
- **Gliding approach (`src/model.rs`, `src/reaper.rs`):**
  - New `ReaperClass::glide_landing`: true for the Destroyer only. Sovereign and Harbinger still come straight down, unchanged.
  - `start_spawn`: the touchdown spot is unchanged (300 m × scale ahead of the player). The Destroyer starts `GLIDE_DIST` (700 m) behind it along its heading, beyond the spot as the player sees it, and 260 m up. It faces the player as before.
  - New fields `glide_d`, `glide_h`, `glide_v`, `glide_touch`, `glide_pivot`, `glide_tips`, and new constants `GLIDE_*` (in m at 320 m, so halved for the Destroyer).
  - New `glide_place(ground_z)`:
    - The body centre (idle frame 0's body bone, `glide_pivot`) follows h = 260 m × frac^1.2 (frac = share of the run left). The path is 24° at entry and flattens to level at touchdown.
    - The body is pitched about that centre. While diving it is 17° further nose-down than the path (−41° at entry). Between 55% and 22% of the run left it flares to +19.5°. Over the last 12% it eases to +9° at touchdown.
    - Nose-up pitch about the centre would put the hind feet below the ground, so the body is lifted by the most any standing foot tip drops (`glide_tips`), times the unfold share. At touchdown that lift is 8.2 m.
  - `OrbitDescend` for `glide_landing`:
    - Speed is 80 m/s, braking to 14 m/s over the last 40% of the run.
    - The legs unfold (the RVI5 clip, as before) over the last 36%, from about 70 m up. The landing horn plays as they start.
    - IK eases in over the last 15 m of height.
    - At touchdown: stomp, shake, flash, `LandedBrace`.
    - The touchdown height holds what was probed at spawn until the feet are within 20 m (`gliding_far`), so ground under the flight path doesn't move the landing.
  - `LandedBrace` for `glide_landing`: the leftover speed decays (e^−3t), carrying the body about 4.7 m on, and the pitch levels out (rate 2.5/s). The feet are pinned during the brace, so the legs take that motion.
  - Tuned offline: scratch `desglide\tune.py` and `tune2.py`. The first version tied the flare to the unfold and pitched up at 60°/s; now it peaks at 30°/s.
  - Rendered with scratch `desglide\glide_sheet.py`, which uses the plugin's maths and `preview_destroyer.py`'s renderer: side views at 0, 4.4, 5.3, 6.0, 6.8, 8.0, 10.1 and 13.5 s. Copy in `backup\pre-glide-20261222\glide_sheet.png`.
  - Timeline: 13.5 s from the start of the descent to touchdown. It dives until about 4 s (110 m up). It is level by 5.5 s and at full flare by 6.8 s (50 m up, 57 m/s). The legs are mostly out by 8 s, and it touches down hind feet first.
- **Beam start (`tools/build_destroyer.py` step 7 → `src/parts_des.rs` `GUNS`):**
  - The muzzle was pushed past anything of the head's own mesh within 1 m of the emitter's axis. That landed it beyond the housing's rim: [0.059, 8.860, −4.888], 2.2 m ahead of the emitter's vertex centre and level with it.
  - The glowing face is lower: the emitter is a ring whose opening leans back at the bottom. The area-weighted centre of its forward-facing triangles (normal +Y > 0.3, 4.5 m²) is at [0.06, 6.00, −5.39].
  - The muzzle is now that centre plus 0.3 m forward: [0.058, 6.297, −5.385], 2.56 m further back and 0.50 m lower than before. The housing now hides the beam's first metres from the side, as it should.
  - The full `build_reaper_props.py --class destroyer --height 160` run was repeated. All 126 `reaper_des_*` props are byte-identical to the installed ones, and the bank is unchanged (`29134a3e3cbbc20e…`). Only `parts_des.rs` (`GUNS`) changed.
- **Build:** 0 warnings, tests 3/3 (+1 ignored). `reaper_vi.dll` 779,776 B, SHA-256 `581db10a99c2c8dc…`.
- **Installed** 19:28 (game closed) as `vodka-win64\plugins\ReaperVI.asi` (hash checked). Backup: `backup\pre-glide-20261222\` (asi `1bcff2aee18bec9b…`, the previous log, the glide render).
- **Not verified in game yet.** To check with F1:
  - the glide, the flare and the unfold, and touchdown with the brace
  - that the beam starts in the emitter
  - the earlier, still unchecked items: the walk pace, feet holding while planted, and turning
- **Known limits:** the glide path ignores buildings. A tower over 40–60 m tall in the last 200 m of the run would be flown through. The spawn spot's clearance check only looks at the other Reaper.
- **Decision (user, 2026-12-22):** asked whether Sovereign and the Destroyer should also get Harbinger's muzzle flare while firing: "no keep the flare off for now". `muzzle_flare` stays true for Harbinger only.

## 2026-12-22 — Crash after the Destroyer's gliding landing; less stiff landing (staggered unfold, weighted brace)
- **User:** "It crashed after landed. Its landing looked very stiff though", then "right at the end when the legs touch down".
- **Crash (not resolved: no cause found, diagnostics added):**
  - `G:\Games\GTA VI\data\7952987A\crashes.log`, unix time 1797969445 (19:57:25): `larp: unhandled exception 0xc0000005 at nvwgf2umx.dll+0x460be7 (read 0x444: nothing mapped there)`. That is the NVIDIA D3D12 driver, called from VODKA (`vodka.exe+0x4e94f6`), called from the game's own render code (`larp-image…+0x325b658`). No ReaperVI or VISE frame is in the stack. It is the first crash with this signature in that file (6 earlier ones, none like it).
  - The RTXMFG frame-generation injector logged the same fault at 19:57:24.668 and wrote `vodka-win64\RTXMFG-vodka-D48F619C35C275B5.fault.dmp` (left in place). No debugger is installed to read it.
  - `ReaperVI.log` (copy: `backup\pre-brace-20261222\ReaperVI-crash-session.log`) ends at 97.45 s: glided in at 94.40 s, Patrol at 97.42 s, the projector starts charging at a vehicle 85 m away, "standing on roofs". The file was last written at 19:57:23. With the Destroyer's 1.4 s charge, it fired at about 98.8 s, and the crash was at about 98.1–99.1 s. So it is within a second of the first shot, possibly just after it.
  - The Destroyer fired, walked and climbed roofs without trouble in the 19:12 session, on the build before the glide and with the old muzzle. Since then only the glide, the brace and the muzzle (now inside the emitter housing) changed. The beam's own probes skip the Reaper's parts, so the new muzzle doesn't make it hit itself.
  - **Diagnostics:**
    - `src/natives.rs`: new `finite3`. `vise_create_object`, `set_entity_coords_no_offset`, `set_entity_rotation_rad`, `add_explosion`, `start_script_fire`, `draw_light`, `force_lightning_strike_at_coords`, `create_reaper_blip` and `move_blip` now refuse non-finite positions or rotations, which can crash the renderer, and log the first 12 as `natives: refused <call> with non-finite [...]`.
    - `src/reaper.rs`: each shot is logged (`<class> <gun> projector fires: muzzle (...) -> (...), N m`).
    - `src/log.rs`: every line now carries the UTC time of day (`[  97.453s 19:57:23.120]`), so it can be matched with `crashes.log` and the RTXMFG log. UK local time equals UTC in winter.
- **Stiff landing:**
  - **Staggered unfold (`tools/build_destroyer.py`):**
    - `FOLD_FRAMES` 16 → 32.
    - Each leg joint now has its own start. Delay by depth in the leg (`UNFOLD_DEPTH_DELAY`): hip `LegBase` 0, knee `LegMid` 0.10, shin `LegTip` 0.20, foot, claws, pistons and wires 0.30. Delay by leg (`UNFOLD_LEG_DELAY`): BackL 0, BackR 0.03, FrontL 0.08, FrontR 0.11. Each joint takes the remaining 0.59 of the clip.
    - Each joint overshoots and settles: e(x) = smoothstep(x) + k·sin(πx)·x², with k = 0.10 / 0.22 / 0.22 / 0.35 by depth. It ends at exactly 1, so the clip still ends on `CB_Idle` frame 0.
    - Bank `src/reaper_des_anims.bin` 177,240 B, SHA-256 `e34dcfb0bbf19e2a…` (was `29134a3e3cbbc20e…`; kept in `backup\pre-brace-20261222\`). Render: `backup\pre-brace-20261222\unfold_stagger.png` (frames 0, 6, 11, 15, 19, 23, 27, 31, side view). The front pair reaches down first because it travels less; the hind pair follows; the claws open last.
    - Props and `parts_des.rs` unchanged (all 126 props byte-identical to the installed ones).
  - **Flight (`src/anim.rs` `sample_unfold_on`, used by the glide):** every slot the unfold doesn't move (body, head, mouth, claws, plates) is the live idle, so the head and claws keep moving in flight instead of being frozen. The leg slots (2–13) ride rigidly on the live body, which bobs up to 1.2 m and 4.2° in `CB_Idle`. The hand-over to the idle is now over the last 8% of the unfold (was 20%), so the joints' overshoot shows.
  - **Brace (`src/reaper.rs` `glide_brace`, closed-form in the time t since touchdown, at 160 m):**
    - The legs take the load in a crouch of 9 m × (t/0.65)² e^(2(1 − t/0.65)), deepest at 0.65 s and back up by about 2.5 s. The body is lowered and the IK bends the knees.
    - The nose comes down from +9° on a damped spring (ω 2.6, ζ 0.38), dipping to about −2.5° near 1.3 s.
    - A roll wobble of up to 1° dies away (e^(−t/0.9) sin 4.5t).
    - The body slides on 14/1.6 = 8.7 m over its pinned feet (was 4.7 m).
    - The old flat −4.2 m recoil isn't used for the glide.
    - New `glide_put` places the body for both the glide and the brace (centre, height, pitch and roll about the body centre, and the hind-foot lift).
  - **IK:** for the gliding lander, only during the descent and brace, each foot's target height now allows for how far the body's pitch and roll alone move that foot (`pitch_aware`). Without that, 9° nose-up pushed the hind feet about 6 m into the ground. Patrol, and Sovereign and Harbinger, are unchanged.
  - `BRACE_*` constants were checked numerically: crouch 0 / 5.5 / 9.0 / 5.8 / 1.7 / 0.04 m at 0 / 0.25 / 0.55 / 1.0 / 1.6 / 3.0 s with the 0.55 s peak first tried, then moved to 0.65 s for a heavier feel.
- **Tests:** new `anim::tests::destroyer_unfold_rides_the_live_idle`. On idle frame 0 it equals the plain clip; on a live idle the head is the live one and every leg slot keeps its distance to the body (< 1 cm). Tests 4/4 (+1 ignored).
- **Build:** 0 warnings. `reaper_vi.dll` 802,304 B, SHA-256 `6aee1b138329aba0…`.
- **Installed** 20:08 (game closed) as `vodka-win64\plugins\ReaperVI.asi` (hash checked). Backup: `backup\pre-brace-20261222\` (asi `581db10a99c2c8dc…`, the crash session's log, the previous bank, the unfold render).
- **Not verified in game yet.** To check with F1:
  - the glide, the staggered unfold and the brace
  - whether it crashes again around the first shot; if so, match `ReaperVI.log`'s new clock times with `crashes.log` and look for `natives: refused` lines
- If it crashes again at the first shot with no `refused` lines, next try a shot with the old muzzle position, and a session with RTXMFG frame generation off, to split the cause.
- **In-game check (user, 20:10–20:15 session; log in `backup\pre-gear-20261222\ReaperVI.log`):** "That was better". No crash: two landings and three shots (131, 118 and 163 m), no `natives: refused` lines, and nothing new in `crashes.log`. The firing crash didn't come back.

## 2026-12-22 — Destroyer lands hind feet first (airliner style); turns with its legs
- **User:** "That was better but I feel like its back legs should touch down first, sort of like the landing gear on an airliner. It looks like it gets to a point where it slides, and only then after it slides do the legs make contact with the ground". Then: "On top of that, when it turns it still looks like it's turning on a point as opposed to turning with its legs".
- **Why it slid before contact:**
  - The glide path flattened to level, so the last 3 s were a low skim (12.8 m to 0 above standing height at 14–21 m/s).
  - In the last 15 m of height, the foot IK pulled the feet down to the ground (up to 5.5 m) while nothing pinned them, so they skated along before touchdown.
  - After touchdown, the front feet stayed in the air for 0.8 s while the body slid on.
- **Landing (`src/reaper.rs`):**
  - **Path:** h = 260 m × (0.67 frac^1.2 + 0.33 frac) (`GLIDE_FINAL_SHARE` 0.33). It is still 7° at touchdown, so it comes down onto its feet at 1.7 m/s sink instead of skimming.
  - **Main gear:** `GLIDE_TOUCH_RAD` 0.16 → 0.21 (12° nose-up). Touchdown (`glide_d` 0) is now the hind feet touching, with the front feet still 13–17 m up (scratch `desglide\gear.py`). Stomp at 0.75 volume and a 0.9 shake, no lightning. Log: `glided in, hind feet down at N m/s`.
  - **Before touchdown:** feet are only lifted out of anything they would go into, never pulled down (`foot_dz.max(0)`).
  - **Derotation** (`glide_brace`, t since the hind feet touched): pitch = 12° × (1 − (t/1.1)²). The nose comes down under its weight over `GLIDE_DEROT_S` 1.1 s while the body carries on over its planted hind feet.
    - The hind knees give 3 m (`HIND_CROUCH_320` 6, deepest at 0.45 s).
    - Only the hind feet are pinned (feet behind the body centre, from `glide_tips`). The front feet are lift-only until they touch.
  - **Nose gear** at 1.1 s:
    - Full stomp, 1.6 shake, lightning flash; log `front feet down`. The front feet are pinned from then on.
    - The crouch is now 8 m (`BRACE_CROUCH_320` 16, deepest 0.6 s after).
    - The nose carries its downward swing on past level, to −4°, and springs back (ω 3.2, ζ 0.45). The roll wobble starts then.
  - The slide over the pinned feet is v0/1.3 = 10.7 m in all, 8.2 m of it during the derotation. Pitching down about the body centre moves the hind feet 12 m back relative to it, which takes most of that up.
  - The brace lasts 1.1 + `BRACE_AFTER_S` 2.6 s.
- **Turning:**
  - **Cause:** the Destroyer's `turn_rate` 4.0 allowed up to 14°/s (27°/s on tower detours) while walking 6.2 m/s. Its feet are about 55 m from its centre and stay planted about 8 s at walk rate 0.4, so a planted foot needed to move far beyond what it can hold.
  - The foot IK also capped a pinned foot's correction at 12 × scale = 6 m, while the pin let it lag 13 m. So from 6 m on, the foot moved with the body (slid), and from 13 m it was dragged.
  - **`src/model.rs`:**
    - New `ik_reach_320`: 12 for Sovereign and Harbinger (unchanged); 26 for the Destroyer (13 m, = its pin slack).
    - New `catchup_steps`: true for the Destroyer only.
    - The Destroyer's `turn_rate` 4.0 → 1.25: at most 4.3°/s, or 8.6°/s on detours. The tightest turn is now about one body length instead of half of one.
  - **`src/anim.rs`:** `apply_foot_3d_ik` takes `max_reach` in place of the fixed 12 × scale.
  - **Catch-up steps (`src/reaper.rs`, Patrol only):**
    - When a planted foot's pin lags more than `CATCHUP_START` 0.75 of its slack (9.75 m; the walk's own worst slip is 9.4 m, so straight walking takes none), the foot lifts `CATCHUP_LIFT_320` 14 (7 m) on a sine arc.
    - It swings to its animated spot plus `CATCHUP_LEAD` 0.35 of the lag beyond it, over `CATCHUP_STEP_S` 0.75 s, then re-plants with a footfall (stomp at 0.5 volume, at most every 0.9 s).
    - Only one foot steps at a time, or a diagonal pair (FL+BR, FR+BL; `may_start_step`).
    - Every 30 s of patrol it logs `feet: N catch-up steps, dragged X foot-s in the last 30 s`, to check in game how often feet still drag.
  - Sovereign and Harbinger: pins, IK reach, turn rate and descent are unchanged.
- **Build:** 0 warnings, tests 4/4 (+1 ignored). `reaper_vi.dll` 804,864 B, SHA-256 `5d910c3ded280608…`. Bank and props unchanged from the previous entry.
- **Installed** 20:21 (game closed) as `vodka-win64\plugins\ReaperVI.asi` (hash checked). Backup: `backup\pre-gear-20261222\` (asi `6aee1b138329aba0…`, the 20:10 session's log).
- **Not verified in game yet.** To check with F1:
  - hind feet down first, then the nose and front feet 1.1 s later
  - no skating before contact
  - turning: catch-up steps visible, and few drag-seconds in the log
- **In-game check (user, 20:22–20:25 session; log in `backup\pre-halt-20261222\ReaperVI.log`):** "the turning is better". The landing order worked: `hind feet down at 14 m/s`, then `front feet down` 1.12 s later. One 30 s window had 16 catch-up steps and 3.6 foot-s of drag. Two shots, no crash. But the time between the legs reaching their landing pose and the touchdown was too long.

## 2026-12-22 — Destroyer: later unfold, halts to fire, longer charge-up
- **User:** "The time between the legs being in their landing position and it actually landing is too long. the turning is better. I think we should make the destroyer stop when it fires, and I think the charge up time should be longer for it".
- **Unfold (`src/reaper.rs`, `GLIDE_UNFOLD_FRAC` 0.36 → 0.15):**
  - The unfold is tied to distance, and the run's last stretch is slow (braking to 14 m/s), so the old 36% took 7.7 s. It started 76 m up, and the legs were three-quarters out 4.5 s before touchdown.
  - Now it starts 27 m up, 4.9 s out. The legs are three-quarters out 2.1 s before, and 90% 1.3 s before (scratch `desglide\unfold_time.py`).
  - The landing horn still plays when the unfold starts, so it now sounds 4.9 s before touchdown instead of 7.7 s.
- **Halts to fire (`src/model.rs` new `halt_to_fire`, true for the Destroyer only):**
  - In Patrol, while any projector is Charging or Firing, `walk_blend` eases to 0 at rate 1.6/s (20% after 1 s, 4% after 2 s), so it slows into its idle. Walk playback and ground speed scale together, so the feet stay pinned.
  - Turning also scales with the step, so it doesn't turn while halted. The projector still tracks within its cone.
  - When the gun is Ready again, it walks on (the normal 0.65/s blend).
- **Charge-up:** the Destroyer's `charge_s` 1.4 → 3.0 s. Sovereign and Harbinger stay 2.8 s.
- **Build:** 0 warnings, tests 4/4 (+1 ignored). `reaper_vi.dll` 804,864 B, SHA-256 `3dea668f88cde428…`.
- **Installed** 20:27 (game closed). Backup: `backup\pre-halt-20261222\` (asi `5d910c3ded280608…`, the 20:22 session's log).
- **Not verified in game yet.**

## 2026-12-22 — v0.5.0 pushed and zipped (Claude Code)
- **User:** "We're in a good spot for now, please update the github repo and package it into a zip for me".
- **Version:** `Cargo.toml` 0.4.0 → 0.5.0 (v0.4.0 was never pushed, so this commit carries v0.4.0's solid bodies and buildings too). `setup_reaper.py` `USER_AGENT` 0.2 → 0.5.
- **`README.md`:** the Destroyer's bullets now describe the gliding, hind-feet-first landing, the pinned walk at 0.4× canon pace with catch-up steps, and the 3 s charge with a halt to fire. The old text said it walked at canon pace, turned four times as fast and charged in half the time.
- **Build:** 0 warnings. `reaper_vi.dll` 804,864 B, SHA-256 `14ea6dde394ed8a5…`. Only the version label differs from the installed `3dea668f…`.
  - **Not installed:** GTA VI was running, so the asi was locked ("Device or resource busy"). The installed asi reports itself as v0.4.0. Install the v0.5.0 build next time the game is closed.
- **Zip:** `G:\Game Modding\ReaperVI-v0.5.0-installed.zip`, 55,821,042 B, 263 entries, SHA-256 `978b4fcad733a8e5…`.
  - Contents: the v0.5.0 asi; the installed 222 props (111 `.zdr` + 111 `.ztyp`), 16 `.dgtex`, the audio script and 22 wavs; and `README_INSTALL.txt`.
  - It is a personal copy that contains ME3-derived assets, so it must not be shared.
- **Git:** committed to `main` and pushed to `origin` (code, tools and notes only; the assets, `.bin` banks and backups are git-ignored).

## 2026-12-22 — Test: Sovereign and Harbinger at canon size (2 km)
- **User:** "Can we get harbinger and sovereign to work at their canon size?" It is a test.
- **Canon size:** ME3's own meshes are 2,001 m (Sovereign) and 1,999 m (Harbinger), matching the codex's 2 km for Sovereign. No separate figure exists for Harbinger, so both were built at 2,000 m. Sovereign's scale against the 320 m constants is 6.25 (it was 2.0); Harbinger's is 6.25 (it was 3.0).
- **`tools/build_reaper_props.py` (kept in the repo):**
  - `split_for_clusters` may now split 8 levels deep (it was 3).
  - New fallback: if a sub-part still reaches more than `CLUSTER_SAFE_M` + 6 m from its origin after splitting, `subdivide_long` cuts every triangle with an edge over 59 m into four at its edge midpoints. Midpoints are keyed by edge, so neighbours stay welded. Then the part is split again.
  - Needed because Sovereign's crest has a few triangles about 270 m across at 2 km, and splitting keeps triangles whole. `reaper_sov_crest_e` failed the 126 m assert at 133.5 m. With the fallback the crest goes 656 → 2,660 triangles and splits into 12 sub-parts.
  - **Check:** the 640 m Sovereign and 960 m Harbinger were rebuilt with the new builder in the scratchpad. All 96 props are byte-identical to the installed ones, and so are `parts_gen.rs`, `parts_har.rs` and `reaper_anims.bin`.
- **The 2 km test build (session scratchpad `canon\`, not in the repo):**
  - Sovereign has 74 body parts (was 21): hull 20 sub-parts, crest 12, claws 11, legs 2–4 each. Harbinger has 73 (was 23). Largest part reach 117.2 m.
  - 151 `.zdr` + 151 `.ztyp` (Sovereign 76, Harbinger 75 each). The textures are unchanged.
  - The plugin needs no code change: every size-dependent constant scales by `height_m / 320` from the generated tables, and the beam rod count follows the range.
  - At 2 km:
    - spawn: 1,875 m ahead of the player, from 3,250 m up
    - ranges: Sovereign 813–2,375 m
    - roofs it can plant a foot on: up to 112 m
    - beams: 16 rods of 220 m per projector (3,500 m)
  - The repo's `src/parts_gen.rs`, `src/parts_har.rs` and `reaper_anims.bin` stay at 640 m / 960 m.
  - **asi:** 810,496 B, SHA-256 `71aa131e816c19f4…`, 0 warnings, tests 4/4 (+1 ignored).
- **Installed** 20:41 (game closed):
  - removed the 96 installed `reaper_sov_*` / `reaper_har_*` props
  - copied in the 302 new ones (all compared equal) and the test asi
  - `ReaperVI_assets` now holds 428 files (126 of them the Destroyer's, unchanged)
- **Backup:** `backup\pre-canon-20261222\` (asi `3dea668f…`, its log, and the 96 props at 640/960 m in `ReaperVI_assets\`).
- **Rollback** (game closed):
  1. Delete `plugins\ReaperVI_assets\reaper_sov_*` and `reaper_har_*`.
  2. Copy the backup's `ReaperVI_assets\*` back.
  3. Install the repo's v0.5.0 build (`target\release\reaper_vi.dll`, `14ea6dde…`) or the backed-up asi.
- **Not verified in game yet.** Watch for:
  - whether all parts spawn, and the spawn time
  - culling or LOD pop of the parts at 2 km
  - map collision under feet 600+ m from the player
  - frame time
  - beam reach

## 2026-12-22 — 2 km test: no piece-by-piece spawn, no white descent
- **User (session 20:42–20:44, log in `backup\canon-test1-20261222\ReaperVI.log`):** "they work surprisingly well but when they spawn in it looks like they're spawning piece by piece before descending. Then while descending they look white until they get near the ground".
  - The log shows the rigs came up complete before the descent: Sovereign 108/108 parts, Harbinger 124/124, the Destroyer 76/76. No warnings.
- **Piece by piece:**
  - **Cause:** `rig.rs` made each body part visible as soon as it spawned, and the Spawning phase already poses them. With 110–150 parts at 2 km, it builds up visibly.
  - **Fix:**
    - New `ReaperRig::revealed` and `reveal()`. Body parts spawn hidden. `reveal()` shows them all at once when the Spawning phase ends (`reaper.rs`); a part that spawns later shows straight away. `despawn` resets it.
    - The Spawning timeout is now 0.1 s per part, at least 8 s (12.4 s for Harbinger at 2 km).
  - This applies to all classes and sizes.
- **White while descending:**
  - **Cause (most likely):** the archetypes' `hdTextureDist` was fixed at 4,500 m. At 2 km the descent starts 3,250 m up and 1,875 m away, so the parts are 4–5.6 km from the player and drew without their textures until it was low.
  - **Fix:**
    - `tools/build_reaper_props.py`: new `LOD_DIST_M` = max(8,000, 5 × height) and `HD_TEX_DIST_M` = max(4,500, 4.5 × height), set in `main` from `--height`. At 2 km they are 10,000 / 9,000 m (checked in `reaper_sov_hull.ztyp`). At 640 m, 960 m and 160 m they stay 8,000 / 4,500, so those builds don't change.
    - `rig.rs`: `SET_ENTITY_LOD_DIST` is now max(8,000, 5 × height) (10,000 at 2 km).
- **Build:** the repo build (640/960 tables) has 0 warnings. The 2 km test asi is 811,520 B, SHA-256 `9f467c2bce2bacf8…`, tests 4/4 (+1 ignored).
- **Installed** 20:49 (game closed): the test asi and the 151 rebuilt `.ztyp` (the `.zdr` were byte-identical). Backup of the first 2 km test: `backup\canon-test1-20261222\` (asi `71aa131e…`, log, its 302 props). The 640/960 originals are still in `backup\pre-canon-20261222\`.
- **Not verified in game yet.**

## 2026-12-22 — Storm fog held down during the descent; weather released once they land
- **User:** "With the storms enabled I've noticed now that you can't actually see the reaper until it's a fair bit closer to you". Screenshots: in clear weather both 2 km Reapers read well from freecam and on foot. In the storm, Harbinger was landing 1,876 m away and only its eye flares (an overlay) showed; the body was lost in the murk. Then: "make sure any weather changes are released for the game to change like normal after the reapers have landed".
- **Cause:** the storm's fog.
  - The weather timecycles in `common.rpf/data/timecycle/` (extracted with `openrage.exe` to scratch `tc\`) give `local_atmosphere_fog_density` (per metre, averaged over the day) as:

    | Weather file | Fog density |
    |---|---|
    | `W_SUNNY` | 0.00034 |
    | `W_THUNDER` | 0.00094 |
    | `W_HURRICANE` | 0.00139 |
    | `W_THUNDERSTORM` | 0.0065 |

  - At the storm's 0.0065, nothing 1–2 km away shows. The plugin sets `am_thunder_storm`. It is not yet confirmed which file that weather uses; the script logs the live value.
- **Fix:**
  - **Fog hold (`scripts/reaper_vi_audio.luau`):** the plugin sends `fog_hold` (density) when it starts the storm. Each tick the script reads the game's value (`VISE::_GET_TIMECYCLE_VAR`) and holds `local_atmosphere_fog_density` at no more than that density (`VISE::_SET_TIMECYCLE_VAR_OVERRIDE`; VISE 0.9.7 logs these natives as ready). On `fog_release` it fades back to the game's value over 8 s, then clears the override. It also clears it on unload. Logs: `storm fog X, held at Y until the Reapers land` and `fog given back to the game`.
  - **`src/config.rs`:** new `storm_fog_density`, default 0.0006 (0 = leave the fog alone; clamped 0–0.01).
  - **Weather release (`src/reaper.rs`):**
    - New `STORM_LANDING`: one bit per class spawned under the storm that hasn't landed yet.
    - `storm_landed()` clears the class's bit when it enters Patrol, or when it despawns. Once no bit is left, and the storm is ours (`STORM_ON`), it unfreezes the weather (`SET_WEATHER_TYPE_FROZEN` false), sends `fog_release` and logs `weather released to the game`.
    - The game's own weather then runs as normal. Before this, the storm stayed frozen until the last Reaper was despawned.
    - A Reaper spawned later brings the storm and the fog hold back until it has landed.
- **Checks:** `validate-luau-scripts.py` OK (0 errors, 0 warnings). Repo build 0 warnings, tests 4/4 (+1 ignored).
- **Installed** 21:03 (game closed):
  - the 2 km test asi with these changes: 813,056 B, SHA-256 `935ecf8b7a8dfe04…`
  - `scripts\reaper_vi_audio.luau` (`530db40ea15a4a4b…`)
  - Backup: `backup\pre-fog-20261222\` (asi `9f467c2b…`, its log, the old script).
- **Not verified in game yet.**

## 2026-12-22 — Study: where Sovereign's beam really starts (no changes to the mod)
- **User** (ME1 Citadel still, looking up at Sovereign firing): "where is the beam coming from on the model of the reaper? I'm thinking I may have steered you to the wrong thing for where the beam projectors are".
- **ME3's data:** `SovereignA_MDL` (`BioD_Cat002_080Reapers.pcc`) has exactly two `SkeletalMeshSocket`s, both on `FrontClav` (read with scratch `me3vfx\pcc.py`):
  - `Socket_LeftEye` at (6600, −3900, 6200) cm
  - `Socket_RightEye` at (−6600, −3900, 6200) cm
  - The beam's charge sound is ME3's `reaper_eye_on`, so the "eyes" are very likely the beam emitters.
- **On the model** (scratch `sovsock\sock.py`; renders `sov_sockets_{front,side,below}.png`):
  - At 320 m scale in FrontClav's frame, the sockets are at (±10.56, −11.61, −1.60). That is in the underside of the hull, just above and outboard of the two round-faced barrels, where the barrel mounts meet the hull beside the front-centre leg's base. The nearest surface vertex is 1.9 m away.
  - Our beams start at the barrel tips, (±7.50, −2.75, −20.40): about 19 m lower and 9 m further forward (×2 at 640 m, ×6.25 at 2 km).
  - In the user's still, the beam leaves from a glowing point next to, and above, a round barrel face with lit holes. That fits the sockets, not the barrel tip.
- **Pending:** the user's decision on moving the beam origin to the sockets, and what the aiming arms then do.

## 2026-12-22 — Sovereign fires from ME3's eye sockets; projector arms back in fc_clav; new firing cones
- **User:** "move them, make sure to recalculate the valid firing angles and such as well, and as for what was previously thought to be the laser projectors, put them back to how they were before."
- **`tools/build_reaper_props.py`:**
  - New `SOVEREIGN_EYE_SOCKETS_CM` (ME3's `Socket_LeftEye` / `Socket_RightEye` on FrontClav, ±6600, −3900, 6200 cm).
  - Sovereign's two guns are now fixed muzzles there (`part: None`, like Harbinger's), turned by FrontClav's bind rotation into its part frame. They sit at (±10.56, −11.61, −1.60) × height/320: (±21.11, −23.21, −3.19) at 640 m and (±65.98, −72.54, −9.97) at 2 km.
  - **Removed** `split_projector_barrels`, the `BARREL_*` / `ARM_*` constants and the `reaper_sov_proj_l/r` pose entries. The arms are part of `reaper_sov_fc_clav` again and move rigidly with it, as before 2026-12-20. Sovereign has 19 body parts at 640 m (was 21) and 73 at 2 km (was 74).
  - The stale "twin FrontClav underside projectors" centroid block is replaced by `guns_on_fc_clav_m` in the metadata.
  - Pre-change copy: scratch `sovsock\build_reaper_props.pre-sockets.py`.
- **Firing angles:**
  - **Mesh rays** (scratch `sovsock\arcs_anim.py`): the whole Sovereign mesh skinned rigidly to SOV_Idle frames 0/60/120/180 and SOV_Walk frames 0/12/24/36/250/500/800/1100/1350. Rays run from each socket to ground targets 130/255/380 m out (320 m scale), at yaws −90…+90° in 10° steps.
    - Every ray is blocked within the first 2–14 m. The sockets sit about 2 m inside the side legs' shoulder plating (`LeftClav`/`RigthClav`, `LeftArm01`/`RightArm01`) and the hull, which they fire through (ME3 hides this under the glow).
    - Past 16 m, each eye is clear on every frame from about 10° across the bow to 30° out on its own side. Further across, the front-centre leg (`FrontClav`, `FrontArm01`) blocks. Further out (40–70°), the side leg does.
  - **Leg capsules at runtime** (a temporary `cargo test`, removed after): 4 idle + 12 walk poses, 3 ranges, with the beam test from 16 m out.

    | Eye | Clear (0/48 blocked) | Blocked mid-stride |
    |---|---|---|
    | L | 10° across to 30° out | — |
    | R | 5° across to 5° out | 1/48 at 10–15° out, 3/48 at 20°, 6/48 at 25°, 8/48 at 30° (its front leg) |

  - **`src/model.rs` (Sovereign):** `cone_bias` [0.34, −0.34] → [0.21, −0.14] with the same ±0.24 half-width:
    - L covers 2° across to 26° out
    - R covers 6° across to 22° out

    `hunt_offset` 0.34 → 0.17.
  - **New `ReaperClass::beam_port_320`:** where the leg test along a beam starts (it was a fixed 4 m × scale). Sovereign 16 (through its shoulder plating), Harbinger and the Destroyer 4 (unchanged).
  - **`src/reaper.rs`:** `beam_blocked` uses it; the hunt comment is updated.
- **`README.md`:** "Sovereign's aimable twin projectors" is now "Sovereign's twin beams", describing the sockets and cones.
- **Build:** the repo (640 m tables) has 0 warnings, tests 4/4 (+1 ignored), `reaper_vi.dll` SHA-256 `5ead15dc837b671c…`. The 640 m props were built to scratch `sov640\` (not installed).
- **Installed** 21:37 (game closed), the 2 km test:
  - asi 813,056 B, `e270404ddb81d349…`
  - all `reaper_sov_*` replaced (75 `.zdr` + 75 `.ztyp`; the two `proj` parts are gone)
  - Backup: `backup\pre-eyes-20261222\` (asi `935ecf8b…`, log, the 152 previous `reaper_sov_*`).
- **Not verified in game yet.** To check:
  - the beams leave from where the side legs meet the hull
  - the arms move with fc_clav and no longer turn
  - how often a shot stands down for a leg (the log's `stands down` lines)

## 2026-12-22 — Sovereign's beams move again: to the round ports on the projector arms
- **User** (in-game freecam screenshot of the underside, one round ring circled): "nah they're at the wrong points, i thinik it's this thing circled in red that the beams should come from".
- **What the ring is:** each underside projector arm has a 4.2 m-wide tube on its outboard side, beside the barrel with the lit holes and pointing the same way (forward and down). Its face is a flat 16-sided disc in the FrontClav mesh (scratch `sovsock\disc.py`, `close_*.png`):
  - centre (±10.58, −3.50, −11.14), radius 2.12
  - normal (±0.138, 0.616, −0.776)
  - a back face 1.7 m behind it
  - FrontClav-local RAGE metres at 320 m
  - For comparison, the barrel's muzzle cap is at (±7.45, −2.81, −20.15), r 1.69.
- **`tools/build_reaper_props.py`:** `SOVEREIGN_EYE_SOCKETS_CM` is replaced by `SOVEREIGN_PORT_320 = (10.594, −3.438, −11.218)` (the disc centre, 0.1 m out along its normal; x mirrored for L). The guns stay fixed (`part: None`) on FrontClav: (±21.188, −6.876, −22.436) at 640 m and (±66.212, −21.488, −70.112) at 2 km. The arms stay merged in fc_clav. The meshes are unchanged: the 2 km rebuild's 150 `reaper_sov_*` files are byte-identical to the installed ones.
- **Firing angles:**
  - **Mesh rays** (`sovsock\arcs_disc.py`, 1 m out): SOV_Idle 0/120, SOV_Walk 0/250/800. Each port is clear on every frame from straight ahead to 20° out on its own side. At walk frame 800, long shots from 30° out are blocked. Shots across the bow are blocked from about 10–20° across.
  - **Leg capsules** (a temporary `cargo test`, removed after): 4 idle + 12 walk poses × 3 ranges.
    - L: clear from 10° across to 25° out (1/48 at 30°).
    - R: clear from 15° across to 20° out (3/48 at 25°, 5/48 at 30°).
  - **`src/model.rs` (Sovereign):** `cone_bias` [0.21, −0.14] → [0.21, −0.17], with the ±0.24 half-width:
    - L: 2° across to 26° out
    - R: 4° across to 24° out

    `hunt_offset` 0.17 → 0.19. `beam_port_320` 16 → 4, since the ports are on the surface.
  - `src/reaper.rs`: the hunt comment is updated. `README.md`: the twin-beams bullet now describes the ports.
- **Build:** the repo (640 m) has 0 warnings, tests 4/4 (+1 ignored), `reaper_vi.dll` 806,400 B, SHA-256 `9b870990e906b81e…`.
- **Installed** 21:54 (game closed): the 2 km test asi, 813,056 B, `a84f31971fbcd4c5…`. The props are unchanged. Backup: `backup\pre-ports-20261222\` (asi `e270404d…`, log).
- **Not verified in game yet.**

## 2026-12-22 — The storm clears at a natural pace; its haze held down; forced spawns land closer
- **User:** "Now when it lands, it's still so far away that you can't see it until the weather clears. That won't be such an issue if we add a random invasion mechanic or such but for forced spawning it's quite annoying, and on top of that when the weather is released it just snaps back to clear weather. The game should change from the storm at a natural pace."
- **What the 21:57 session showed:**
  - `plugins\ReaperVI.log`: the 2 km Sovereign landed 2,517 m from the player (300 m × 6.25 = 1,875 m ahead, plus its height), with `weather released to the game` at the same moment.
  - `vise.log`: `storm fog 0.00000, held at 0.00060` — the fog hold held nothing.
  - Kerosene remembers `time_weather.Weather = 3|Clear, Cool` and runs its `weather fix`.
- **Why the fog hold did nothing** (`common.rpf/data/levels/americas/WEATHER.XML` and `data/timecycle/`, extracted with `openrage.exe` to scratch `tc\`):
  - `AM_Thunder_Storm` is not `W_THUNDERSTORM`. It is the `CLOUDSCAPE_MIXED_HEAVY` timecycle with the modifiers `W_MOD_atmos_Hipr`, `W_MOD_precip_60_rain`, `W_MOD_humidity_VeryHigh`, `W_MOD_wind_strongGusty`, `W_MOD_misc_thunderLightningMid` and others (`TC_mods_weather_modifcations.xml`).
  - `W_MOD_atmos_Hipr` sets `local_atmosphere_fog_density` to 0, so the storm has no fog to hold.
  - Its murk is:
    - the rain's fog: `W_MOD_precip_60_rain` sets `local_atmosphere_rain_fog_intensity` 0.5, `local_atmosphere_rain_height_fog_intensity` 100 and `..._falloff` 0.3; the cloudscape bases are 1 / 50 / 1
    - the far aerosol haze: `sky_scattering_aerosol_density_scale` is up to 3.68 by hour in `CLOUDSCAPE_MIXED_HEAVY`, against about 0.1–1 in `CLOUDSCAPE_CLEAR`
    - the heavy cloud (`cloud_cover` 0.7)
- **Why it snapped:** `set_storm_weather(false)` only unfroze the weather (`_SET_WEATHER_TYPE_FROZEN` false), so the game put its own weather back in one frame.
- **Fix:**
  - **New `src/weather.rs`:**
    - `begin()` notes the weather on show (`GET_CURR_WEATHER_STATE`), the freeze flag (`_IS_WEATHER_TYPE_FROZEN`) and, for the log, `_GET_FORCED_WEATHER`. It then freezes the storm in, as before (`SET_CURR_WEATHER_STATE(am_thunder_storm ×2, 1.0, true)`).
    - `release(storm_clear_s)` blends the storm into the noted weather over that long: `SET_CURR_WEATHER_STATE(storm, main, smoothstep(t))` each frame, still frozen.
    - If the game was part-way between two weathers, it then blends into that mix (30 s per whole blend).
    - It then restores the noted state and the game's own freeze flag, so the game's weather runs on from there.
    - It logs what the game shows 1 s and 8 s after the hand-back, and says if the game changed it.
    - A Reaper spawned while the storm clears brings it straight back. `shutdown()` hands back at once.
    - `_GET_WEATHER_FORECAST` is not used: VISE's two research notes give it different argument types (cell 4 an `f32*` or an `i32`).
  - **`src/natives.rs`:**
    - `set_storm_weather` is replaced by `set_weather_state`, `set_weather_frozen`, `is_weather_frozen`, `get_weather_state` and `get_forced_weather`.
    - The getters are listed in `natives-verified-1.0.2.1.md`: `GET_CURR_WEATHER_STATE` `0xCBD0EB0DF539864D` (`u64,u64,u64->`), `_IS_WEATHER_TYPE_FROZEN` `0x538F38AD956F1774` (`->b`) and `_GET_FORCED_WEATHER` `0x0A2C87B322A9F541` (`u64,u64->`).
  - **Haze hold (`scripts/reaper_vi_audio.luau`):** it now holds four values, each tick from the game's own value:
    - `local_atmosphere_rain_fog_intensity` and `local_atmosphere_rain_height_fog_intensity` × `rain_keep`
    - `sky_scattering_aerosol_density_scale` ≤ `aerosol_max`
    - `local_atmosphere_fog_density` ≤ `density`

    `fog_release` now carries `fade_s`. The hold fades out with a smoothstep over the clearing (120 s), so it ends as the storm does. It logs the game's values and the held ones 0.5, 10 and 30 s in (`storm haze N s in: …`), so the next session shows which value does what.
  - **`src/reaper.rs`:**
    - `emit_haze` replaces `emit_fog`. `storm_landed` calls `weather::release` and fades the hold over `storm_clear_s`. `on_tick` runs `weather::tick`; `shutdown` runs `weather::shutdown`.
    - **Forced spawns land at most `spawn_dist_max_m` out** (300 m × scale before; 1,100 m for the 2 km pair, unchanged for 640 m, 960 m and the Destroyer).
    - With another Reaper out, each way round (0, ±0.7, ±1.4, 2.4 rad) takes the nearest spot at least that far out that keeps `CLEARANCE_320 × (s + s_other)` from it, and uses the first within 1.1 × 300 m × scale. A temporary test (removed) gave:
      - the second of two 2 km Reapers: 1.4 rad, 2,015 m (it would have been pushed behind the player)
      - the second of two 640 m Sovereigns: 1.4 rad, 600 m, as before
  - **`src/config.rs`:** `storm_rain_fog_keep` 0.15, `storm_aerosol_max` 1.0, `storm_clear_s` 120 and `spawn_dist_max_m` 1,100 (ini keys of the same names). README updated.
- **Checks:** repo build 0 warnings, tests 4/4 (+1 ignored), `reaper_vi.dll` 814,592 B (`625ff49c569d7f2b…`). `validate-luau-scripts.py` OK (0 errors, 0 warnings; it doesn't check Luau syntax).
- **Installed** 22:18 (game closed):
  - the 2 km test asi: 820,224 B, `143f666d0f736b33…`
  - `scripts\reaper_vi_audio.luau`: 10,406 B, `8404793f170ee8d0…`
  - Backup: `backup\pre-stormclear-20261222\` (asi `a84f3197…`, script `530db40e…`, both logs).
- **Not verified in game yet.** To check:
  - the `storm haze` lines (the game's rain fog and haze values)
  - whether the Reaper shows through the storm as it lands
  - a two-minute clearing with no jump
  - the `weather:` lines 1 s and 8 s after the hand-back, to see whether Kerosene's weather fix or the game's cycle changes the weather

## 2026-12-22 — v0.6.0 pushed and zipped (Claude Code)
- **User,** after testing the storm-clear build: "looking better, anything else can be pickked up tomorrow, in the meantime please, once again, update the repo and make me a zip file".
- **What the 22:20–22:27 session logged** (`plugins\ReaperVI.log`, `vise.log`):
  - **Two storm cycles, both handed back cleanly.** The weather before was `5C46EF51 -> 4C4EFB9C at 0.94`, not frozen.
    - The second cycle cleared in 122.1 s: 120 s, plus a 1.8 s settle from 1.0 to 0.94.
    - At the hand-back, and 1 s and 8 s after it, the game showed the same `5C46EF51 -> 4C4EFB9C at 0.94`. Neither the game's cycle nor Kerosene's weather fix moved it.
    - The first cycle took 135.3 s, and its "1 s after" line came 10 s late. Game time most likely stood still for about 13 s (pause menu or a hitch): `tick` only counts the frame times it is given.
  - The second `storm in` line noted `persisted 8063D721` (Kerosene's "Clear, Cool"). Kerosene's own log shows the user changing the weather from its menu (Scattered Clouds, Sunny, Clear, Cool, Clear).
  - **Haze hold:** rain fog `0.5 -> 0.075` and rain height fog `100 -> 15` (`W_MOD_precip_60_rain`'s values, as read from the files). Later in the second cycle the values were `1 -> 0.15` and `50 -> 7.5`, the cloudscape bases. The aerosol haze read 1, so its cap of 1 changed nothing at that hour. Fog read 0.
- **Version:** `Cargo.toml` 0.5.0 → 0.6.0. `setup_reaper.py` `USER_AGENT` 0.5 → 0.6. v0.6.0 carries everything since v0.5.0:
  - canon-size builds: deeper splitting, long-triangle subdivision, LOD and HD-texture distances that scale with height, and reveal at once
  - Sovereign's beams from its arm ports, with the arms back in `fc_clav`
  - the haze hold, the natural storm clearing and the spawn-distance cap
- **`README.md`:**
  - Sovereign's bullet still counted the projector arms as separate parts. It now gives 19 rigid parts, 33 entities (19 + 2 guns × (1 eye + 6 rods)) and 21 add-on models.
  - New line: canon size with `--height 2000 --harbinger-height 2000`.
- **Builds:** 0 warnings, tests 4/4 (+1 ignored).
  - Repo (640/960 tables): `reaper_vi.dll` 814,592 B, `22c585d72076e96a…`
  - 2 km test (scratch `canon\`): 820,224 B, `e3e5ca9f0d9e1975…`. Only the version label differs from the installed `143f666d…`.
- **Installed** 22:35 (game closed): the 2 km v0.6.0 asi. Backup: `backup\pre-v0.6.0-20261222\ReaperVI.asi` (`143f666d…`).
- **Asset check before zipping:** every `reaper_*` model name in the 2 km build's tables is installed, and nothing else is. That is 213 stems, each with a `.zdr` and a `.ztyp`: Sovereign 75, Harbinger 75 and the Destroyer 63.
- **Zip:** `G:\Game Modding\ReaperVI-v0.6.0-installed.zip`, 72,612,438 B, 467 entries, SHA-256 `25fabdbb9eec680f…`, CRC test clean.
  - Contents:
    - the 2 km v0.6.0 asi
    - the 426 installed props, the 16 `.dgtex`, the audio script and the 22 wavs
    - `README_INSTALL.txt`: install steps, sizes, what's new, and to delete an older `ReaperVI_assets\` first
  - The zip holds the canon-size (2 km) Sovereign and Harbinger, as installed. The repo's default build is still 640 m / 960 m.
  - It is a personal copy that contains ME3-derived assets, so it must not be shared.
- **Git:** committed to `main` and pushed to `origin`. Only code, tools and notes go in; the assets, `.bin` banks and backups are git-ignored.
- **Pending (next session):**
  - Is the Reaper easy enough to see while it lands in the storm? If not:
    - lower `storm_rain_fog_keep`
    - lower `storm_aerosol_max` below 1 (it changed nothing at 22:20)
    - the heavy cloud can't be overridden
  - Still to check in game:
    - the Destroyer's unfold, halt to fire and 3 s charge
    - the 2 km beam reach and frame time
  - Decide whether canon size (2 km) becomes the repo's default, or the mod goes back to 640/960 m. The 640/960 props are in `backup\pre-canon-20261222\`, but they predate the arm ports, so rebuild them.
  - Possible later feature (the user's idea, not started): random Reaper invasions.

## 2026-12-23 — Canon size is the default; storm visibility tested in game; clouds lifted above the Reapers; weather yields to trainers
- **User:**
  - "Full size will be considered the default for the time being. In the meantime you can do some autonomous testing for visibility during the storm."
  - Mid-test: "Make sure to update vise before doing anything else" (done first: VISE 0.9.7 → 0.9.8, logged in `G:\Game Modding\src\MODLOG.md`).
  - Mid-test: "If I override it with kerosene or another trainer I don't want it flipping right back to where it was".
- **Canon size is the repo default:**
  - `setup_reaper.py` `--height` and `--harbinger-height` now default to 2,000 m (they were 640 and 960).
  - `src/parts_gen.rs`, `src/parts_har.rs`, `reaper_rig_meta.json` and `src/reaper_anims.bin` were copied from the 2 km build (scratch `canon\ReaperVI\`, which is now superseded). The 640/960 copies are in `backup\pre-canon-default-20261223\`.
  - README: a 2 km Sovereign and Harbinger. Sovereign has 107 entities and 75 add-on models; Harbinger has 124 and 75. Smaller builds still work, e.g. `--height 640 --harbinger-height 960`.
  - The repo build is now the 2 km build: 820,224 B before this entry's changes.
- **The test setup:**
  - Run unattended through `vodka-launcher.exe` (PLAY) → Enter on the account screen (scan-code `hold 0x0D 150`) → W → F8.
  - Shots were DevBridge screenshots through a scripted camera (scratch `st\eyecam.py`). It sits at the player's position, 0.8 m up or 45 m up (rooftop height, because the player stood beside a building), and is aimed at `reaper_sov_hull`.
  - The player was at about (−136, −38), and Sovereign landed 0.9–1.1 km away.
- **What hid the Reaper:**
  - The live timecycle values (`VISE::_GET_TIMECYCLE_VAR`) showed the volumetric cloud layer at `local_atmosphere_cloud_height` 200 m to `local_atmosphere_cloud_height_top` 1,500 m.
  - The timecycle files give the same 200/1,500 m in `W_CLOUDSCAPE_CLEAR`, `W_CLOUDSCAPE_MIXED_HEAVY`, `W_SUNNY` and `W_THUNDERSTORM` alike. Some files have a second set at 400–500 / 1,040–2,500 m.
  - A 2 km Sovereign's hull stands about 440 m up, so its body was inside the cloud and only the legs showed (scratch `st\e1.png`). The rain fog hold doesn't touch this.
- **A/B on the landed Reaper** (scratch `st\sheetB.jpg`): with overrides of 2,300 / 3,800 m set live, the whole Reaper showed under a still-overcast sky. Clearing them put the body back in the cloud.
- **Fix, the cloud lift:**
  - **Script (`scripts/reaper_vi_audio.luau`):** new `cloud_lift` event (`above_m`; 0 releases).
    - Each tick it raises the base to max(game base, `above_m`) and the top to max(game top, base + max(game thickness, 500 m)).
    - It eases in over 6 s, and back over 20 s after the release.
    - It logs `cloud layer A-B m lifted to C-D m` and `cloud layer given back to the game`. `on_unload` clears it.
    - Pre-change copy: `backup\pre-cloudlift-20261223\reaper_vi_audio.luau`.
  - **`src/reaper.rs` `on_tick`:** the tallest Reaper out (any phase but Inactive) is compared with `CLOUD_LIFT_FOR`. When it changes, the plugin sends `cloud_lift` with tallest + `cloud_lift_margin_m`, or 0 when none is out, and logs `cloud base kept above N m`. Because it works off the controllers' state, every spawn and despawn path is covered.
  - **`src/config.rs`:** `cloud_lift` (true) and `cloud_lift_margin_m` (300, clamped 0–3,000).
  - **Verified in game** (scratch `st\sheetC.jpg`, sent to the user): at 2,300–3,600 m the 2 km Sovereign is hidden only while it is above about 2.3 km. It drops out of the cloud deck and is in full view for the rest of the descent and on the ground, 1 km away, in the storm. After the despawn the script logged `cloud lift released`, then `cloud layer given back to the game` 20 s later.
- **Weather yields to trainers (`src/weather.rs`):**
  - The module notes the pair of weathers it set last and the pair before. While the storm is held, clearing or settling, it reads `GET_CURR_WEATHER_STATE` each tick.
  - If the game shows a pair that is neither, something else changed the weather. ReaperVI then:
    - stops holding and blending, and doesn't restore its earlier weather
    - puts the freeze flag back to what it was before the storm
    - logs `something else set the weather (...); ReaperVI leaves the weather to it`
  - `release()` checks this first too.
  - The comparison works because the game reports the same `am_*` name hashes that are set. The storm read back as `FA4D667F`; Kerosene logs `am_clear_cool 0x8063D721: game now 0x8063D721`.
  - A first version read the weather back in the same frame after each set. It was replaced before testing, because the game may apply a change only on its next weather update.
  - **Verified in game:**
    - **Override:** 6 s into a spawn, `SET_CURR_WEATHER_STATE(am_clear, am_clear, 1, false)` was sent through the DevBridge, as a trainer would. The plugin had held `FA4D667F` without a false trigger. On the next tick it logged that something else set the weather (`99B2C992 -> 5C46EF51`) and stepped aside. At landing `release()` did nothing.
    - **Undisturbed:** a storm cycle ran with no false trigger: storm in at 16:21:21, landed and clearing from 16:21:44, handed back at 16:23:47 (`99B2C992 -> 5C46EF51 at 0.10`), and unchanged 1 s later.
- **A crash during the test, caused by my DevBridge eval, not the mod:**
  - I called `MISC::GET_CURR_WEATHER_STATE` from Luau with the signature `->u32,u32,f32`, which passes no out-pointers. The native wrote to address 0: `vise.log` ends with `live native trampoline faulted ... writing 0x0000000000000000`, and the game closed at 16:13:18.
  - The plugin's own call passes three pointers, and its weather check wasn't due until 16:13:49.
  - Logs: `backup\pre-cloudlift-20261223\ReaperVI-test-crash.log` and `vise-test-crash.log`.
  - **Rule:** from Luau eval, call only natives with in-only signatures.
- **Builds:**
  - 0 warnings, tests 4/4 (+1 ignored), `validate-luau-scripts.py` OK.
  - Installed: `ReaperVI.asi` 823,808 B, SHA-256 `2c86006d91cb0074…`, and `scripts\reaper_vi_audio.luau` `77d217689b0e0886…`.
  - Backup: `backup\pre-cloudlift-20261223\` (asi `e3e5ca9f…`, the old script, logs).
- **Not committed or pushed** (not asked).
- **Pending (next session):**
  - A user check of the look: the lifted cloud deck makes the sky under the storm lighter than before.
  - The user may want a short fade-out of the lightning or rain when a trainer takes over.
  - Destroyer checks in game.
  - VODKA 0.9.1 is available (the launcher offers it); not installed.

## 2026-12-23 — v0.7.0 pushed and zipped (Claude Code)
- **User:** "yes, push it and make me a zip".
- **Version:** `Cargo.toml` 0.6.0 → 0.7.0. `setup_reaper.py` `USER_AGENT` 0.6 → 0.7. v0.7.0 carries the entry above: canon size by default, the cloud lift, and the weather yielding to trainers.
- **Build:** 0 warnings, tests 4/4 (+1 ignored). `reaper_vi.dll` 823,808 B, SHA-256 `b41991420d5fceef…`. Only the version label differs from the tested `2c86006d…`.
- **Installed** (game closed): the v0.7.0 asi. Backup: `backup\pre-v0.7.0-20261223\ReaperVI.asi` (`2c86006d…`). The installed script matches the repo's.
- **Asset check:** every `reaper_*` name in the repo's tables (now 2 km) is installed, and nothing else is: 213 stems, each with a `.zdr` and a `.ztyp`.
- **Zip:** `G:\Game Modding\ReaperVI-v0.7.0-installed.zip`, 72,614,467 B, 467 entries, SHA-256 `d3777a83879b247d…`, CRC test clean.
  - Contents: the asi, the 426 props, 16 `.dgtex`, the audio script, 22 wavs and `README_INSTALL.txt`.
  - It is a personal copy that contains ME3-derived assets, so it must not be shared.
- **Git:** committed to `main` and pushed to `origin`.

## 2026-12-23 — v0.8.0: a code-only release with a Windows setup app (Claude Code)
- **User:** "Go ahead with the asi and the script. If possible though make it an actual windows application so it's more user friendly." This came after they asked whether the full mod could be published, and I declined because it would redistribute EA/BioWare and Rockstar content. The release therefore ships only our own code and the prebuilt plugin. Every ME3-derived file is still built on the player's PC from their own copy.
- **Animation banks moved out of the plugin** (`src/anim.rs`):
  - **Cause:** `RAW_SOV`/`RAW_DES` were `include_bytes!` of `src/reaper_anims.bin` and `src/reaper_des_anims.bin`. These are BioWare animation data baked from ME3, so a prebuilt `.asi` would have redistributed them.
  - **Fix:** they are now `OnceLock<Vec<u8>>`. The new `anim::load_banks(<plugin dir>\ReaperVI_assets)` fills them once at load (called from `lib.rs` after `config::load_or_create`). `read_bank` accepts a file only if it is at least 28 B and starts `RVI2`..`RVI5`.
  - A missing bank logs `animation banks missing from ...: <files>. Run the ReaperVI setup...`.
  - `ReaperController::start_spawn` (`src/reaper.rs`) checks `anim::bank_ready(class.anims)` and logs `reaper: can't spawn <tag>: its animation bank isn't in plugins\ReaperVI_assets` instead of spawning. `bank_ready` tells the two banks apart with `std::ptr::fn_addr_eq`; a plain `fn as usize` compare had raised the `function_casts_as_integer` warning.
  - Tests read the banks from `src/` through `test_bank()` and fail with a clear message if the setup hasn't been run.
  - **Result:** `reaper_vi.dll` went from 823,808 B to 437,760 B (SHA-256 `48b4677b65f9df9f…`). The 386 KB difference is the two banks (213,396 B + 177,240 B). The dll holds no `RVI5` bank header and no BioWare sequence names beyond the one code constant.
- **`setup_reaper.py`:**
  - It installs both banks into `plugins\ReaperVI_assets\` (`ANIM_BANKS`). The install check counts them. Uninstall already removed the whole folder.
  - **Prebuilt mode:** if `ReaperVI.asi` sits beside the script (`PREBUILT_ASI`, a release) and the sizes equal `DEFAULT_HEIGHTS` (2000, 2000, 160), step 6 uses it and needs no Rust.
    - It hashes `src/parts_{gen,har,des}.rs` before step 5 and after it, and warns if the player's ME3 files gave different part tables than the shipped plugin was compiled with.
    - Custom sizes without cargo stop with a clear error.
    - `--build-from-source` forces the cargo build.
  - **`--detect`** prints the detected ME3 / GTA VI / vodka folders, their validity, `prebuilt_asi`, `cargo`, the Python version and the default sizes as one JSON line. The app uses it.
  - `USER_AGENT` 0.7 → 0.8.
- **The app** (`app/ReaperVISetup.cs`, `app/build_app.cmd`, `app/app.manifest`, `app/reaper_setup.ico`), output `ReaperVI Setup.exe` (54,784 B, SHA-256 `73fa300469a6ada0…`), git-ignored as `*.exe`:
  - It is WinForms, C# 5, compiled by `build_app.cmd` with `%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe`, the compiler that ships with Windows. It needs no SDK and no runtime install.
  - It finds Python 3.10+ (`py -3`, then `python`) and links to python.org if neither is there. It fills the three folders from `--detect`. Each folder has *Browse...* and a green Found / red Not valid check, using the script's own rules.
  - Options: canon sizes or custom sizes (custom needs cargo), and the sounds on or off.
  - Install / Uninstall run `setup_reaper.py --non-interactive` with `-u`. The output streams into a log box. The `[n/7]` banners drive the progress bar and the step label (`UseMnemonic = false`, so `&` shows).
  - It refuses to run while `vodka` or `game_scarlett_master` is running. It asks before uninstalling or stopping a run. A failure shows the script's last `ERROR:` line.
  - **DPI:** the first build overflowed at the user's 175 % scaling, because fonts scaled and fixed sizes didn't. Fixed sizes now go through `S(px)` = px × `DpiX/96`, the manifest is PerMonitorV2, and `AutoScaleMode` is None.
  - The icon is my own drawing (a red eye over four legs on a dark tile), made with Pillow. Nothing in it comes from ME3.
- **Verification:**
  - Build: 0 warnings, tests 4/4 (+1 ignored).
  - **The app, end to end:**
    - I backed up the live install to `backup\pre-v0.8.0-app-20261223\` (467 files, 216 MB; asi `b41991420d5fceef…`).
    - I ran the app from a staged release folder (repo files + prebuilt asi + exe) in the scratchpad, with `.tools` as a junction to `G:\Game Modding\_tools`, so nothing was downloaded.
    - It detected all three folders and Python 3.13.5, and installed in about 111 s: "Using the prebuilt ReaperVI.asi (437,760 B); no Rust needed". It gave no part-table warning. The tables, both banks and the metas were byte-identical to the repo's.
    - Install check: props 426/426, textures 16/16, audio_bridge OK, wavs 22/22. The installed asi equals the build (`48b4677b…`).
    - The junction and the `.work` extraction were removed afterwards; `_tools` is intact.
  - **In game:**
    - `ReaperVI v0.8.0 loaded`, with no missing-bank warning.
    - F8: Sovereign landed, stood on roofs, hunted and fired both projectors (17:05:28–31).
    - F1: the Destroyer landed, released the weather and walked over roofs (17:06:46 on). The HUD showed Sovereign hunting and the Destroyer on patrol.
    - No `can't spawn` lines. The game (PID 20300) and the launcher (18524), both started by me, were closed afterwards.
  - **My mistake:** I sent W and F8 in the same command that read `idle -> 44.9`, instead of checking idle first. Before F1 I checked again and waited until idle passed 60 s (74.6 s).
- **Stale metas fixed:** the committed `reaper_rig_meta.json` and `reaper_har_meta.json` still said 640 m and 960 m from before the canon default. These are builder output that the plugin doesn't read. I regenerated them with a `--skip-build --skip-install --skip-audio` run, with tools from `_tools` and the work dir in the scratchpad (deleted afterwards). Both are now 2,000 m. The part tables came out byte-identical.
- **README:** a new "Easiest: the setup app" section. Python is the only requirement for the release; Rust is only for source builds or custom sizes. The new flags, and the banks under `ReaperVI_assets`, are documented.
- **Release zip (code only, shareable):** `G:\Game Modding\ReaperVI-v0.8.0.zip`, 505,146 B, 40 entries, SHA-256 `09e88185c4811ddd…`, CRC clean.
  - Contents: the repo's tracked files, `app/`, `ReaperVI.asi` (`48b4677b…`) and `ReaperVI Setup.exe` (`73fa3004…`). The MODLOG is left out.
  - Checked: no `.bin`/`.zdr`/`.ztyp`/`.dgtex`/`.wav`/`.psk`/`.psa`/`.png`/`.pcc`/`.dds`/`#` files.
- **Version:** `Cargo.toml` 0.7.0 → 0.8.0.
- **Pending:**
  - Publishing the GitHub release: `gh` isn't installed, and the GitHub MCP server fails to connect.
  - The look of the lifted cloud deck; Destroyer polish; VODKA 0.9.1 (not installed).

## 2026-12-23 — v0.8.0 published on GitHub; full local zip (Claude Code)
- **User:** "For my local zips, always include everything please", then "As for the rest, install what you need", then "Ok signed in". This preference is saved in memory as `local-zips-include-everything`.
- **Full local zip (personal copy, must not be shared):** `G:\Game Modding\ReaperVI-v0.8.0-installed.zip`, 73,120,355 B, 509 entries, SHA-256 `063b94403cb560ce…`, CRC clean.
  - The drop-in tree from the live install: `plugins\ReaperVI.asi`, `plugins\ReaperVI_assets\` (426 props + 2 animation banks), `mods\textures\reaper_vi\` (16 `.dgtex`), `scripts\reaper_vi_audio.luau` and 22 wavs.
  - `Setup\`: the 40-file release folder (app, script, source).
  - `README_INSTALL.txt` describes both ways to install and marks the zip personal-only.
- **GitHub CLI:** `winget install --id GitHub.cli` installed gh 2.108.0 to `C:\Program Files\GitHub CLI\gh.exe`. The winget source and package agreements were accepted as part of that install. The user signed it in themselves (`gh auth login --web`, account lanadelslayo).
- **Release:** https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.8.0, tag `v0.8.0` on `e2de34aa80b8c3465c60e3784d13742dc3857a95`, published as Latest. The repo is public.
  - Assets; GitHub's digests match the local files:
    - `ReaperVI-v0.8.0.zip` 505,146 B `09e88185…`
    - `ReaperVI.asi` 437,760 B `48b4677b…`
    - `ReaperVI-Setup.exe` 54,784 B `73fa3004…`
  - **No ME3 or GTA VI content:** the zip was scanned for asset extensions before upload, and the asi carries no animation banks.
  - The first `gh release create` failed with `422 target_commitish is invalid` because I passed a short SHA. The full SHA worked.

## 2026-12-23 — Performance test with one, two and three Reapers; game crash 45 s after the third landed (no changes to the mod)
- **User:** plans pseudo-random invasions in freeroam (never in missions) with several Reapers at once, and asked what that costs. They left the game running with Sovereign out: "The game is currently running with sovereign spawned while I have a shower".
- **Method:** v0.8.0, RTX 3080 10 GB. Scratch `perf\sample.py` reads VISE's `/v1/perf` every 2–3 s for 20–30 s. Frame rate comes from the `frames` counter, so it counts real frames; the user pointed out that DevBridge `status` (90 FPS) probably includes frame generation, and the VODKA log shows `presented_each=3`. The player camera faced away from Sovereign.

  | Reapers out | Real fps | ReaperVI per frame (avg) | Worst p95 | Max | GPU | VRAM |
  |---|---|---|---|---|---|---|
  | Sovereign | 27.7 | 1.62 ms | 3.00 ms | 6.03 ms | 86% | 9,488 MiB |
  | + Destroyer (76 parts) | 28.9 | 2.44 ms | 3.31 ms | 6.28 ms | 99% | 9,504 MiB |
  | + Harbinger | 27.4 | 3.98 ms | 6.62 ms | 7.95 ms | 95% | 9,512 MiB |

  - No severe hitches during the samples. VODKA's shortest present interval was 33.4 ms, so the game looks capped at 30 fps and these frame rates can hide a cost.
  - Drawing cost with the Reapers in view was **not** measured: the game crashed first.
- **First-spawn stall:** 389 ms in ReaperVI at 19:16:14 (`vise.log`: `perf hitch: severe 390868us top ReaperVI 389287us`). `maptypes` registers all 213 `.zdr` (about 0.18 s) and 213 `.ztyp` (about 0.2 s) in one tick, once per session.
- **Crash, about 19:29:50:** `vodka.exe`, exception 0x80000003 at game image +0xD3BA82.
  - The code there is the `int3` a pool allocator (+0xD3B9D0) reaches when its free list is empty: a fixed-size game pool was full. The caller (+0xD3B8E0, from a native handler at +0x3E83890 that takes one flag and returns a handle) then registers the result with the current script. Which pool it is isn't known; the dump doesn't contain it.
  - Stack: game code, then `phonemod-v7.dll+0x3CB5E8` (`mods\phonemod-v7.dll`, PandaMart). ReaperVI isn't on the crashing stack, and logged no warnings. What filled the pool isn't known, so ReaperVI isn't ruled out.
  - The user's 2026-12-22 21:57 dump is a different crash (0xC0000409 in `nvwgf2umx.dll`).
  - Logs: `backup\three-reapers-20261223\`. Dump: `%LOCALAPPDATA%\CrashDumps\vodka.exe.1672.dmp`.
- **Pending:**
  - Repeat three Reapers with and without `phonemod-v7.dll`, to see whether the crash follows it.
  - Measure drawing cost with the Reapers in view, against the same view without them.
  - Spread the model registration over several frames.
  - Destroyer: planned steps, body tilt and foothold reach limits (discussed, not started). Invasions need several of one class at once and a mission check; neither exists yet.

## 2026-12-23 — Three Reapers with PandaMart off and on: crash not reproduced; drawing cost measured (no changes to the mod)
- **User:** "Yes, go ahead with PandaMart disabled", as the first half of the off/on comparison proposed in the entry above.
- **Setup:** v0.8.0 on **VODKA 0.9.1**. The launcher showed v0.9.1; it was 0.9.0 in the earlier tests, and I didn't install it. `mods\phonemod-v7.dll` was renamed to `phonemod-v7.dll.disabled` for the first run and renamed back before the second (SHA-256 `2dda7a576a01f6eb…` before and after). The launcher log confirms it wasn't loaded, then was. Both runs spawned F8, F1, F3 in that order after a fresh launch.

  | Run | Time with three out | Real fps (20 s samples) | ReaperVI avg per frame | Highest max | Crash |
  |---|---|---|---|---|---|
  | PandaMart off | over 6 min (19:38:54–19:46) | 22.0–29.3 | 3.7–5.2 ms | 9.40 ms | no |
  | PandaMart on | about 10 min (from 19:51:24) | 19.7–27.6 | 2.9–4.8 ms | 15.35 ms | no |

- **What this says about the 19:29 crash:** not reproduced, so neither PandaMart nor three Reapers is enough on its own. That session had Sovereign out for over 13 minutes first, and the user had been playing. A slow leak into the pool and a rare one-off are both still possible.
- **Baseline without Reapers** (fresh launch, PandaMart off): 25.9 fps, GPU 80%, VRAM 9,562 MiB, ReaperVI 0.02 ms. The game is near this PC's limits without them.
- **Drawing cost:** one fixed scripted camera (`eyecam.py 60 45`), the Destroyer close up with Sovereign and Harbinger behind it, then the same view after despawning all three. GPU 98–99% both times and under the 30 fps cap, so the cap doesn't hide the difference. From VODKA's own 5 s lines:

  | View | Frame time | Draws per frame |
  |---|---|---|
  | All three in shot | about 43.9 ms | about 6,275 |
  | Same view, none | about 42.9 ms | about 5,005 |

  - So about 1 ms and 1,270 draws for the three, from one view, measured once. Script time is the larger part.
- **One 5.5 s freeze** at 19:42:13 (PandaMart off). VODKA blames pipeline (shader) compiling with a menu open: `pso_wait_ms=5344.6`, card memory 8,642 of 8,439 MB, free PC memory 449 MB of 32 GB. ReaperVI wasn't named. Low memory is a risk for invasions on this PC.
- **First-spawn stall** again: 291 ms in ReaperVI, plus smaller ones of 56 ms and 38 ms.
- **Other mods' caught errors:** in all three sessions, while the save loads, the VODKA launcher log shows access violations (0xC0000005) that the game survives: one in `WardrobeStudio.asi+0x415F4` and three to six in Modmee Character Editor's live DLL (`live_*.dll+0x41BB2D`, called from `modmee.asi`). They come before any Reaper is spawned. No link to the pool crash is known.
- **Tool notes:**
  - `um win ps` fails with a JSON error while some window title holds a control character, which made `um win ps | grep ... || echo "not running"` report a false "not running". Use `tasklist` or `Get-Process`.
  - `CAMERA::DESTROY_ALL_CAMS` didn't resolve this time (`not_found`).
- **Logs:** `backup\three-reapers-20261223\`.
- **Pending:**
  - Watch for another +0xD3BA82 crash. If it comes back, compare how long the session ran and which mods were on.
  - Cut script time: a shared probe budget, detail by distance, and model registration spread over several frames.
  - Destroyer walking (planned steps, body tilt, reach limits), then invasions.

## 2026-12-23 — Performance groundwork: no first-spawn freeze, cheap spawning, shared probes (after v0.8.0, not released)
- **User:** "Yes" to starting the performance groundwork proposed for invasions (remove the first-spawn freeze, share the world checks between Reapers, do less for distant ones).
- **Backup:** `backup\perf-groundwork-20261223\ReaperVI-v0.8.0.asi` (437,760 B, SHA-256 `48b4677b…`) and `ReaperVI.ini` (`f20fa42a…`). `perf_log = true` was added to the installed ini for the tests, then the backup was put back (same hash).
- **Measuring first:** new `src/perf.rs`, switched on by ini `perf_log` (off by default, read at start-up). Every 10 s it logs the average and worst frame, the time per job (`parts`, `place`, `steer`, `feet`, `legs`, `guns`, `beams`, `glows`, `hunt`, `register`) and the ten costliest natives. `natives::name_of` names them. The "before" run is v0.8.0's behaviour with only this added.
- **Causes and fixes:**
  - **First-spawn freeze (286 ms):** `maptypes::request_reaper_addons_once` registered 213 `.zdr` + 213 `.ztyp` in one tick. `maptypes::pump` now does it from `on_tick`, up to 3 ms a frame (`PUMP_BUDGET`), in the same order. The spawn's wait for parts starts once that is done. It took 47 frames, longest 3.4 ms.
  - **Slow spawning (about 13.5 ms a frame while any Reaper was built, up to 54 ms):** `object_spawn::is_readable_range` and `is_exec_in_image` used `VirtualQuery`, which walks the whole region an address is in to report its size. Measured outside the game: 0.003 ms for a 1 MB region, 0.27 ms for 64 MB, 14.8 ms for 512 MB. Ranges are now checked with a one-byte `ReadProcessMemory` per page, and each executable address in the image is only asked about once.
  - **Repeated type-table searches (91 in one session):** plugins are ticked from several script programs in turn, and each has the object task type at a different token (`0xe4d`, `0x781f`, `0xaba6`, `0x9079`). Only the last one was cached. All are now kept, and checked against the program's table before use: 4 searches. This alone didn't fix the slow spawning (still 10 ms a frame), so my first explanation was wrong; `VirtualQuery` was the cause.
  - **Hidden rods and cores** were hidden and moved every frame (about 90 `SET_ENTITY_COORDS_NO_OFFSET` and 90 `SET_ENTITY_ALPHA` calls). `ReaperRig::show` now only acts on a change, with one piece a frame told again in case the game resets it. `beams` went from about 0.65 to 0.1 ms.
  - **Probes:** the 8 steering probes a frame are shared by the Reapers walking (at least 2 each), so a scan takes longer with more out. Feet are probed one at a time, each still every 0.16 s, instead of all in one frame (`feet` worst 1.8 to about 0.6 ms).
- **Tried and removed:** leaving a part where it is until it is 0.25 mrad (about a quarter pixel at 1080p) off, seen from the camera. At 1-3 km a walking 2 km Reaper moves more than that every frame, so it skipped nothing.
- **Result**, three Reapers out, same spawn order, one run each:

  | | v0.8.0 | Now |
  |---|---|---|
  | Longest frame, first spawn | 286 ms | 6.7 ms |
  | Average while building | 15 ms | 1.8-2.2 ms |
  | Average while walking (10 s windows) | 4.0-5.1 ms | 3.0-3.8 ms |
  | Severe hitches VISE put down to ReaperVI | 2 | 0 |

- **Verification:** 0 warnings, tests 5/5 (+1 ignored; new `readable_range_checks_every_page`), asi 468,480 B, SHA-256 `bc07ba68…`, installed. In game: all three spawned (107/107, 76/76, 124/124 parts), landed, walked, hunted and fired; the Destroyer was despawned and respawned; no warnings, no crash in about 2.5 min. Screenshots show the legs, beam and HUD as before. Not checked: close up on foot, or the look of the slower steering scan near towers.
- **Logs:** same backup folder (`ReaperVI-before`, `-step1`, `-step2`, `-final`, `vise-before`, `vise-final`).
- **Still `0.8.0` in `Cargo.toml`:** bump it before the next release, or it can't be told apart from the published v0.8.0.
- **Pending:**
  - `place` (moving about 210 parts one by one) is now about 2.5 of the 3.5 ms. Many hull pieces ride the same bone, so attaching them to one main piece could cut most of that. Collision on attached parts has to be tested.
  - Destroyer walking (planned steps, body tilt, reach limits), then invasions.
  - Watch for another +0xD3BA82 crash.

## 2026-12-23 — Parts on one bone attached together; back thighs no longer poke through the shins (after v0.8.0, not released)
- **User:** "yes, go ahead" to attaching the hull pieces, then, while watching the test, "I'm noticing some clipping issues in the legs while it walks".
- **Backup:** `backup\attach-parts-20261223\`: the 40 replaced or removed prop files (`assets\`), `parts_gen.rs`, `parts_har.rs`, `reaper_anims.bin`, both rig metadata files, and the logs and first test build (`ReaperVI-attach-test1.asi`, SHA-256 `17f145ab…`). The previous build (`bc07ba68…`) was replaced by that test build without a copy being kept. It can only be rebuilt from source. v0.8.0 is still in `backup\perf-groundwork-20261223\`. `perf_log = true` was in the installed ini for the tests, then the original was put back (`f20fa42a…`).

### Attaching
- **`src/rig.rs`:** every body part is attached to the first part on the same bone (`anchors`), and only that one is moved each frame. The offset is the difference of their origins, with no turn. A gun's turning barrel (`GunMount.part`) is never attached. Parts are attached when the Reaper is revealed, and again if either one is respawned. `PROCESS_ENTITY_ATTACHMENTS` is called on each carrier after it is moved, so its parts follow in the same frame. Despawning goes backwards, so carriers go last.
- **`src/natives.rs`:** `attach_entity` (`ATTACH_ENTITY_TO_ENTITY` `0x54F86920946442C7`, 14 cells, bone -1, collision on for solid parts, rotation order 2), `process_attachments` (`0xB3184092721004CE`) and `ray_meets`.
- **Ini `attach_parts`** (on; read when it spawns). With `perf_log` on, each Reaper's parts are also checked once, 20 s into its patrol (`check_parts`): how far each is from where the pose puts it, and whether rays along its axes meet it.
- **Result:**

  | | Attached / moved | Furthest out of place | Solid parts met by rays, separate | Attached |
  |---|---|---|---|---|
  | Sovereign | 55 / 14 | 0.00 m | 69/69 | 69/69 |
  | Harbinger | 58 / 11 | 0.00 m | 67/68 | 67/68 |
  | Destroyer | 23 / 38 | 0.00 m | 50/60 | 50/60 |

  - The parts the rays miss are the same ones before and after, so attaching didn't cause it. The rays only go through each part's origin.
  - Three Reapers walking, one run each: average 1.6–2.8 ms a frame (was 3.0–3.8), `place` 1.5–1.6 ms in the last four windows (was 2.1–2.5). It saves less than the number of moves suggests, because `SET_ENTITY_ROTATION` on a carrier now costs about 14 µs (was 5–6).

### Back knees
- **Cause:** the back legs' thighs (`LeftLeg01`, `RightLeg01`) end in two prongs that reach 12 m (at 320 m) past the knee, inside the shin's shell. Past about 80 degrees of knee bend they come out through the back of the shin. ME3's own mesh does the same, with its blended weights too. BioWare's walk bends that knee 51–91 degrees, and a foot lifted onto a roof takes it to 111 (new ignored test `print_leg_bends`). Attaching had nothing to do with it: it only joins parts on the same bone.
- **Fix (`tools/build_reaper_props.py` `move_knee_prongs`, `PRONG_CUT_320` 2.9):** the thigh's faces are cut across the shin's axis 2.9 m (at 320 m) past the knee, and the far side rides the shin, held where it is in idle frame 0. So it looks the same standing and stays inside the shell as the knee bends. Handing the prongs over in the bind pose didn't work: the mesh was built with a straight knee, so they stuck out in front.
- **Assets:** Sovereign and Harbinger rebuilt at 2,000 m into scratch. 12 files changed per class (`bl`/`br` `up`, `up_b`, `mid`), 8 are gone (`up_c`, `up_d`), and the other 130 are identical. The bank is unchanged. Each now has 69 body parts (was 73), so 103 and 120 entities.
- **Checked:** renders at 33, 51, 86, 106 and 111 degrees, then two 20 s recordings of Sovereign walking with its back knees bent hard: no prongs. The prongs now show as panels on the inside of the shin, with a small gap to the thigh at strong bends. Harbinger's knees were not looked at in game.

### Wrong turns
- I first took the leg in the recording for a front leg, then blamed the frozen shoulder bones. A render of each showed it was neither.
- My first cut was set for a 640 m Reaper. The installed ones are 2,000 m, so the build would have cut three times too far down. Caught before building.

- **Verification:** 0 warnings, tests 5/5 (+2 ignored), asi 475,136 B, SHA-256 `214009e2…`, installed. In game with parts attached from the start: all three spawned (103/103, 120/120, 76/76), landed, walked and fired, were removed (nothing left behind in the screenshot) and spawned again with the same check results. No warnings or crash in about 2.5 min. Not tested: crashing a vehicle into attached parts or shooting them, and standing on them.
- **Pending:**
  - Bones BioWare's walk moves that the builder freezes into the hull at idle frame 0 (at 2,000 m): `Tail02` up to 148 m, `Tail01` 79 m, `LeftClav`/`RigthClav` 58–59 m, upper claws up to 49 m, `LeftHip`/`RightHip` 23–32 m. Giving them their own parts would make the walk livelier and hide the shoulder struts that show at times.
  - The centre leg's hip pistons (`FrontClav`) hang free when that leg swings back.
  - Feet are asked to stand on roofs higher than the legs can lift them (94 m at 2,000 m; up to 134 m seen), so they go into the building. This belongs with the reach limits.
  - The beam's 2D glow starts late when a leg is near the line of sight, leaving a bare rod. The probes name the leg's own parts (`fr_up`, `fc_up_b`), with parts separate and attached. Probably their collision boxes cover more than the leg you see; not confirmed.
  - Destroyer walking (planned steps, body tilt, reach limits), then invasions. Bump `Cargo.toml` before any release.

## 2026-12-23 — Sovereign and Harbinger move their spire, shoulders, hips and claws; hull pieces no longer inside out (after v0.8.0, not released)
- **User:** "yes, go ahead" to getting the shoulders, hips, tail and claws moving; then, about a test screenshot of Harbinger from behind, "You can see through the hull".
- **Backup:** `backup\upper-body-20261223\`: the original prop files that were replaced or removed (`assets\`, 177 files), `ReaperVI-before.asi` (`214009e2…`), the first test build (`ReaperVI-body-test1.asi`, `5d3469ca…`), the builder, `anim.rs`, the part tables, the animation banks, the rig metadata, and both tests' logs. `perf_log = true` was in the installed ini for the tests, then the original was put back (`f20fa42a…`).

### Moving bones
- **`tools/build_reaper_props.py` `ANIM_BONE_SPECS`:** 12 bones that were frozen into the hull at idle frame 0 now have a pose slot and parts of their own: `Tail01`, `Tail02` (the spire), `LeftClav`, `RigthClav`, `LeftHip`, `RightHip`, and `LeftClaw02/05/08`, `RightClaw02/05/08`, each carrying its tip. The claws' inner joints stay on the hull: their pivots never move and they turn at most 2.6 degrees.
- **Bank (`reaper_anims.bin`, SHA-256 `027ac93d…`, 394,500 B, was 213,396):** 26 slots, was 14. The first 14 slots, the landing pose and the stomps are byte-identical to the old bank. In the landing pose the new bones hold their standing shape. The plugin reads the slot count from the file, so its code needed no change.
- **In the walk** the shoulders turn up to 40 and 53 degrees, the hips 18 and 29, `Tail01` 10, `Tail02` 7 more, and the claws 5-12.
- **Faces that span two parts** put every corner where it is in idle frame 0. Left in the bind pose, they made spikes at Harbinger's claws (caught in a render).
- **Spire joints (`BODY_JOINTS`):** the two sides' edges drift up to 21 m apart. Each side now carries a strip copied from the other side. It starts on its own edge and slopes under the other side, 12.5 m deep at its far end 37.5 m away. Sky seen through the joints in 60 one-sided renders (pixels, moving body against the old frozen one): Sovereign 218 against 210, Harbinger 487 against 540. My first two versions left slits: separate triangles sunk 6 m (1,521 and 2,360), then an unbroken strip still sunk 6 m at its edge (1,020 and 1,572).

### Pieces inside out
- **Cause:** `build_textured_warship_mesh` turned a piece's triangles round if they seemed to face the piece's own centre. For a hollow piece that guess is wrong, and the game only draws the outside. Today's new split made it wrong for Harbinger's `hull_j`, `hull_r` and `tail1_e`. None of the Sovereign or Harbinger pieces was affected before today.
- **The Destroyer's `head_head` was flipped too**, before today, so almost certainly in v0.8.0: the cables on its face and in its neck.
- **Fix:** the guess is gone. The meshes are wound the same way throughout. Rebuilding the Destroyer changes only `reaper_des_head_head.zdr`.
- **Why the renders missed it:** they drew both sides of every surface, and my capture of the geometry skipped the function at fault. The renderer is one-sided now.

- **Assets:** Sovereign 83 body parts (was 69), 117 entities, 85 models. Harbinger 90 (was 69), 141 entities, 92 models. Destroyer unchanged apart from the one file.
- **Verification:** 0 warnings, tests 6/6 (+2 ignored). New `sovereign_upper_body_moves_and_stays_on`; `sovereign_bank_unchanged` now checks slots 26 on. asi 477,696 B, SHA-256 `5efb104b…`, installed. In game, three out: all parts spawned (117/117, 141/141, 76/76) and 0.00 m out of place, no warnings, no crash in about 2.5 min. Screenshots from four sides show the hull whole and the spire joints closed on both, and Harbinger's back knees clean.
  - Rays meet 81/83 and 87/89 solid parts. The two missed on each are `hip_l_m` and `hip_r_m`, whose origins lie outside their meshes, and the rays only go through the origin.
  - The Destroyer's face cables were checked in a render. The in-game shots don't show them clearly.
- **Cost, three Reapers walking, one run:** average 2.3-3.1 ms a frame (1.6-2.8 before this, 3.0-3.8 before attaching), `place` 1.5-2.0 ms (was 1.5-1.6). 12 more carriers are moved for each of the two big ones.
- **Pending:**
  - The centre leg's hip pistons, feet on roofs higher than the legs reach, and the late beam glow, as in the entry above.
  - Destroyer walking (planned steps, body tilt, reach limits), then invasions. Bump `Cargo.toml` before any release.

## 2026-12-23 — The Destroyer plans its steps and grips with its feet; three Reapers no longer crash the game (after v0.8.0, not released)
- **User:** "Yes, start on the destroyer. One thing to watch. Our destroyer seems to have rigid claws on its feet while in mass effect I believe they close a bit when the leg is lifted, and spread back when weight is either put on them or going to be put on them." After watching it in game: "I'm liking how it's looking in game", "Might not be perfect but it's looking pretty good". About the crash: "I didn't close it", and "vodka was updated to 0.9.2, could that have something to do with it?"
- **Versions:** VODKA 0.9.2 (`VODKA-BUILD-ID:91e3fde53d93-20261223170129`; the user updated it from 0.9.1 at 21:51), VISE 0.9.8.
- **Backup:** `backup\des-walk-20261223\`: `ReaperVI-before.asi` (`5efb104b…`, 477,696 B), `ReaperVI.ini` (`f20fa42a…`), the 127 `reaper_des_*` files that were installed (`assets\`), `src\`, `tools\`, `reaper_des_anims.bin` (`e34dcfb0…`, 177,240 B) and `reaper_des_meta.json`. Also two test builds (`ReaperVI-walk-test1.asi`, `f79666b5…`; `ReaperVI-walk-test5.asi`, `cb347b24…`) and the logs of every test (`walk-test*`). `perf_log = true` was in the installed ini for the tests, then the original was put back.

### Planned walking (`src/gait.rs`, new)
- **Before:** the feet followed ME3's walk clip and were pulled onto the ground afterwards, so a step could be asked to go where the leg didn't reach.
- **Now** each foot picks its foothold as it lifts: straight ahead if that will do, otherwise one of 16 spots round it on two rings, or a shorter step. A spot is marked down for a height change, claws in a wall or over an edge, being near another foot, and a leg stretched past 95.5% or folded under 47% at five moments of the coming stance. Anything too tall to stand on is out.
- A standing foot and its claws stay on their spots in the world until it lifts. The body's height, pitch and roll follow the feet through springs, and it slows down when a leg is near its reach. It sets off with shorter strides and rolls to a stop when it halts to fire. Turning is tied to the distance walked.
- Footstep sounds, camera shake and the body's dip now come from real landings. `model.rs`: `catchup_steps` became `planned_steps`, on for the Destroyer only. Sovereign and Harbinger walk as before.
- `src/anim.rs`: `quat_from_two_vecs` no longer ignores turns under 0.26 degrees, which made planted feet twitch. This touches every class, very slightly.

### Claws
- **Cause of the stiff feet:** the builder had merged the claws into the shin. ME3's own skeleton moves them.
- `tools/build_destroyer.py`: 82 pose slots, and the foot's claws, dew claws and pistons are their own parts. A foot group under 20 triangles stays on the shin (126 parts became 120). The Destroyer has 135 entities, was 76.
- **Bank format RVI6:** adds the foot rigs. `src/reaper_des_anims.bin`: 522,252 B, SHA-256 `3bce49ba…`.
- The two big claws stand spread, each at its own ground height, close as the foot lifts and open just before it lands.

### The crash with three Reapers out
- **Twice:** 22:17:24, after 2 min 14 s with all three out, and 22:22:44, 10 s after calling all three. Exception `0x80000003` at game image `+0xCB5A5B`. The log to read for this is `%APPDATA%\app.skuza.vodka\logs\launcher.log`. It has the exception and the call stack; Windows leaves no report.
- **Cause: ours, not VODKA's.** The game keeps one `CScriptEntityExtension` (name hash `0xEF7129CB`) for every entity a script makes, in a list of 400, and stops itself when the list is full. Every Reaper part takes one. Three Reapers used to need 334, and the game's own scripts use 14-19. The Destroyer's new foot parts made that 117 + 141 + 135 = 393. Measured in the running game: 17 before, 152 with the Destroyer out.
- **Two more lists were on the way to the same end:** `0x3EEA2DA9` (500 slots, fills in step with the first) and `0x89F23F04` (2,000 slots, 500-1,250 used by the game alone).
- **Fix (`src/pools.rs`, new):** as the plugin loads, before the game builds these lists, the call that looks up each one's size is replaced with `mov eax, slots` (five bytes, one atomic write, only if the 24 bytes there are the expected ones). They get 4,000, 4,000 and 6,000 slots, 944 KB in all. The game's bytes go back on the first tick after the lists exist.

  | List | Pointer | Size lookup | Stock | Now |
  |---|---|---|---|---|
  | `CScriptEntityExtension` | `+0x7BC4FD8` | `+0x5B49F90` | 400 | 4,000 |
  | `0x3EEA2DA9` | `+0x7445E88` | `+0x5B49D37` | 500 | 4,000 |
  | `0x89F23F04` | `+0x8FE1080` | `+0x5ABB4C0` | 2,000 | 6,000 |

- **A Reaper is also refused** (toast and log line) if fewer slots are free than it has parts, with 60 kept for the game. This check includes `fwScriptGuid` (1,850 slots, not raised because other code reads its size; room for about eleven Reapers). The refusal has not been seen in game.
- **Other lists that fill up but are safe:** `0x80D4DB9A` (256) is full with three Reapers out, and `0x4D6735AE` (512) swings between about 250 and 505. The game checks for room in both before it adds anything. What it leaves out when they are full isn't known. `0x5A7FA136` (1,200) went from 241 to about 520.
- **Not a leak:** sending all three away gave every slot back (407 to 14).
- **Not explained:** the 19:29 crash at `+0xD3BA82` was another full list of 400 (`0x6DB663AB`). It read 0 in use in every sample today.

### Feet over open water
- **Seen while filming a landing:** one of the hind feet stood in the air over the bay. The game only keeps the map's collision in memory near the player, and where there is none `get_ground_z` returned `GET_APPROX_HEIGHT_FOR_POINT`, which over water is the shore's height (2.5 m). The big two never have collision round their feet, so theirs did the same over water.
- **Fix (`src/natives.rs`, `unloaded_ground`):** `GET_APPROX_FLOOR_FOR_POINT` (`0xB0D1AE7ACC9AEE5C`) gives the lowest point of the same map square. Where the highest is under 4 m and the lowest under -4 m, the feet now go to the lowest, 15 m down at most. It read -8.5 where feet on loaded map stood at -8. A square with a building in it as well keeps its height, so a foot can still stand too high at the water's edge.

### Checks
- **Build:** 0 warnings, tests 16/16 (+2 ignored), new: seven for the walk (flat, turning, weaving, halting, hill, town, towers), two for `pools.rs`, one for `unloaded_ground`. asi 543,232 B, SHA-256 `56badd32…`, installed. (`cb347b24…` was the build before the water fix.)
- **In game, walking:** steps up to 25 m up or down, legs at most 96% stretched, feet 0.00-0.08 m off their spots, 6-8 steps in 30 s. Claws are usually within 0.7 m of where they should be. The highest 30 s figures were 1.32 and 1.68 m. Feet stood on a round building's roof, roads and water.
- **In game, three out:** 7 min 15 s with the first list raised, then about 8 min with all three lists raised (`cb347b24…`: 22:53:29-22:57:51 and 22:58:06-23:01:35, sent away and called again between) and about 100 s with the final build. No crash, no warnings in the log. Up to 411 slots were in use, past the old limit of 400.
- **In game, landing:** filmed from the glide to the first steps. The hind feet touch first, then the front feet, the claws stay open through the brace, and the planned walk takes over without a jump. Over the marina and at the open-water spot that showed the fault, all four feet now stand in the water with the claws open. Sovereign's and Harbinger's feet look right in the city and at the water's edge.
- **Cost, all three walking:** average 2.7-4.7 ms a frame (was 2.3-3.1), `place` 2.5-3.8 ms (was 1.5-2.0). 133-139 carriers are moved each frame. The Destroyer alone: 1.4-1.9 ms.
- **Single slow frames:** up to 31 ms, about one 10 s window in eight had one over 8 ms. In the worst ones the plugin's own timed jobs add up to only a few ms. Some fall where a Reaper was sent away or a screenshot was taken; the cause hasn't been looked into.
- Rays meet 98/119 of the Destroyer's solid parts. The rays only go through each part's origin, and the ones missed are mostly shins and plates whose origins probably lie outside their meshes.

### Pending
- **From the user, for the Destroyer's gun:** "The destroyer should be able to fire its normal beam while walking but it should be able to charge up a more powerful version that it needs to be stationary to use." and "in at least one point in mass effect 3 it charges, and when it fires it thrusts it's body forward." ME3's `CB_Fire` (65 frames at 30 fps, 2.2 s) is that move, checked offline: the `Root` draws back 5 m in the first 0.53 s, lunges to 9 m in front of where it stood by 1.2 s, dropping 3 m and pitching 14 degrees, and is back at 2.13 s, with the feet planted. (Metres for the 160 m Destroyer.) The bank has the clip at half rate and only the head's part is used. The planner's feet can stay on their spots while the body moves, so the lunge can go on top.
- Invasions: several of one class, a mission check, a cap, random spawning. With the raised lists the next hard limit is about eleven Reapers; frame time will set the cap long before that.
- A Destroyer called while a big one stands near the player can land up to 1.8 km away, because it keeps clear of it.
- Update the dew claws and pistons less often at a distance: `place` is most of the cost.
- As before: Sovereign's centre-leg pistons, the big two's feet on roofs over 94 m (the planner could do it), and the beam's glow starting late near a leg. Crashing vehicles into attached parts is still untested.
- Bump `Cargo.toml` before any release.

## 2026-12-24 — Changelog written; everything since v0.8.0 pushed (no release)
- **User:** "Write up a full changelog and push everything to GitHub as it is, then work on the destroyers attacks".
- **`CHANGELOG.md`** (new, linked from `README.md`): every version from v0.1.0, from the commits and this log. The work since v0.8.0 is under "Unreleased". `Cargo.toml` stays at 0.8.0, because this isn't a release and the installed build was to go up as it is.
  - The crash with three Reapers out isn't listed as a fix: v0.8.0's three needed 334 of the 400 slots, so it only came with the Destroyer's new foot parts.
- **Checked before pushing:** the tracked and new files were copied to an empty folder and `setup_reaper.py --non-interactive --skip-install --skip-audio` was run there. It took a few minutes. All 598 props, the 16 textures, both animation banks, the three part tables and the three metadata files are identical to the installed ones or the repo's. The plugin it compiled is the same size as the installed one (543,232 B).
- **Scanned** the changes for keys, addresses and email: none. No asset files are tracked.
- **Git:** committed to `main` and pushed to `origin`. No tag, release or zip.

## 2026-12-24 — The Destroyer's two shots: one on the move, one charged with a lunge
- **User:** "The destroyer should be able to fire its normal beam while walking but it should be able to charge up a more powerful version that it needs to be stationary to use." and "IIRC in at least one point in mass effect 3 it charges, and when it fires it thrusts it's body forward."
- **Git:** committed and pushed with the entry after this one. The push before is `86fcb11`.
- **Backup:** `backup\des-attacks-20261224\`: `ReaperVI-before.asi` (543,232 B, `56badd32…`), `ReaperVI.ini` (`f20fa42a…`), `reaper_vi_audio.luau` (`77d21768…`). The source before is `86fcb11`.

### Ordinary shot (`src/reaper.rs`)
- `halt_to_fire` is gone. The charge (3 s), burst (3.4 s), head move and face plates are as they were, but it walks on through them.
- The beam only leaves the head straight ahead, so while it charges and fires it steers at what it is shooting. At a target of its own that always applies. At a spot on the ground it only applies once that is 0.22 rad off the bow (`MOVING_SHOT_SLACK_RAD`), and the spot is picked on the side it is turning to. In the first run every ground shot took over the steering, and it walked about 340 m away from the player it was hunting.
- It isn't begun at anything nearer than 65 m, and is broken off (with a log line) if the target is under 25 m away or 0.45 rad off the bow.
- Its legs don't get in the way: `print_walking_shots` (offline) finds none of 4 ranges blocked at any of 24 points in the walk, up to 14 degrees either side.

### Charged shot
- **When:** after 2 or 3 ordinary shots (`ReaperClass::charged`, `after`), at 50 m or more. It is put off by up to two more shots if there is only the ground to fire at. Shots are counted as they fire, so a charged one that finds a leg in the way is tried again. The VISE menu has a "Charged Shot" button on the Destroyer's row (`Command::TriggerCharged`).
- **Charge, 6 s:** it stops, and the steps under way are finished. The slowest took 4.3 s offline, so the draw-back can begin at 4.6 s. If a foot is still in the air then, the draw-back and the shot wait for it.
- **Lunge:** ME3's own `CB_Fire`. The bank already had it, and only the head's part was used. `AnimBank::fire_body_move` gives the body's move from the clip's first frame, and `BodyMove::apply` puts it on the whole pose after the head's part and before the feet are placed, so the planner's leg IK keeps all four feet on their spots. Measured at 160 m with `print_fire_lunge`: 3.9 m back at 0.5 s, 9.5 m forward at 1.2 s, down by up to 4.8 m, nose 14 degrees down.
  - The draw-back is slowed to 1.4 s, over the end of the charge. The thrust runs at ME3's speed as the beam fires, is held for the burst, and straightening up runs at 0.7 of ME3's speed.
  - `Gait::room_for` checks the move against the standing legs first (40 to 98.5% of their length) and scales it down if one would be over-stretched.
- **Beam, 5 s:** its own rods, `reaper_des_beam_heavy` (2.2x as thick, 40 m each; a prop can't be scaled), blasts x1.8, sweep x1.5, a ring of six blasts where it lands, stronger lights and shake, sound x1.5.

### Beam
- **It could run out short.** The rods covered 280 m, but it may fire at things 360 m away. The rig now has as many rods as the class's longest shot needs: 22 for the Destroyer (was 14), and Sovereign's and Harbinger's are unchanged. No shot that long has been seen in game.
- **The Destroyer's beam lands in the red bloom its projector charges with**, not the overlay's white-hot ball (`ReaperClass::hit_ball`), which the charged shot made bigger still. Sovereign and Harbinger keep the ball.
- 154 entities (120 body parts, 1 core, 22 + 11 rods), was 135. 123 models, was 122.
- **Assets:** the Destroyer was rebuilt with `build_reaper_props.py --class destroyer`: 244 files identical to the installed ones, 2 new, installed in `ReaperVI_assets\`: `reaper_des_beam_heavy.zdr` (10,528 B, `17d3d377…`) and `.ztyp` (720,912 B, `01589975…`). To uninstall by hand, remove those two as well.

### Checks
- **Build:** 0 warnings, tests 17/17 (+4 ignored). New: `gait::lunges_over_its_feet`, which halts at 25 points of the walk and then lunges. Feet stay on their spots (0.00 m), claws within 1 m, there is room for 60 to 100% of the move (97% on average), and the last foot is down in 4.3 s at worst. `print_fire_lunge` and `print_walking_shots` only print. asi 555,008 B, SHA-256 `a8daa8c1…`, installed. (`7ff9a42b…`, 555,520 B, was the first run's build, before the steering, impact glow and timing changes.)
- **Generated files:** `parts_des.rs` was written by the builder. The new line in `parts_gen.rs` and `parts_har.rs` was added by hand and is the same as what the generator writes. 300 `.zdr` and 300 `.ztyp` installed, as `setup_reaper.py` expects.
- **In game, two runs** (`beam_interval_s = 6`, `perf_log` on; in the second also no storm, noon and a player who can't be hurt): 29 ordinary shots and 4 charged ones. A fifth charged one was filmed only up to its draw-back, because the game was closed on it. No crash and no warnings.
  - All four charged shots braced at 4.6 s, lunged 100% of the way and fired at about 6 s. Feet 0.00 m off their spots.
  - Filmed from the side and the front: it steps while the ordinary beam fires; the charged one draws back, thrusts forward, holds, straightens up and walks on.
  - Two ordinary shots were broken off at 26 degrees off the bow: one while going round a tower, the other as Harbinger landed nearby.
- **Harbinger** was called as well and fires as before. Sovereign wasn't called in this session. Both went away cleanly while beams were firing.
- **Cost:** the Destroyer alone 1.5-2.1 ms a frame (was 1.4-1.9). With Harbinger 2.3-2.9 ms.
- **Not tested:** the "Charged Shot" button. Clicks sent by `um win drive` don't reach VISE's menu. It sets the same flags the timer's charged shots go by.
- **Seen, not looked into:** claws up to 3.3 m off their spots in some 30 s windows (highest before: 1.68 m), and one foot 1.41 m off as it climbed 18 m out of the bay where no map collision was loaded. Neither came during a charged shot.
- The ini is back to the original (`f20fa42a…`), the sound script is unchanged, and the game is closed.

## 2026-12-24 — Every beam lands in the red glow
- **User:** "Yes, swap the white balls for the red glow too", then "push it to github once you're done".
- **Backup:** `backup\hit-glow-20261224\`: `ReaperVI-before.asi` (555,008 B, `a8daa8c1…`) and `ReaperVI.ini` (`f20fa42a…`).
- **`src/ui.rs`:** the new `draw_impact_bloom` draws a red bloom where any beam lands. The white-hot ball (`draw_gaussian_orb`) is no longer used there. `ReaperClass::hit_ball` and `VisualFxData::hit_ball`, added in the entry above, are gone again.
  - The first build (`6b812454…`) used ME3's charge bloom (`draw_charge_me3`). At the big two's size its bright core showed as a flat orange disc with a hard edge. `draw_impact_bloom` keeps the same nine red rings but builds the hot middle from 14 faint discs, each a little smaller.
- **`src/reaper.rs`:** `at_the_surface` puts the glow where the beam meets the sea (z = 0). It used to be drawn at the seabed behind the water, so it sat beside the spray. New test: `beams_into_the_sea_land_on_it`.
- **Size:** about ten times as wide as the beam (`9.8 * beam_r_m * width` in radius). That is 5.5 m out from the middle for the Destroyer, as before, 12 m for its charged shot and 43 m for the two big ones.

### Checks
- **Build:** 0 warnings. Tests: 18 passed, 4 ignored. `ReaperVI.asi` is 555,520 B, SHA-256 `8407635428afdf8e…`, installed with VISE 0.9.9 (logged in `G:\Game Modding\src\MODLOG.md`).
- **In game,** noon, clear, from a scripted camera 260-300 m from where the beam lands:
  - Sovereign: 42 shots, 4 photographed, 1 of them into the sea. Harbinger: 43 shots, 3 photographed. The glow is soft-edged, sits on the end of the beam, and on the water for the sea shot.
  - No warnings or errors in the plugin's log, with all three Reapers out for the last two minutes.
- **The Destroyer's glow** uses the same drawing at its own size, but hasn't been seen with the softer middle yet. It landed too far from the player to find a target (pending item 3).
- **Seen with the test camera only:** the beam's and the glow's haze shows faintly over buildings in between. The line-of-sight test needs map collision, and the game only loads that around the player.
- The ini is back to the original (`f20fa42a…`), the sound script is unchanged, and the game is closed.

## 2026-12-24 — The Destroyer's claws and feet stay on their spots on steep ground
- **Pending item 1:** claws up to 3.3 m off their spots on steep or underwater ground, and one foot 1.41 m off.
- **Backup:** `backup\claws-20261224\`: `ReaperVI-before.asi` (555,520 B, `8407635428afdf8e…`) and `ReaperVI.ini` (`f20fa42a…`).
- **Cause, claws:** a claw can't fold shorter than about 10.3 m (its two pieces are 3.19 m and 13.2 m long). Where the shin leans far over a claw that stands higher than its foot, there is less room than that. The ankle gives way to make room, but only by 3.5 m, which wasn't enough.
- **Cause, foot:** a leg can't fold shorter than 0.39 of its reach. When the hip passed low over a foot standing on something high, nothing raised the body, so the foot was pushed off its spot. The body also came down too late after a deep drop.
- **Fix (`src/gait.rs` only):**
  - `ANKLE_GIVE_320` 7 -> 18 (9 m for the Destroyer), found in `ANKLE_TRIES` = 8 passes (was 4).
  - Claws follow the ground up to `CLAW_REACH_320` = 10 (5 m) above or below their foot, was 3 m. How footholds are chosen hasn't changed.
  - `carry_body` keeps the body high enough that no standing leg is folded below `UNFOLD` = 0.50 of its reach, raising it by `UNFOLD_LIFT_320` = 12 (6 m) at most. Its height changes faster (`HEIGHT_RATE` 1.8 + up to `HURRY_RATE` 1.0) once it is past what a standing leg allows.
- **Tests:** the test town can now have rough ground with sheer edges. New: `grips_rough_ground` (8 walks) and `climbs_quays` (18 walks). The limit for a claw off its spot went from 0.4-2.5 m to 0.1 m in every walk. All walks: feet 0.00 m and claws 0.01 m off.

### Checks
- **Build:** 0 warnings. Tests: 20 passed, 4 ignored. `ReaperVI.asi` was 555,008 B, SHA-256 `c043925bfd9de7ed…`.
- **In game,** in the bay at Bayfront: in all ten 30 s windows the feet were 0.00 m and the claws 0.01 m off, with steps of up to 22 m up or down. No warnings or errors. Photographed close up as it waded and fired.
- **The Destroyer's impact glow** with the softer middle, left open in the entry above, was photographed for an ordinary and a charged shot into the bay: soft-edged and on the water.
- The next entry's build replaced this one before the game was closed for good.

## 2026-12-24 — Feet stand on the real ground where no map is loaded, and a called Destroyer lands by the player
- **Pending items 1 and 2** (feet at the wrong height; a Destroyer landing up to 1.8 km away), and item 3 closed without a change.
- **Backup:** as in the entry above (`backup\claws-20261224\`): nothing outside the repo changed but `ReaperVI.asi`.

### Ground heights
- **Cause:** the game only loads map collision about 150-250 m round the player, so under the big two's feet there is none. REQUEST_COLLISION_AT_COORD held for 8 s on each of seven spots 300-1,530 m away loaded nothing. Without collision, the feet used GET_APPROX_HEIGHT_FOR_POINT, taken for the street's height. It is really the highest point of an 8 m square, so beside a tower a foot stood in the air at roof height, and `step_on_320` never came into it.
- **Measured** with a temporary test build: 2,444 points round the player at Bayfront, the table against real collision.
  - The table has steps of 2.77 m, rounded outwards. The street is 2.1 m over the lowest point, the seabed 1.0 m, and a roof 3.4 m under the highest (medians).
  - A square with a wall in it is as high as the roof all over, though the real ground is the street at half of its points.
- **Fix (`src/natives.rs`):** `surface` returns the street and the top of what stands on it. With collision, the top is what a probe from above hits. Without it, `settle` works from the table with the offsets above, and a roof only counts where the eight squares round it are high too. `get_ground_z`, `stand_at` and `foothold_z` are built on it; `roof_z` and `unloaded_ground` are gone.

  | Rule, over 2,135 of the points | Floats over 3 m | Floats over 8 m | Worst | Mean error |
  |---|---|---|---|---|
  | Before | 26.1% | 17.0% | 70 m | 4.80 m |
  | Now | 2.5% | 0.7% | 16 m | 1.73 m |

  The cost is that a foot at the edge of a roof goes down to the street more often: over 8 m too low at 4.7% of points, was 1.8%.
- **`src/reaper.rs`:** the big two's feet may be lifted 140.6 m (`step_on_320` + `LIFT_SPARE_320`), was 93.75 m, so they reach the 112.5 m roofs they are asked to step onto. Offline, their legs reach that over the whole walk without falling short. Their body also stays low enough for its lowest foot to reach the ground (`REACH_DOWN_320`).
- **`src/buildings.rs`:** the Destroyer's scan for towers also uses the table where no collision is loaded (`tall_ahead`). Its rays used to pass through those buildings.

### Landing spots
- **Cause:** any two Reapers kept 170 x the sum of their scales apart: 1,147 m for a Destroyer and a big one. The big two's feet only reach 430 m from their middle, and their hulls hang over 300 m up.
- **Fix:** `clearance` gives a much bigger Reaper only its feet and room to turn (`FEET_CLEARANCE_320` = 90), so 647 m for that pair. Two of a size keep the distance they had. `landing_spot` also keeps the last 700 m of a gliding Destroyer's way in clear. If no direction has a spot close enough, it takes the nearest one all round (it used to take the last one it tried).
- **Also fixed:** each Reaper only knew of the first other one that was out. With three out, one of them was ignored, both when landing and when steering clear.

### Item 3: Sovereign's centre-leg pistons are not a fault
- They aren't pistons. They are its two hanging gun arms (864 triangles each, on `FrontClav` alone), the ones the beams come from. In the pose BioWare modelled, their lower ends already hang free, about 19 m from the thigh at 640 m tall. Joining them to the leg would be wrong. Nothing changed.

### Checks
- **Build:** 0 warnings. Tests: 21 passed, 4 ignored (new: `lands_near_the_player_and_clear_of_the_others`; `finds_the_street_and_what_stands_on_it` replaces the seabed test). `ReaperVI.asi` is 556,544 B, SHA-256 `8d43d73e02654f8c…`.
- **In game,** Bayfront, all three out for over four minutes:
  - The Destroyer, called with Sovereign standing 1,100 m off, was set to land about 150 m from the player.
  - Sovereign stood on roofs up to 45 m over its lowest foot, Harbinger up to 101 m.
  - Photographed: seven of the big two's feet, on roads, the shore, a bridge end and the seabed. None of the planted ones floats.
  - The Destroyer's feet 0.00 m and claws 0.01 m off in every window. No warnings or errors.

### Pending
In the order the user confirmed on 2026-12-24: fixes first, invasions last.
1. The beam's glow starting late near a leg.
2. Single slow frames, and updating the dew claws and pistons less often at a distance (`place` is most of the cost).
3. Untested: crashing vehicles into attached parts, and the "no room" message. The 19:29 crash at `+0xD3BA82` can only be watched for.
4. The Destroyer's step planner for Sovereign and Harbinger (the user asked about it on 2026-12-24 and agreed to this place in the order). Sovereign's fifth, centre leg needs its own stepping order.
5. Invasions: several of one class, a mission check, a cap, random spawning. With the raised lists the next hard limit is about eleven Reapers; frame time will set the cap long before that.

Also: the Destroyer's own ME3 sounds (an extra, just before or after invasions). For the user to try: how often the charged shot comes and how strong it is (`ReaperClass::charged`, first guesses), and the "Charged Shot" button. Bump `Cargo.toml` before any release.

## 2026-12-24 — A beam's glow runs right up to the legs, far parts are moved only when it shows, and the slow frames explained
- **Pending items 1, 2 and 3** (the glow starting late near a leg; slow frames and distant parts; untested crashes and the "no room" message).
- **Backup:** as before (`backup\claws-20261224\`). Outside the repo only `ReaperVI.asi` changed, and the three new files below were added to `plugins\ReaperVI_assets\`.

### The glow
- **Cause:** what hides a beam was judged by the box the game fits round each part. Those boxes stick out past the legs, so glow well in view was hidden near them. Offline, a quarter of Sovereign's shots started bare, and Harbinger's muzzle flare was often missing.
- **Fix, legs (`src/shape.rs`, new):** a sight line is tested against the Reapers' real triangles, as they stand in that frame. The builder writes them from the user's own ME3 files (`write_shape` in `tools/build_reaper_props.py`; git-ignored). Self-lit parts have none, so they never hide anything. If a file is missing, the boxes are used as before.

  | File in `ReaperVI_assets\` | Parts | Triangles | Size |
  |---|---|---|---|
  | `reaper_sov_shape.bin` | 83 | 23,738 | 315,824 B |
  | `reaper_har_shape.bin` | 90 | 11,255 | 162,986 B |
  | `reaper_des_shape.bin` | 120 | 120,439 | 1,488,230 B |

- **Fix, far buildings (`hidden_by_far_map` in `src/natives.rs`):** no collision is loaded away from the player, so rays pass through distant towers and the glow showed over them. The sight line is now followed over the game's height table as well (`Tops` keeps the squares it has looked up). The table's 8 m squares are as high as the tallest thing in them, so `stands_at` puts a tower's edge halfway into its outermost squares.
- **Fix, fineness (`build_stream_2d` in `src/reaper.rs`):** a beam is tested at 33 points instead of 17, because at 17 the gaps between far towers were missed. The Reapers and the height table are tested first, which is cheap. Rays are only cast along what that leaves in view, and a stretch's end is narrowed down by whichever test hid it. Up to eight stretches of a beam are drawn, was four.
- **Checked** by freezing the game mid-shot (temporary test code, removed since) and photographing the same frame both ways, 18 shots. The glow reaches the legs' edges and Harbinger's flare is back. It stops at the edges of near and far towers and comes back in the gaps between them. One far beam looked wrongly hidden at first; marking the table's towers on the picture showed they were real, and that the 17 points were too coarse.

### Moving parts only when it shows
- `ReaperRig::apply_anim_pose` leaves a part where it is until its shift, or its turn, would move some point of it by more than 0.0003 of the view's height (`UNSEEN_MOVE`, a third of a pixel at 1080 lines), given the camera's distance and field of view. Shift and turn are judged separately, as each is its own call to the game. A part's outermost point comes from its real shape.
- Old and new, switched every few seconds in the same game: 2.56 -> 1.89 ms and 2.40 -> 1.62 ms a frame with the big two out; 4.63 -> 4.46 ms with all three and the Destroyer close by. Rotation calls fell from 65 to 39 a frame.

### Slow frames
- `perf_log` now says how much of a slow frame the game thread was really running for, and names its slowest single call. The causes:
  - Making a Reaper's parts at a call: 57 ms in v0.8.0, now 7-10 ms.
  - A check of all the parts, 20 ms with the Destroyer, that only runs with `perf_log` on. It now has its own line. Players never had it.
  - Now and then the game holds up one call for 2-4 ms, even one as small as PLAYER_PED_ID. That isn't the plugin's.

### Crashing into attached parts, and "no room"
- **Vehicles:** 13 crashes into the Destroyer at 45 and 80 m/s, with the player driving. Attached parts are solid too: `foot_fl_lo` took the car from 80 to 20 m/s, `shell_head` from 79 to 39, a shin from 45 to 26, and the hull stopped it dead. A few missed because the leg had moved on. No warnings, no game crash.
- **"No room":** with the free places faked at 50 (temporary test code, removed since), calling the Destroyer was refused with `no room for destroyer: it needs 154 script entity slots and 50 are free`, and the game and the other two went on as before.
- The 19:29 crash at `+0xD3BA82` hasn't come back.

### Checks
- The full builder run for each class, in a scratch folder, wrote the same 170, 184 and 246 model files, byte for byte, as those installed. Only the shape files are new.
- New tests: `a_far_tower_hides_what_is_behind_it`, `parts_are_moved_before_it_shows`, and `built_shapes_match_the_parts` (ignored in a fresh clone). No warnings or errors in any of the six game runs.
- The next entry's build has all of this in it.

## 2026-12-24 — Sovereign and Harbinger choose their steps too
- **Pending item 4:** the Destroyer's step planner (`src/gait.rs`) now walks all three. Before, the big two played ME3's walk clip. Their feet slipped 4-18 m a step, as most of them stood too high in the clip to count as planted.
- **Backup:** as before (`backup\claws-20261224\`). Only `ReaperVI.asi` changed outside the repo.

### ME3's big walk, measured at 2,000 m
- The 47.1 s clip holds two walk cycles, alike to within a few metres, over 500 m of ground. So each leg steps twice in a run of the clip.
- One foot swings at a time, round the body: front left, front right, back right, back left, then Sovereign's centre leg, half a clip after its other step. In ME3 a back foot is up for 2 s and a front one for 4.
- The front legs work close to full stretch: 0.98 of their 441 m.
- A foot point stands about 5 m over the ground while the sole's edge sinks 5-10 m, as the whole foot leans with its shin.

### The planner
- **Numbers per class:** `Habit` holds what used to be constants. `LIGHT` is the Destroyer's, unchanged. `HEAVY` is the big two's. `ReaperClass::gait` picks one.
- **Several steps a clip:** a leg has a list of steps (`Beat`) instead of one lift and one landing. The Destroyer's still come from its bank.
- **`HEAVY`:** every swing takes a tenth of the clip, so none darts and hardly ever two feet are up at once. The stride is ME3's. It turns up to 0.012 rad per metre (for a 320 m one), tilts little (0.05 rad at most), and its foot points stand 5 m up, as in ME3 (`sole_up_320`). There are no claws; the ground is judged under the foot point and 15.6 m ahead of and behind it.
- **Looking ahead (`foresee`):** the hull is so heavy and the front legs so near full stretch that it can't react in time. Its height now allows for where each hip will be 0.6, 1.2 and 1.8 s later, and when a foot in the air lands. Whether it must wait for a leg is judged by that leg's hip at lift-off.
- **Evened pace (`even_out`):** ME3's walking speed jumps from frame to frame (up to 83 m/s²). It is averaged over 1.4 s either way.
- **Fixed on the way:** a swing's slowest pace was a constant that suited the Destroyer. It made the big feet land early and over-reach by up to 10 m. It is `Habit::swing_pace` now.
- **Only the Destroyer walks at what it is shooting** (`ReaperClass::bow_gun`), as before.
- **Removed:** the old clip walk: foot pins in patrol, the clip's foot-plants (`check_stomp`), and its place over the ground. The pins still serve the Destroyer's landing. Footstep sounds, camera shake and the hull's dip now come from the big two's real landings.

### Checks
- **Offline:** `big_ones_walk` walks each of the two for 150 s over ten grounds: flat, two turns, two weaves, up and down an 8% slope, rough ground with 20 m steps, a town, and a town with towers.

  | Over all of them | Result |
  |---|---|
  | Feet off their spots | 0.00 m |
  | Feet landing in a tower | none |
  | Feet up at once | one, or two for a moment (Sovereign) |
  | Waiting for a leg | none, except 5-8 s of the 150 uphill |
  | Hull's hardest change of speed on the flat | 9.6 m/s² (166 before it looked ahead and its pace was evened) |
  | Fastest knee, metres a frame | 5.4 (5.9 for a foot in ME3's clip) |

- **The Destroyer's walks** give the same numbers as before the change in every test.
- **In game,** Bayfront, all three out: in every 30 s window each foot was 0.00 m off its spot, with steps of up to 101 m up or down. Harbinger waited 5.4 s and 2.2 s in two windows, on tall steps. No warnings or errors.
- **Photographed:** both walking, side on, and six of Sovereign's feet as they came down and 4 s later, on a motorway, a shore road, a lawn and the seabed. The foot stays put while its leg rolls over it.
- **Cost:** 1.9-2.6 ms a frame with the big two firing, 2.7-3.2 ms with all three. The planner itself (`feet`) is 0.02-0.04 ms.
- **Build:** 0 warnings. Tests: 26 passed, 5 ignored. `ReaperVI.asi` is 605,184 B, SHA-256 `13aeacc001bf070c…`.

### Pending
In the order the user confirmed on 2026-12-24.
1. Invasions: several of one class, a mission check, a cap, random spawning. With the raised lists the next hard limit is about eleven Reapers; frame time will set the cap long before that. The "no room" message on screen can be photographed then: its refusal has been tested, but the picture was missed.
2. The Destroyer's own ME3 sounds (an extra, just before or after invasions).

Also: the 19:29 crash at `+0xD3BA82` can only be watched for. For the user to try: how often the charged shot comes and how strong it is (`ReaperClass::charged`, first guesses), and the "Charged Shot" button. Bump `Cargo.toml` before any release.

## 2026-12-24 — Invasions
- **The user's idea:** "pseudo-random invasions in freeroam (not in any missions) … where multiple reapers could be active at once". The last item of the order confirmed on 2026-12-24.
- **Backup:** as before: `backup\claws-20261224\` (`ReaperVI-before.asi`, 555,520 B, `8407635428afdf8e…`, and the user's `ReaperVI.ini`, `f20fa42a35ab58e6…`). Outside the repo only `plugins\ReaperVI.asi` changed. The ini held test settings during the runs and was put back afterwards.

### Who decides (`src/invasion.rs`, new)
- `Invasion::tick(seen, rules, room)` is a pure state machine: it is told what is out and what the game is doing, and gives orders. `reaper.rs` carries them out (`Director`, `direct`).
- **Stages:** `Quiet` (the wait) → `Warning` (40 s: a horn 2,500 m off, the storm gathers) → `Landing` (one Reaper every 9-22 s) → `Here` (`invasion_length`) → `Leaving` (one every 3-9 s).
- **Who comes:** 45% two to four Destroyers; 35% Sovereign with one to three; 20% Harbinger, Sovereign and one to three. Cut to `invasion_most`, the big ones first. Never two Harbingers.
- **Where:** Destroyers 320-750 m from the player, big ones 1,100-2,100 m. `landing_ground` tries 12 spots and takes the one with the fewest towers and no deep water.
- **Left behind:** a Destroyer over 2,200 m away for 15 s, or a big one over 6,000 m, leaves, and another comes down near the player, unless under 75 s are left.
- **Room for one more:** the plugin under 5 ms a frame (`BUDGET_MS`), the game's own frames under 40 ms (`SLOW_FRAME_MS`), and enough free slots (`pools::free_slots`). It waits up to 45 s for room, then goes on with those that are there.

### Never in a mission
- `VISE::_IS_MISSION_ACTIVE` (`0x5649534553544F02`, `->b`, VISE 0.6 or later) reads the game's own mission flag. Tested by setting and clearing it with `MISC::SET_MISSION_FLAG` in one eval: `false true false`. If it can't be read, no invasion starts.
- Also `_IS_CUTSCENE_PLAYING` (`0x5729033625EDA6F2`), `IS_SCREEN_FADED_OUT` / `_IN` (`0x20D007B80AB8D37F` / `0x0430B50DC8065BD9`), `IS_ENTITY_DEAD` (`0x18AFB44582A4E077`) and `GET_INTERIOR_FROM_ENTITY` (`0xA89B909E4BE89767`). Polled twice a second (`natives::scene`).
- One starts only after 60 s of free roam, alive and outdoors. A mission or cutscene during one sends them all off at once and lets the storm go. A black picture (a respawn, a fast journey) removes them on the spot.

### Several of one class
- The first three `Controller`s belong to the hotkeys, as before. An invasion's are added behind them and used again. Each has its own number in the log ("destroyer #4") and its own storm bit.
- A hotkey now sends away every Reaper of its class if any is out.
- Horns take turns: a hunting or leaving horn waits until 7 s after any other Reaper's (`HORN_TURN_S`). Landing horns don't wait.

### Taking off (`Phase::TakeOff`, `fly_off`)
- The big two rise straight up, legs trailing and then folding. The Destroyer climbs away nose up at 0.55 rad. Each is removed once out of sight.

### The storm gathers (`src/weather.rs`)
- New phases `Gathering` and `Lifting`: the storm comes in over 40 s instead of at once, and can be let go from any point of that.

### An old fault: glows and banners blinking
- **Cause:** the overlay runs on its own thread and used `try_lock` on the Reapers. While a tick was running it got nothing and drew nothing for that frame: 3 of 12 test pictures with three out.
- **Fix:** each tick publishes a copy (`SHOWN`, `publish`), and the overlay draws that. All nine pictures with four out show every banner.

### Leaving Reapers aren't solid (`ReaperRig::let_go`)
- **Seen:** blue shreds across the sky in single pictures, in 5 of 54 pictures taken during or after a take-off (4 of 30 during Sovereign's), and in none of about 57 taken before any Reaper had left.
- **Checked first that VODKA and VISE don't make them** (the user's request): `ReaperVI.asi` was renamed to `ReaperVI.asi.off` and the game started as it was otherwise (VODKA 0.9.2, VISE 0.9.9, the other mods). `am_thunder_storm` was set with `MISC::SET_CURR_WEATHER_STATE`. 36 pictures of that, and 42 more with the cloud layer raised by hand as the mod raises it (`local_atmosphere_cloud_height` 200 to 2,300 m), show only the game's lightning inside the clouds. The plugin was put back afterwards (`f2bcd9acb87f2bed…`).
- **Likely cause:** a Reaper's solid parts leaving at hundreds of metres a second fling the people and cars they touch, and the game draws those stretched across the sky. What was flung was not seen directly.
- **Fix:** at take-off every body part's collision is turned off (`natives::disable_entity_collision`), attached parts are attached again without it, and parts made during a take-off are made without it.
- **After the fix:** 30 pictures of three Destroyers leaving and 36 of Sovereign leaving, none with a shred.

### Checks
- **Tests:** 35 passed, 5 ignored, 0 warnings. `invasion.rs` has 8 of them; one runs 1,868 invasions: 2-5 Reapers each, Harbinger in 365, none during a mission, the first after 902-2,350 s.
- **In game,** five runs at Bayfront with test settings (`invasion_gap_min/max = 1`, `invasion_length = 1` or `3`, `invasion_most = 1`, `5` or `8`, `perf_log = true`). No warnings or errors in any of them.

  | What | Result |
  |---|---|
  | Starts by itself | Yes: a horn, the storm gathering over 40 s (also from halfway between two of the game's weathers), then the landings |
  | Three Destroyers | 9-22 s apart; 1.1 ms a frame with one out, 1.6 ms with two |
  | Hotkey Sovereign and Harbinger called while the storm gathered, then an invasion's Sovereign and Destroyer | Four out, 3.0-3.7 ms a frame, every banner in all nine pictures |
  | All three by hotkey, then an invasion | Two Destroyers joined. With five out: 4.7-5.0 ms a frame (5.56 ms in the worst 10 s), the game's own frames 35-41 ms. No sixth came: `no room for another yet: 5 out, 4.8 ms a frame, the game's frames 35 ms, Some(544) slots free` |
  | The end | Each took off 3-9 s after the one before and was removed about 25 s later; `over, they have left` |
  | Sovereign's and Harbinger's take-off | Photographed from the ground: Sovereign's hull passed 958 m and was at 13,170 m 19 s later |
  | Mission flag set during the landings | Both took off at once, the storm began to clear, `over, a mission or cutscene began`, the next not for 300 s |
  | Picture faded to black (`CAMERA::_INITIATE_SCREEN_FADE_OUT`, then `_REVOKE_SCREEN_FADE_OUT`) | Both removed on the spot, `over, the picture went black` |
  | Player moved 4 km | The Destroyer left after 16 s and another came down 437 m from the player; Sovereign, 4 km off, stayed |
  | F1 during an invasion | Its Destroyer was removed; `over, all of them are gone` |
  | F8, F3 and F1 with five out | All five removed |

- **Not checked in game:** the menu's invasion section (the state line, Start and End, the tick box, the four sliders). The VISE menu opened, but another plugin's window lies over ReaperVI's and the test's mouse couldn't move it. The buttons call the same `ask_invasion` the tests use.
- **The 5 ms budget** is what stopped a sixth Reaper. The game's own frames were 33-36 ms there with none out, close to the 40 ms limit, so a slower scene would stop them sooner.
- **Build:** 0 warnings. `ReaperVI.asi` is 645,120 B, SHA-256 `f2bcd9acb87f2bed…`, installed. `plugins\ReaperVI.ini` is the user's own again (`f20fa42a35ab58e6…`). It has no invasion keys, so the defaults apply: random invasions on, 20-45 minutes of free roam apart.

### The save
- The 4 km test move was written into the game's autosave (`G:\Games\GTA VI\data\7952987A\saves\`, `SARC0015`). The player was moved back to (-313, -134, 3), where every earlier launch began. Later launches began there (checked in two).
- Copies of the save folder: `backup\saves-20261224\after-teleport-0941\` and `backup\saves-20261224\bayfront-before-control-test\`. The copy from 2026-12-17 is still at `%USERPROFILE%\.universal-modder\backups\gta6-reaper-lab\20261217-172632.zip`.

### Pending
1. Fighting back: ways to drive a Reaper off or destroy it (ideas given to the user on 2026-12-24; theirs to choose). ME3 has the Destroyer's `CB_HitReact`, `CB_HitReact2`, `CB_HitReact_Fire`, `CB_OrbitalHit`, `CB_OpenMouth` / `CB_CloseMouth` / `CB_IdleOpenMouth` and the death scene's own animation (`ReaperBossA1` in `BioD_Gth002_320ReaperDeath.pcc`), with the sounds `geth002_09_reaperdeath_wav` and `env_gth002_reaper_gets_up_wav`.
2. The Destroyer's own ME3 sounds.
3. For the user to try: the menu's invasion section, how often invasions should come, the charged shot's strength and its button.

Also: the game's overlay says VISE 0.9.10 is out (0.9.9 is installed). The 19:29 crash at `+0xD3BA82` hasn't come back. Bump `Cargo.toml` before any release.

## 2026-12-24 — The Destroyer's own ME3 sounds, and VISE 0.9.10

- **User:** "work on the sounds, then we can go on with the fights later", and while it was under way: "I think there's a destroyer fight on earth at the end of me3 as well".
- **Before:** the Destroyer used Sovereign's sounds for everything.

### Where they are
- ME3 has three Destroyer fights: Rannoch (`Gth002`), Tuchanka (`Kro002`) and London (`End001`). Their level pieces only name the events. The sound banks are in the persistent files `BioP_Gth002.pcc`, `BioP_Kro002.pcc` and `BioP_End001.pcc`, except the reveal roar, which is in `BioD_Gth002_220ReaperAwakes.pcc`.
- The events were traced properly (bank version 134: event, its play action, the containers under it, each sound's source id). `map_hirc_events` in `tools/resolve_me3_audio.py` takes any number inside an object as a reference, so for `reveal_roar` it returned 50 sounds instead of 1. The pack names the exact source id, so that doesn't affect it.
- London's Destroyer shares its recordings with sounds the mod already had: its fight horns are Harbinger's growls (`har_vox_*`), its horns are `horn_land` and `horn_hunt_4` / `_5`, and its laser is Harbinger's. Rannoch's laser is the same recording again.

### What plays now (`model::Sounds`, one set per class)
| When | Clip | Source |
|---|---|---|
| Landing | `des_land` (volume x1.5; recorded about 8 dB quieter than the horns) | `Play_cinedes_gth002_reaper_reveal_roar` |
| Hunting | `des_horn` (3) or `des_call` (5) | `Play_env_gth002_reaper_horn`, `Play_env_gth002_reaper_call` |
| Footsteps, legs through buildings | `des_step` (5) | `Play_gth002_reaper_foot_fall` |
| Every 8-14 s while walking | `des_servo` (5) | `Play_env_gth002_reaper_servo_down` |
| Starts to charge | `des_open`; with `beam_charge` for the charged shot | `Play_env_gth002_reaper_open_laser_cover` |
| Shot on the move | `des_laser` (4) | `Play_env_kro001_reaper_lsr_01` (Tuchanka) |
| Charged shot | `har_laser_attack`, `har_laser_a`, `har_laser_b` | the same recordings as `Play_env_gth002_reaper_laser_attack` and `_laser_stationary` |

- The `des_laser` clips last 2.0-2.6 s and fade from about 1.5 s, but the beam burns 3.4 s. `Sounds::fire_again_s` (1.6 s) plays another over the first one's fade, unless less than a second of beam is left.
- Sovereign's and Harbinger's sounds are unchanged.
- The two "feet down" thuds of the landing are still `stomp`.
- **Files:** `src/model.rs`, `src/reaper.rs`, `scripts/reaper_vi_audio.luau`, `tools/resolve_me3_audio.py` (24 more entries in `REAPER_AUDIO_PACK`, 46 in all). `setup_reaper.py` reads that list, so only its help text changed. `.gitignore` now covers `captures/`, which holds game pictures and ME3 audio.
- **For the user to choose from:** `captures\destroyer-sounds-20261224\destroyer-sounds.html`, 134 numbered clips from the three fights with the picks marked. The picks were made from ME3's event names and measured levels, not by ear.

### Checks
- The 24 clips from the pack extractor are identical to the ones on the listening page (SHA-1 of the samples).
- 35 tests passed, 5 ignored, 0 warnings.
- **In game** (two runs, VISE 0.9.10): every set was logged playing, no clip failed to play, and the charged shot fired. Both logs had 0 errors. In the second run a walking shot played two pulses, and Sovereign, out at the same time, still used `horn_land` and `horn_hunt`. How it sounds is for the user to judge.
- **Build:** `ReaperVI.asi` is 646,656 B, SHA-256 `50b6793dd904a386…`, installed with the new script and clips.
- **Backup:** `backup\sounds-20261224\` has the plugin (`f2bcd9ac…`) and script (`77d21768…`) from before. To undo, copy both back; the `des_*.wav` files are then unused.

### VISE 0.9.10
Installed the same day. Nothing in ReaperVI has to change for it. Its overlay no longer flickers when frames overlap under frame generation, which helps the beam glows and banners. The details are in `G:\Game Modding\src\MODLOG.md`.

### Pending
1. The user's verdict on the Destroyer's sounds (by number, from the listening page).
2. Fighting back (ideas given on 2026-12-24; the user said later). Its sounds are on the listening page too: four hits, a nuke and two deaths.
3. For the user to try: the menu's invasion section, how often invasions should come, the charged shot's strength and its button.
4. Bump `Cargo.toml` before any release.

## 2026-12-24 — Crash after 58 shots: the beams' script fires filled one of the game's lists
- **User:** the game crashed while they were playing, at 13:33:07, 17 min 51 s in. Sovereign had been out for 12 minutes. They had just opened Kerosene's menu and freecam.
- **The crash:** access violation writing `0x3C` at game image `+0x4481732`. Stack: `+0x4461260`, then `phonemod-v7.dll+0x3CB5E8`. No ReaperVI frame is on it. Kerosene's freecam and PandaMart's hook were only running at that moment.
- **What the game was doing:** `+0x4461230` is `SCRIPT::_REQUEST_SCRIPT_WITH_NAME_HASH_ASYNC` (`0xC1D326E309B1F532`). It registers the script it loads with the script handler (`vtable+0x98`, `+0xD3B950`). That returns null when the pool at `+0x9E24D78` (hash `0x8CB13B20`, 80-byte items, 2,478 slots) is full. The caller then does `inc dword [rax+0x3C]` without a check. A full pool is the only way to null found for a valid request.
- **What filled it (from the code and the shot count, not yet measured in game):** `FIRE::START_SCRIPT_FIRE` (`+0x3C170A0`) registers every fire in the same pool, as type 2. The beams called it once as they fired and three times at every blast, 0.11 s apart, and threw the handle away. A 4.8 s beam comes to about 100 fires. This session had 58 shots, so well over 2,478 if each one kept its slot. No native that removes a script fire was found, and going out doesn't seem to free the slot: the pool still held 1,169 after the Reapers were sent away on 2026-12-23 at 22:35, against 133 at the start of the next session.
- **Older than today's work:** the published v0.8.0 plugin has the same calls.
- **Fix:** no script fires any more. The four calls in `src/reaper.rs` and the native in `src/natives.rs` are gone. Every third blast of a beam is still explosion type 3, which should leave fire on the ground; to be checked by eye.
- **Watch (`src/pools.rs`):** the pool is now in `POOLS` with its size left alone, so a Reaper is refused when it's short. `watch` logs each pool's use at half full and at every further eighth, as a warning from three quarters.
- **Not explained:** the 2026-12-23 19:29 crash (`+0xD3BA82`, pool `0x6DB663AB`) is a different pool.
- **Checks:** 35 tests passed, 5 ignored, 0 warnings. **Not yet run in game.**
- **Build:** `ReaperVI.asi` 647,168 B, SHA-256 `b32147f98f1efe25…`, installed.
- **Backup:** `backup\fires-20261224\` has the plugin from before (`50b6793dd904a386…`), both logs, the game's crash report and the end of the launcher's log.

### Pending
1. In game: read `+0x9E24D78` before and after a run of shots, and see whether the ground still burns.
2. The user's verdict on the Destroyer's sounds, then commit and push (nothing since `ceffab4` is committed).
3. The rest of the list in the entry above.

## 2026-12-24 — Notes from the user's session: landing, legs, hitbox, bridges, and sounds for the big two
- **User, after playing:** the Destroyer still glides before its feet touch, and flew through a building while doing so. Its back legs sometimes reach too far forward, and one clipped a front leg. The hitbox is clearly bigger than the body. Sovereign's feet go through bridges. The lasers look good. The Destroyer's sounds are great, and the big two should get "the same love".
- **Source backups:** `backup\notes-20261224\`. What was installed before (asi, ini, logs, script, 605 asset files, 46 clips): `backup\notes-20261224\installed\` (270 MB).

### Landing (`src/glide.rs`, new; `src/reaper.rs`)
- **Cause of the glide:** the path ended at a slope of 7 degrees, and `glide_put` lifted the body as the legs unfolded, which cancelled the descent. The body stayed level for about 3 s, sinking at 1.7 m/s.
- **Now:** the path ends at 1.5 times its mean slope (29 degrees), and the body hangs from where its hind feet will be. Offline it sinks at 7 m/s or more until touchdown, touches at 13 m/s with its hind feet on the ground (0.0 m off), and slides 6.5 m. The whole way in takes 12.9 s.
- **Buildings:** `Glide::find_landing` tries 12 spots, 10 headings and three steepnesses (1.0, 1.4 and 1.9 times) against the map's height squares, and takes the cheapest. In a made-up town the straight way in crossed 1,108 m of building on average. The ones it found crossed 18 m on average and 280 m at worst, so in the densest places it can still clip one.
- The log says "lands N m from the straight way in" with the time it took.

### Legs (`src/gait.rs`, `src/shape.rs`)
- Tests now measure the gap between the real leg meshes from the knee down. Before, the legs met in most turning walks, and Sovereign's and Harbinger's met even straight ahead on flat ground.
- `Habit` has three new limits: how far a hind foot may reach (`hind_back_320`), the gap between claws (`claws_apart_320`), and hind feet staying behind the front ones on their side (`in_line_320`). The Destroyer's stride went from 160 to 150 and its `walk_rate` from 0.4 to 0.425, so its pace is the same.
- Every test walk keeps its legs apart, except `steep_turn` (a 30% slope while turning all the time).

### Bridges (`src/natives.rs`, `src/buildings.rs`, `src/gait.rs`, `src/reaper.rs`)
- **Cause:** where the map's collision isn't loaded, only the highest and lowest points of 8 m squares are known. `settle` takes the lowest top of the neighbours, so a deck less than about 24 m wide counted as nothing, and the foot went to the bottom of the bay. A foot also only looked under its middle: near the ground Sovereign's feet are about 62 m in radius (`foot_r_320` 10) and the Destroyer's about 9 m (`foot_r_320` 18).
- **Now:** `deck_under` finds a bridge anywhere under the foot. A square is a deck when it is 4 m or more above the sea, has water under it, and has open water within 5 squares on both sides. At least three squares are needed, so posts and buoys don't count. The foot stands on the deck, and planning adds a cost of 10 so it steps beside the bridge where it can.
- `firm_spot` moves the big two's landing by up to 22 m (at 320 m, so 138 m at full size) to keep their feet off bridges and towers.
- **Limit:** only bridges over water. A flyover over land still counts as a building by its height.

### Hitbox (`tools/collision_boxes.py`, `tools/build_reaper_props.py`)
- **Cause:** 16 boxes per part, because the donor has 16 shapes and they were written in place.
- `write_boxes` now writes the lists, tree and boxes anew at the end of the system section, for any number of shapes. The donor's 16 shapes stay where they were, unused. The first 16 boxes keep the donor's name hashes; the rest have 0.
- `fit_boxes` splits a box where that frees the most air that can be reached from outside, up to 72 boxes, and stops when a split gains less than 2 m4. Thin plates are thickened inwards to 0.5 m.
- Measured on the Destroyer: the worst overhang of `shell_head` went from 15 m to 6.4 m, and of `shell_body` from 9.4 m to 4.7 m.
- All three classes were rebuilt (`--height 2000`, `2000` and `160`; 172, 160 and 132 s side by side). The part tables, shapes and animations came out identical to the ones in `src/`.
- **Files read back (scratch `hit2\verify.py`):** 300 `.zdr`, 0 faults. 291 are solid, with 13,423 boxes (Sovereign 5,505, Harbinger 5,407, Destroyer 2,511). The largest system section is 40,656 B. The tree agreed with every box on 43,650 random rays. The graphics sections are identical to the installed ones.
- The game accepts parts with more than 16 shapes (first in-game run below).

### Sounds for Sovereign and Harbinger (`src/model.rs` `BIG_SOUNDS`, `scripts/reaper_vi_audio.luau`, `tools/resolve_me3_audio.py`)
- **Why they sounded weak:**
  - Near and far distances were still those of a 320 m Reaper. VISE plays a sound at `near / distance` beyond `near`, and not at all beyond `far`. In the user's log Sovereign's hull was 840 to 1,013 m away, so a beam (near 260) played at about a quarter. The servos (near 180, far 1,200) come from the hull, about 1,250 m up on a full-size Reaper, so standing under it they could not be heard.
  - `beam_sweep.wav` (Thessia, far-off gunships) is at -44 to -17 dB for its first 4 s, and the beam burns for 4.8 s.
  - One footstep clip and one 77 s servo clip.
- **`Controller::say`** scales the distances: `far` by the scale (6.25 at 2,000 m) and `near` by 0.6 of it. Nothing changes at 320 m or below, so the Destroyer sounds as it did.
- **46 more clips (92 in all).** Earth prologue (`BioP_ProEar.pcc`): `big_land` (14.0 s, starts at touchdown), `big_step_1..3`, `big_servo_1..4`, `sov_vox_1..9`, `sov_fire`, `sov_laser_a/b` (loops, cut to 5.0 s with a 0.4 s fade). Thessia (`BioP_Cat002.pcc`): `big_step_4..13`. London (`BioP_End001.pcc`): `big_servo_5..14`, `big_rip_1..5`, `big_leave`.
- The landing horn, the hunting horns, the charge and Harbinger's laser and growls stay. Voices take turns with the horns. Servos play every 6 to 12 s (it was 65). `big_rip` plays where a beam hits, at most every 1.2 s for each Reaper.
- **Resolver bug fixed:** `extract_wwise_streams` could take a stream's size for its offset when another sound happened to start there (`lvlevnt_proear_reaperland_wav`). It now checks the RIFF length as well. The 46 older clips export byte for byte as before.
- **Listening page** sent to the user: `_me3_reaper_extract\listening\sovereign-harbinger-sounds.html` (60 numbered clips; new ones in orange). No verdict yet.

### Checks
- 39 tests passed, 6 ignored, 0 warnings.
- **Build:** `ReaperVI.asi` 676,352 B, SHA-256 `cedadcec9bf3aa32…`, installed 14:08 with the 600 rebuilt part files and 92 clips.

### First in-game run (17:39-18:06, logs `backup\notes-20261224\ReaperVI-test1.log` and `vise-test1.log`)
- **Hitbox:** all 154 Destroyer parts and 117 Sovereign parts loaded and spawned, with no crash. Jason, dropped on nine spots of `shell_head`, came to rest 1.1 to 4.5 m from the mesh where he stayed on it (he is about 1 m from his middle to his feet). More boxes hardly help: 135 instead of 62 only takes the average gap from 2.3 to 2.0 m.
- **Landing:** hind feet down at 13 m/s with the front feet 0.87 s later. The body sank at 7.5 m/s or more until touchdown, so it no longer hangs level. Both landings went between the towers. The user, watching: "If you could increase the speed of that a bit I think it would be great".
- **Frame rate:** 27.1 fps with the Destroyer out, 27.4 without.
- **Script resource pool (`+0x9E24D78`, 2,478 slots):** 153 used with no shots fired and no Reaper out; 296 after 10 shots, 294 after 14, 351 after 25 and 406 after 34. A Reaper that is out takes some of these itself (154 parts for the Destroyer, 117 for Sovereign), so the shots account for about 100 at most. Before the fix a single beam started about 100 fires.
- **Bridges:** Sovereign landed "138 m aside, clear of bridges and towers", and later stood on the causeway at (-88, 532) for 12 s. The user, watching: the claw goes through it, and through the arena roof beside it (about (-250, 440)) too.
- **Spawning:** the user saw the Destroyer come together piece by piece. Stills taken while the HUD said "Assembling" show a leg, a ball joint and small parts in the sky.
- **Sounds:** `big_land`, `sov_vox`, `horn_hunt` and `horn_land` were logged as played. The steps, servos and beams were not in the log, because the script stopped logging after 80 clips and the Destroyer had used those up.

### Faster landing (`src/glide.rs`)
- `V_CRUISE_320` 160 to 200, `V_TOUCH_320` 26 to 40, `BRAKE_FRAC` 0.33 to 0.30, `UNFOLD_FRAC` 0.09 to 0.10, `FLARE_FROM` 0.50 to 0.56, `SLIDE_DECAY` 2.0 to 2.8, `DEROT_S` 0.85 to 0.75.
- The whole way in takes 9.6 s instead of 12.9. It comes in at 100 m/s instead of 80 and touches down at 20 m/s along the ground instead of 13. The last 50 m of height take 3.0 s.

### Feet through bridges and roofs, second fix (`src/gait.rs`, `src/natives.rs`, `src/buildings.rs`, `src/shape.rs`, `src/anim.rs`)
- **Cause 1, the claw:** Sovereign's and Harbinger's feet have no ankle, so the whole claw turns with the shin. Measured on the real meshes over a walk (`print_foot_depths`), a standing foot's lowest point went from 13.4 m under its surface to 7.5 m over it. On open ground that doesn't show; under a bridge or roof it does.
- **Now:** `Gait::rest_on` takes the points of the claw that can be its lowest (`shape::soles`, from the shapes in `ReaperVI_assets`), and `place_feet` moves the foot up or down so the lowest one is 1 m in (`BITE_M`), by 22 m at most, and never lower than the leg reaches. It eases in over 4 s after landing. In the test walks the lowest point is now never more than 1.03 m in. Where a leg is at full stretch it can still be up to 8.6 m over its surface.
- **Cause 2, the height:** the deck was taken as 3.4 m under the table's highest point. That is the median for roofs. On this causeway the road is 0.6 to 2.1 m under it (four spots measured by standing Jason on them). It is now 1.2 m (`DECK_DOWN_M`).
- **Cause 3, roofs:** a foot only looked under its middle, and where no collision is loaded it took the lowest of the eight squares round that. Over the arena it came out up to 9.3 m too low. The big two now also stand on the highest roof within 17.5 m of the foot's middle (`rest_under`, `rests_320` 2.8), if at least two squares are that high and it is between 10 m (`crush_320` 1.6) and `step_on` tall. The Destroyer's feet are unchanged, apart from the deck height.

### Coming together out of sight (`src/rig.rs`)
- **Cause:** parts were hidden with `SET_ENTITY_ALPHA` 0, and the game goes on drawing some of them. They also waited 450 m up before they were hidden.
- **Now:** until every part is there, they all wait at `-height - 200` m (`parked_z`). `reveal` shows them, and they are put in place in the same frame. This goes for all three Reapers.

### Sound log (`scripts/reaper_vi_audio.luau`)
- Each clip name is now logged the first 8 times it plays, instead of 80 clips in all.

### Build
- 40 tests passed, 7 ignored, 0 warnings. `ReaperVI.asi` 681,984 B, SHA-256 `b9e3837ca0f74935…`, installed 18:07. What it replaced: `backup\notes-20261224\installed-test1\`. Sources before this round: `backup\notes-20261224\before-roofs\`.

### Also asked
- **VODKA:** its developer is stopping development after a cease and desist, so the user may change launcher. The plugin only uses VISE's interface. `setup_reaper.py` looks for a folder named `vodka-win64` but takes another with `--vodka-dir`. The byte patches and offsets need game build 1.0.2.1 whatever the launcher.
- **People and cars:** nothing in the code hurts them under a foot. A step plays its sound and shakes the camera. Beams, and the blasts where a leg goes into a building, do damage. The legs are solid.

### Second in-game run (18:11-18:21, logs `ReaperVI-test2.log` and `vise-test2.log` in `backup\notes-20261224\`)
- **Coming together:** stills 0.9 s apart show an empty sky until the whole Destroyer is there. One small muzzle light still showed: `rig.rs` moved the projector cores to the muzzles while they were hidden. They now stay down until `reveal`.
- **Landing:** 9.6 s from the clouds to the hind feet, which come down at 20 m/s. The front feet follow 0.79 s later.
- **Sounds:** the steps, servos, beams, ground tearing, voices, landing and horns of Sovereign were all logged as played, none failed.
- **The crash fix is confirmed.** The script resource pool held 346 entries after 12 shots with no Reaper out. Read out and sorted by type (scratch `claw\kinds2.py`), none is a fire (type 2). 208 are the mod's own part models (type 15), one each, so at most about 300 for all three Reapers. The other 138 are the game's.
- **User:** "Looks like the legs are floating in the air at points other than the ground". Measured: one foot stood 47 m over the ground beside a building, others 5 to 11 m.
  - **Cause:** the new `rest_under` lifted a foot if any two squares within 17.5 m of its middle were high, whether or not the claw was over them. `deck_under` did the same within 62 m of a bridge.
- 18:21:31: the game crashed (`0xC0000005`) about 2 s into a start, before VISE had loaded the plugins (`ReaperVI.log` was still the last session's). It had been closed 8 s earlier. The next start was fine.

### Feet stand on what is under most of the claw (`src/gait.rs`, `src/natives.rs`, `src/buildings.rs`, `src/model.rs`)
- `rest_under` is gone, with `rests_320` and `crush_320`. A foot's sole now looks 9 m round at most for a bridge (`ReaperClass::sole`). `firm_spot` still keeps the whole foot, 62 m, off bridges.
- `Gait::score` already looked under both ends of the big two's claws (15.6 m ahead of and behind the middle). The foothold's height is now the middle one of those three, and a step under the claw costs 1 for each m at 320 m (`UNEVEN_COST`), so it prefers spots that are level all along it.
- The body comes down a little for a foot that has to reach lower to stand (`Gait::down`).
- The walk tests now measure the lowest corner of the whole claw. They took a sample of its points before, which put Harbinger's up to 8.6 m high when it wasn't. In all test walks it stays between 1.03 m in and 4.4 m over (`sov_turn`), mostly under 3 m.
- 39 tests passed, 7 ignored, 0 warnings. `ReaperVI.asi` 684,032 B, SHA-256 `b55b217de51008d3…`, installed 18:21. What it replaced: `backup\notes-20261224\installed-test2\`.

### Third in-game run (18:22-18:29, build `b55b217d…`, logs `ReaperVI-test3.log` and `vise-test3.log`)
- `tips.py` followed Sovereign's claws for 75 s after it landed by the bay, 14 of them. It gives each claw's lowest point against the map's table; `grid.py` then stood Jason on six of those spots for the real height.
  - No foot stood high over the ground. On the street at (-581, -333) and (-347, 86) the claw was 1.3 m and 1.5 m in, on the highway at (-970, 261) 1.9 m in.
  - At (-1002, 384) it was 1.8 m over the surface Jason came to rest on.
  - Two went through a raised road: 9.0 m at (-658, -349), 4.1 m at (-1001, 717).
- The muzzle light wasn't checked: no Destroyer was called in this run.
- The user closed the game after Sovereign had been sent away. No crash was logged.

### Feet stand on what is really under the claw (`src/gait.rs`)
- **Cause:** `score` looked 15.6 m straight ahead of and behind the foot's point. The claws point outwards, so that isn't where they touch. The walk tests now compare each claw's lowest point with what is under it: it lies up to 20 m from the foot's point, on a line of its own for each leg. In the test towns 48 of Sovereign's 863 samples and 42 of Harbinger's 692 were over 4 m out, the worst 76.5 m through a block. Making uneven spots dearer didn't help while it looked in the wrong places.
- **Fix:** `rest_on` takes from the walk clip where each claw's lowest point is at 5 moments of the leg's stance (`Gait::tread`, `TREAD_N`). `Gait::stand` looks under all 5 and stands on the middle height. Uneven spots cost 6 for each m they differ on average, at 320 m (`UNEVEN_COST`). `begin` uses the same rule for the feet it lands on. The Destroyer has claws of its own and is unchanged.
- **Tests:** in the towns no sample is over 4 m out, and 1 of 863 with towers (4.1 m over). `big_ones_walk` now fails above 1%. The sea bed test, made of sheer 20 m steps under water, is allowed 8%; it was at 49 of 867.
- 39 tests passed, 7 ignored, 0 warnings. `ReaperVI.asi` 686,592 B, SHA-256 `4924ce4aa50940bd36eae62869cbd0112a4f9cb708b69d42ca6067e7b101f2cd`, installed with the game closed. What it replaced: `backup\notes-20261224\installed-test3\`; source before it: `gait-before-level.rs`. (For a few minutes `51fa69bf…` was installed, built before the sea bed limit was set. The game wasn't started with it.)

### Fourth in-game run (18:39-18:46, build `4924ce4a…`, logs `ReaperVI-test4.log` and `vise-test4.log`; the user started and closed the game)
- **The Destroyer's arrival is right:** stills about 1 s apart show an empty sky, then the whole Destroyer, and no pink light.
- **Sovereign, 15 steps in 60 s (`tips2.py`):** where the pictures show the claw, it stands on the street or the shore, about 1 m in. But 6 s after touchdown a hind leg stood through a raised ramp at (-992, 675). At (-459, 912) and (-674, 852) the map has something 122 m and 27 m high in the claw's square; the pictures don't settle whether it went in.
- **Harbinger, 12 steps in 50 s:** the same ramp at landing, then streets and highways. Its pictures weren't looked at.
- **Cause at landing:** `firm_spot` only kept the middle of each foot off bridges and towers.

### Landing and walking on level ground, tuned over the real city (`src/gait.rs`, `src/reaper.rs`, `src/natives.rs`, `src/buildings.rs`)
- **New test, `big_ones_in_the_city` (ignored; needs `GAIT_MAP`):** walks both over the map's own height table, by the plugin's own rules (`natives::by_table`, `buildings::stand_on`). The table was copied from the running game with scratch `land\dump.py`: 270 x 290 squares, x -1520 to 640, y -880 to 1440. It is Rockstar's data, so it stays in the scratch folder and is not committed.
- **Landing:** `Gait::land_at` takes over from the loop in `firm_spot`. It tries the spot asked for and 48 round it, up to 24 m at 320 m, and also counts how uneven the ground is where each claw touches. Feet that come down over 4 m wrong or in a tower: Sovereign 70 of 240 before, 5 after; Harbinger 57 of 192 before, 4 after.
- **Walking:** each of the five places a claw touches that is over 3.5 m off the rest now costs a foothold 8 (`ASTRAY_M`, `ASTRAY_COST`). The rings it searches are at 8.4 and 19.6 m (were 6 and 14), at 320 m.
  - Checks over 4 m out, both Reapers, 12 places: 416 of 6,613 (6.3%) with the build before, 125 of 6,657 (1.9%) now. The costs were tuned on six of the places; on the other six it went from 7.0% to 1.8%.
  - What is left is mostly one end of a claw over a drop for part of a step.
- 39 tests passed, 8 ignored, 0 warnings. `ReaperVI.asi` 687,104 B, SHA-256 `d5962b1d84c18e4fcb2b8df0d6d940754bd78ffb0e86f49f35beea6b8aa25f12`, installed with the game closed. What it replaced: `backup\notes-20261224\installed-test4\`; source before it: `*-before-city.rs`.

### New launcher: LarpMoreBetter 0.8.1 (`G:\Games\Larp More Better\`), and black Reapers on it
- The user moved from VODKA to LarpMoreBetter, with its own copy of VISE and the mods in `bin\` (`bin\plugins`, `bin\scripts`, `bin\mods\textures`, `bin\vise.log`). `ReaperVI.asi` (`d5962b1d…`), the assets and the sounds there are the same as in `vodka-win64`.
- **Symptom:** "the reapers are black when they spawn using this launcher".
- **Cause:** `bin\vise.log`: `[vise-textures] game folder not found; set VISE_GAME_DIR to the folder containing data/ttdb; standby (nothing hooked)`. It looks for `data\ttdb` beside the running program, then in `game\` beside `bin` (`find_game_root` in VISE's `vise-textures/src/runtime.cpp`). VODKA had a junction for that, the new folder didn't, so none of the 16 textures were added.
- **Fix:** the same junction, made by hand: `G:\Games\Larp More Better\game\data` to `G:\Games\GTA VI\data`. Nothing was there before. To undo it, remove the link only (`rmdir "G:\Games\Larp More Better\game\data"`), never with a recursive delete. A new release goes in a fresh folder (its README), so it needs the link again; `setup_reaper.py --vodka-dir <its bin folder>` also makes it.
- `ttdb_props_1_3.ttpf` can be read through the link. Not yet seen in game.
- `setup_reaper.py` still looks only for `vodka-win64` by itself.
- VISE's DevBridge was off there. With the user's OK, `[dev_bridge]` (port 19660, this PC only, as on VODKA) was added to `bin\vise.ini`. The file as it was: `backup\notes-20261224\larp\vise.ini`.

## 2026-12-24 — A ReaperVI page in the pause menu, under VISE Plugins

**Asked for:** "push anyway, then add the options to the menu". The push came first: commit `e778056` on `main`, everything up to the landing and walking on level ground, before its in-game check.

**First try, taken out again:** a script (`reaper_vi_settings.luau`) that added six switches to the game's Settings with `vise.gameui.settings`. VISE took them (`vise.log`, 19:50 start: "6 switches added to the game's Settings"), but the user looked in the VISE Plugins menu: "There's no reaper options in the vise plugins menu". Its sources and build are in `backup\menu-20261224\settings-script\`.

**That run also showed, on LarpMoreBetter:** `[vise-textures] game folder: G:\Games\Larp More Better\game` and "pool ready: 0 replaced, 16 added", so the link to the game's data works and the Reapers' 16 textures are in. The Reapers themselves were not looked at. The game was closed normally at 19:51:43 (exit code 0).

**How VISE Plugins works** (VISE 0.9.10, `core/src/pause_plugins.cpp`, `docs/abi.md`): it lists the plugins that call `register_pause_entry` (ABI 1.5, in one shared list since 0.9.8). A plugin draws its own page from its HUD callback and reads the keys itself. VISE only keeps the game's menu still (`set_pause_page_active`, `on_command`) and takes the focus back (`return_to_pause_entry`).

**What it is now:**
- `src/pause_page.rs` (new): the entry "ReaperVI" and its page. For each Reaper: call it, or send it away, fire, horn and (Destroyer) charged shot. Start or end an invasion. Six switches (random invasions, fire, storm, buildings, solid bodies, status banner) and six values (both gaps, length, most at once, time between shots, volume). Changes count at once and go to `ReaperVI.ini` when the page is left; only the changed lines are rewritten (`config::save_these`). While the page is up, the glows and banners aren't drawn.
- `src/pads.rs` (new): keys, mouse, XInput, and other pads through the SDL3 that is loaded, as VISE reads them for its own list.
- `src/vise_abi.rs`: the pause entry calls, and `draw_text_px`, `measure_text_px` and `draw_rect_gradient` of the drawing table. The plugin now says ABI 1.10 (was 1.7) if the host has it.
- An older VISE has no such list. The log says so, and the Insert menu still has everything.

**Known limit:** nothing tells a plugin that the pause menu has closed. VISE holds back every press while the page is up, so only its Back should close it. If something else ever did, the page would stay on screen until Esc or B.

**Build:** `ReaperVI.asi` 748,032 B, SHA-256 `8d476b10c98ede246d1aad1b118a279bc73e02adac3f0cb533b020b7bd951420`, 0 warnings. Tests: 45 passed, 0 failed, 9 ignored (new: the page's layout, mouse, settings and commands, and the ini's changed lines). `print_page` prints the page's drawing calls; drawn from those at 2560x1440 the page fits and nothing overlaps.

**Installed** in `G:\Games\Larp More Better\bin\plugins` only; `scripts\reaper_vi_settings.luau` was removed there. The old `vodka-win64` still has build `d5962b1d…`. Backups: `backup\menu-20261224\` (sources, `installed-larp\` with the plugin as it was, `after-settings-script\` with the logs of the 19:50 run).

**Checked in game by the user** (session from 20:07:55 on LarpMoreBetter): "Menu settings are working great". The log has "ReaperVI is under VISE Plugins" and "saved invasions = false, storm_weather = false", and no warnings or errors.

## 2026-12-24 — Reapers keep out of each other's way, and the Destroyer walks quicker

**Reported:** "I've noticed the destroyers during an invasion if their paths cross, they just walk through each other", then "it'd be nice if they walked just a bit quicker".

**Cause** (`steer_clear_yaw` in `src/reaper.rs`): a Destroyer's legs reach 79 m from its middle (`print_reach` in `src/gait.rs`: 158 at 320 m), so two touch at 158 m. They only looked at each other from 170 m, and a Destroyer needs a circle of 91 m radius to turn. It also ignored the other one once it pointed 1.4 rad away from it, a tower detour replaced the heading altogether, and nothing ever made one stop.

**Fix:**
- `src/traffic.rs` (new). Five times a second each Reaper foresees where every other one is going (its heading, pace and turning circle) and tries 17 headings, each on full and on short strides, and standing still. It takes the one that costs least: leaving its course, towers in the way (from the last scan, `Buildings::open`), coming near another, and waiting, which costs more the longer it lasts. They choose in turn, each knowing what those before it chose, and all dislike turning left a little, so two that meet pass on the same side. A wait lasts at least 3 s.
- One that is landing counts as standing where it will come down, and a gliding one's way in counts too.
- `src/gait.rs`: short strides (`Habit::tight`: a fifth of a full one for the Destroyer, two fifths for the big two), at three quarters of the usual turning rate, so it can turn nearly on the spot with every standing foot planted. `traffic::room_ahead` shortens the strides of one that has come too near anyway.
- The log says when one "walks round", "waits" or "goes its own way", and how far off the nearest other Reaper is.

**Pace:** the Destroyer's `walk_rate` is 0.52 (was 0.425): 7.8 m/s on average instead of 6.4, with a 9.6 s step cycle instead of 11.8. It comes to a stand sooner (`ROLL_OUT` 3.6, was 2.5), or the charged shot's lunge had less room.

**Tests:** 47 passed, 0 failed, 13 ignored, 0 warnings.
- `they_dont_walk_through_each_other`: 60 random runs of five minutes for each of seven mixes (two to four Destroyers, with and without towers, and with one or both of the big two), with hunts and charged shots. No two came nearer than 0.98 of the distance at which their legs can touch. One waits 0.6 to 3.4% of the time, and none stood longer than 23 s, a 12 s charged shot included. With the old rule, two Destroyers alone walked through each other 42 times in 60 runs.
- `turns_in_little_room`: all three, on flat ground and in a town, 32 turns begun at different moments of a step.

**Known, and not new:** stepping straight off a sheer 33 m wall, a hind leg may swing past a front one on its inside and touch it: 2 of 36 tries at the old pace, 4 of 36 at this one (`survey_paces`). Two attempts to keep them apart by the choice of foothold did not help and were taken out. The test case that meets it (`quay33/0/8`) no longer counts it as a failure.

**Build:** `ReaperVI.asi` 758,272 B, SHA-256 `4ee524cde31d72d6deb03abea4a65a83566ba92a79fecb5fa2d5b97f69f39ea9`, installed in `G:\Games\Larp More Better\bin\plugins` with the game closed. What it replaced (`8d476b10…`), with its ini and log: `backup\traffic-20261224\installed-larp\`; the sources before: `backup\traffic-20261224\`.

**Not checked in game yet.**

## 2026-12-24 — v0.9.0: the setup works with any launcher, and a release

**Asked for:** "Update the repo, and update the builder to match and create a release of it as well please", then "the builder needs to be launcher agnostic too".

**What the setup got wrong:** `detect_vodka_dir` only looked for folders called `vodka-win64` or `vodka` near GTA VI, so on this PC it picked the old launcher. Any folder with a `plugins` folder passed as valid. The app told whether the game was running by the program names `vodka` and `game_scarlett_master`, so it missed `larp.exe`.

**Now** (`setup_reaper.py`):
- `scan_folders` looks through every drive (three folders deep), the user's own folders, Steam's libraries and `%LOCALAPPDATA%`, side by side, for `vise_core.dll`, the one file VISE puts in every launcher it runs on, and for GTA VI itself (`levels.rpf` with `data\ttdb`). Names don't count. It leaves out backups, links, and a VISE download that was only unpacked (no `vise.log` and no program beside it). If its 40 s ever run out it says which places it didn't finish.
  - The first version listed all of `%LOCALAPPDATA%` (8,368 of 13,539 folders) and ran out of its 12 s on a cold disk, so it named the wrong launcher. It takes about 1 s now.
- With several launchers it takes the one whose `vise.log` is newest and lists the others. `normalize_runner_dir` also takes the launcher's own folder, or one inside the right one.
- `is_in_use` asks Windows for write access to `vise_core.dll` and `ReaperVI.asi` (nothing is written). A sharing violation means the game is running from there. It is checked before the long build, and before uninstalling.
- The link to the game's `data` for `vise-textures` was already made beside any launcher's folder. If it can't be made, the message now says to set `VISE_GAME_DIR`, which VISE reads before anything else.
- `--runner-dir` replaces `--vodka-dir`, which still works. `--detect` gives `runner` and `other_runners`.
- **The app** (`app/ReaperVISetup.cs`): the same rules, no launcher names, and the other launchers found are listed in its log.
- Version 0.9.0 in `Cargo.toml`, the app and its manifest. `README.md` and `CHANGELOG.md` updated.

**Checks:**
- A test tree with launchers of made-up names and layouts, a VISE download, a backup copy and a folder without VISE: the three real ones were found, newest first, and nothing else. In use only while a DLL there was loaded. The link was made once, then removed without touching what it pointed at.
- The app's own checks, called without showing it, and its window drawn off screen: the folder above and one inside both lead to the right one, and it knows when a DLL there is loaded.
- **The whole setup** (`setup_reaper.py`, 7 min 2 s), from a staged release folder with the prebuilt plugin, into a made-up launcher folder (`Some Launcher\run`, with only VISE's files in it): exit code 0. All 605 files in `ReaperVI_assets` (600 props, 2 animation banks, 3 shapes), the 16 textures, the 92 sounds, the audio script, `ReaperVI.asi` and the three part tables are byte for byte the ones installed in LarpMoreBetter and in this repository. It made the texture link, which was removed afterwards. Uninstalling from that folder was run too.
- `Install` was not clicked in the app itself. It starts this same script.
- `cargo test --release --offline`: 47 passed, 13 ignored. The build has 0 warnings.

**Built:** `ReaperVI.asi` 758,272 B, SHA-256 `adef1b5d7a522e52941a52d752283a0118646fad8b871164ee1e9dd73f87d261`, installed in `G:\Games\Larp More Better\bin\plugins\`. `ReaperVI Setup.exe` 55,296 B, SHA-256 `4e545d40ba0d22c0be223d5bc15e0916df46292ae97202e253aeafe83abf016e`.

**Backups:** the files as they were before are in `backup\release-0.9.0-20261224\`. The plugin installed before is `backup\traffic-20261224\installed-larp\ReaperVI.asi` (`8d476b10…`); the one between them (`4ee524cd…`, the entry above) was never run in the game and was replaced without keeping a copy.
- **Not checked in game:** this build has not been run in the game yet.

**Published:** commit `4f511b212baa9c7cf78f5e204e90ea6832dfe9dd` on `main`, tag `v0.9.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.9.0>. GitHub's digests match the local files.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.9.0.zip` (also in `G:\Game Modding\`) | 797,914 B | `77beb66ee0f69691b1ec1ceb278cff8006d57b4d4fecf9164dd086a2ba4e12ec` |
| `ReaperVI.asi` | 758,272 B | `adef1b5d7a522e52941a52d752283a0118646fad8b871164ee1e9dd73f87d261` |
| `ReaperVI-Setup.exe` | 55,296 B | `4e545d40ba0d22c0be223d5bc15e0916df46292ae97202e253aeafe83abf016e` |

The zip has 50 files: the tracked ones without this log, the plugin and the app. It was scanned for asset files, and the two programs for personal paths: none.

## 2026-12-24 — v0.9.1: a broken texture link is replaced, and the app says when something needs doing

**Asked for:** the user asked "will this have the linking issue with the data?" and, told of the two gaps below, "Also do that small fix please". Before that: "Make sure the readme mentions the vise p[lugins menu".

**The gaps in v0.9.0:**
- After GTA VI is moved, `game\data` beside the launcher's VISE folder still exists as a link that leads nowhere. `mklink` then failed, so the Reapers stayed black, and the warning didn't say to delete the old link.
- The app's closing message said "ReaperVI is installed" whatever the script had warned about.

**Now** (`setup_reaper.py`, `app/ReaperVISetup.cs`):
- `is_dead_link`: a junction or symbolic link whose target is gone or empty. `ensure_vise_textures_junction` takes such a link away (`os.rmdir`, which removes only the link) and makes a new one. A link to a folder with something else in it, and a real folder, are left alone, and the message says what to do.
- It also no longer stops with an error when `game` beside the launcher is a file. A valid `VISE_GAME_DIR` counts, because VISE goes by it first. The old check took the current folder for it when the variable wasn't set.
- `needs_attention` collects what the user has to know. The script prints it again at the very end, one to a line starting with `ATTENTION:`. The app shows those lines in its closing message, with a warning icon. It also waits for the script's last lines now before it closes the run.
- The closing message and the last line of the script mention VISE Plugins > ReaperVI.
- `README.md`: the pause-menu page is in the features, the install steps and the controls (with a table of what is on it), and there is a paragraph on black Reapers.
- The plugin's code is unchanged except for its version number.

**Checks:**
- Links: a moved game, a good link, an empty folder left behind, a link to another folder, a real folder, a link that can't be made, a wrong GTA VI folder, and textures beside the launcher. Each did the right thing and nothing behind a link was touched.
- The app ran a stand-in script three times (with, without and with an `ATTENTION:` line after 300 others). It picked up the line each time and forgot it before the next run. The message box itself was not opened; its text was read.
- `cargo test --release --offline`: 47 passed, 13 ignored. 0 warnings.
- **The whole setup** (6 min 26 s, reusing the extracted ME3 files), from the staged release folder into a made-up launcher folder whose `game\data` led to a folder that was gone: exit code 0. It took the dead link away, linked `G:\Games\GTA VI\data`, and had nothing for the user's attention. The 605 files in `ReaperVI_assets`, the 16 textures, the 92 sounds, the audio script and the three part tables are byte for byte the installed ones. The test's link was removed afterwards.
- **Not checked in game:** neither v0.9.0 nor v0.9.1 has been run in the game yet.
**Published:** commit `33cc6568be7393b498ca58b725fa7bc6a8baff4e` on `main`, tag `v0.9.1`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.9.1>. GitHub's digests match the local files.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.9.1.zip` (also in `G:\Game Modding\`) | 799,774 B | `5fc6b0ee4880777e1f16caaeaf1986d1071370a7c103145c64de920ed80ba7e8` |
| `ReaperVI.asi` (also installed in LarpMoreBetter) | 758,272 B | `d117024782a103331118de0dd4ec5c144c8f9326e162e1554b57122e41650bad` |
| `ReaperVI-Setup.exe` | 56,320 B | `58c640d92b3fae6309984999831ad8148c2ed07d71b9010383c14edba7f7f48a` |

**Backup:** `backup\release-0.9.1-20261224\` (the files before, and `ReaperVI-0.9.0.asi`, the plugin that was installed).

## 2026-12-25 — Feet that crush, a real take-off, and ME3's textures at full size

**Asked for (2026-12-24, before going to bed):** "Next steps should be to work on the feet crushing anything they stand on, then working on the take off animation (also look at Mass Effect 1 in the Legendary Edition for animations as I recall sovereign taking off in that game, it also had some cool effects as well), I'd also like you to compare Sovereign's texture in the remastered Mass Effect to the one from Mass Effect 3 and if it's better quality we could maybe use it instead. Only after those are done should we continue on with developing a way to fight them in the game." The user approved the walking and the big two's sounds in the same message, and testing without them.

**Backup:** `backup\crush-20261224\` (sources, scripts, tools, setup, documents, the installed `ReaperVI.asi` `d117024782a1…` and its ini), with `installed-assets\` in it: the 177 `reaper_sov_*` / `reaper_har_*` `.ztyp` and the four `body_` / `legs_` `.dgtex` that were installed (2,818,560 B for each colour sheet, 700,928 B for each normal map).

### 1. What they step on is crushed (`src/crush.rs`)
- The legs were solid, but the game only pushes things out of the way of a solid that a script moves, so a car under a foot was shoved aside or stood in it, whole.
- Now, while a foot moves faster than 1 m/s, the vehicles and people near it (asked for every 0.12 s) are tested against the real shape of the leg (`Shape::touches` in `shape.rs`). A vehicle blows up (`EXPLODE_VEHICLE`), a person dies. At most two vehicles and six people in one frame; the rest follow in the next ones. A foot at rest crushes nothing.
- `crush` in `ReaperVI.ini` (on), a tick box in the VISE menu and a row on the pause-menu page.
- **In game:** the Destroyer and Sovereign both crushed traffic and people on the street; in the invasion below a Destroyer crushed four vehicles in 45 s. It costs 0.01 ms a frame on average.

### 2. The take-off
- **ME3 has one:** `SOV_TakeOff` in `Sov_anims` of `BioD_ProEar_140Invasion.pcc` (the invasion of Earth). 18 s of it are in the bank: the crouch, the spring off the feet, the legs folding behind, the climb. Until the clip lifts a foot, that foot stays where it stood (IK), so nothing slides. `src/reaper_anims.bin` is 526,280 B (was 394,500 B), SHA-256 `0ddc355b3e7992a517f092c8d07a5881d26fc09d7a181f89d795b9b7b517da17`. An older bank without the clip still works, with the old take-off.
- **ME1's effects** (`src/takeoff.rs`): in Mass Effect 1 LE Sovereign leaves Eden Prime with smoke at its base (0–15 s), lightning on it (0–20 s) and four vents at hip height on its flanks (12–30 s). Here they are GTA VI's own effects from `ent_core_amb`: `ent_amb_fire_landfill_LOD` at every standing foot, `ent_amb_smoke_factory_stack_thick_lrg` at the four flank points, and the storm's lightning strikes on the hull and leg joints every 0.25–0.8 s.
- **ME1's sound:** `AL_PRO_Sovereign_Flyaway`, stream 5 of `ME1\BioGame\Content\Packages\ISACT\snd_PRO_AL.isb`, 65.5 s. Seconds 6–62 of it, in mono, are `big_flyaway.wav` (4,939,244 B, SHA-256 `933389dd5b13d45ea7a9bb202203e325c2604aae4c7b87aadb0d6ac97b4c05f2`). It is optional: without ME1 the setup leaves it out and says so. The push-off itself is `big_leave`, as before.
- **Leaving by hotkey:** pressed again, a Reaper that has landed takes off (it used to vanish). Pressed once more, or while it is still coming down, it goes at once.
- **The game's 10 km limit.** Nothing is drawn further than 10 km from the camera: an object vanishes there piece by piece, whatever `SET_ENTITY_LOD_DIST` (tried 25,000), the archetype's distances (tried 25,000) or the drawable's own last distance (`.zdr` 0x8C, tried 30,000) say. At 10 km a 2 km Reaper is still 10 degrees tall, so it was cut off leg by leg. It now fades out between 5.5 and 8.7 km from the camera, and at the end of its flight (`FADE_M`, `fade_away`, `ReaperRig::fade`, through `SET_ENTITY_ALPHA`). The game misses the order for a few parts now and then, so 12 parts are told again every frame. Harbinger's eye glow fades with it. The three distances are back as they were.
- **In game:** Sovereign, Harbinger and the Destroyer each filmed leaving; the hotkey pressed twice; and a whole invasion with three Destroyers, which came, hunted and left one by one with no warning in the log.

### 3. Textures: ME1's Sovereign against ME3's
- ME1 LE's ship has one 4096×2048 sheet, plainer and darker: about 2.2 texels a metre at our size. ME3's has two 4096×4096 sheets: about 4.0. **ME3's stay.**
- But the builder shrank them to 2048 (colour) and 1024 (normals), so about 2.0 was what the mod showed. They are now 4096×4096 with 11 mips: the stock 2048 BC1 record with its first word changed to `0x83FFCFFF`, which is the first word of the 36 stock 4096 records in `octa_imposters.ttpf`. Harbinger shares them.
- **Do the bigger levels reach the screen?** `vise.log` says "texture-set entry points differ; cannot request added base mips", so a test sheet was made with a different colour in each level. Up close the legs were red (4096), and from 700 m green (2048): yes.
- 11,207,168 B each:

| File | SHA-256 |
|---|---|
| `body_diff.dgtex` | `8078fedc2afe913c639978a9ab970cafc79870831336e00af685dbe5c36e03f6` |
| `body_norm.dgtex` | `36ec0e6add7d6a4ac5272ba7ab222002c5adfa62f2a197fed362abd9a6d9742d` |
| `legs_diff.dgtex` | `61e3c67bd4eb3d0052969efebab944c2a96e1577e4b314b97d1fce05f493934d` |
| `legs_norm.dgtex` | `2995ccdfba1f31d8850dd0265339689bdfabdb6c35a91e30eba1b577da74afe7` |

- Also found: ME3's cutscene mesh `SovereignA_Cine_MDL` (40,376 triangles against 21,483, on the same skeleton) and a landing clip, `SOV_Land`. Both are offers for the user.

**Setup** (`setup_reaper.py`): extracts the take-off clip and, when Mass Effect 1 LE is beside ME3, its sound. `--takeoff-psa` passes the clip to the builder.
**Whole setup checked:** a full run of `setup_reaper.py` from a copy of the repo, into a made-up launcher in the scratch folder, ended with exit code 0. All it built and installed is identical, byte for byte, to what is installed in LarpMoreBetter and to the repo's generated files: 605 asset files, 16 textures, 93 sounds, `ReaperVI.asi`, the audio script, the three part tables, both animation banks and the three shapes. (Its one warning, a missing `vise-luau.asi`, is about the made-up launcher.)
**Build:** `ReaperVI.asi` 787,968 B, SHA-256 `399251cc2bf0164a9de32d2687b7058e77dc349c241693d935450f443ebf7f32`, 0 warnings, 50 tests passed (13 ignored), installed in `G:\Games\Larp More Better\bin\plugins\` with the other new files. Its version still reads 0.9.1.

**Pictures and films:** `captures\takeoff-20261225\`.

### Pending
1. Fighting back, which the user put next: "a way to fight them in the game". ME3's clips for it are in `BioD_Gth002_320ReaperDeath.pcc`: `CB_HitReact` (2.8 s), `CB_HitReact2` (7.3 s), `CB_OrbitalHit` (20.3 s: it staggers, falls, lies still, gets up) and Rannoch's death (`Gth002_QuarBomb_7` and `_8`).
2. The user's verdict: the take-off, its sound (`big_flyaway.wav`), the crushing.
3. Offers: ME3's cutscene model for Sovereign, `SOV_Land` for its landing, a warning in game when the Reapers would be black.
4. A hind leg may brush past a front one when stepping straight off a sheer 33 m wall.

## 2026-12-25 — Fighting back: a Destroyer can be destroyed, the big two driven off

**Asked for (2026-12-24, before going to bed):** "Only after those are done should we continue on with developing a way to fight them in the game." The three steps before it are in the section above. The order was the one offered on 2026-12-24: a weak point, driving one off, killing a Destroyer.

**Backup:** `backup\fights-20261225\` (sources, tools, scripts, setup, documents and the installed `ReaperVI.asi` `399251cc2bf0…`, all from before this).

### How a hit is found (`src/fight.rs`)
- The game tells nobody that a prop was hit, and no native gives an explosion's position. `FIRE::IS_EXPLOSION_IN_AREA` (`0xEC5DA52C7C6E45BC`, `i32 kind, v3 min, v3 max -> b`, kind -1 for any) says whether there is one in a box. Each Reaper asks about the box it stands in every 0.05 s and, if there is one, halves the box until it is 1 m wide.
- Checked in game first, with a probe script: it found a rocket's blast to within 0.3 m in 33 questions, and that blast is there for 0.36 s. Rockets go off on the Reapers' own collision boxes.
- A blast is a hit if it is on or within 5 m of the Reaper's real shape (`shape::touches`), or right at a muzzle. The plugin's own blasts are remembered for 4 s and left out (`fight::ours`, called by `natives::add_explosion`). So are aircraft it crushes. Cars, petrol pumps, fire and gas don't count at all.
- Bullets: `MISC::HAS_BULLET_IMPACTED_IN_AREA` (`0x30BEE7EB3EAC1A43`, `v3, f32 radius, b, b -> b`), asked only about an open weak point. It saw each of three pistol shots once. `WEAPON::GET_PED_LAST_WEAPON_IMPACT_COORD` never answered. **Don't call `MISC::HAS_BULLET_IMPACTED_IN_BOX`:** a guess at its arguments in the probe script wrote to address 1 and closed the game (01:35, the probe's fault and not the plugin's).

### What it does (`src/reaper/hurt.rs`)

| | Destroyer | Sovereign | Harbinger |
|---|---|---|---|
| Health | 900 | 1,800 | 2,400 |
| Weak point: round each muzzle | 9 m | 50 m | 50 m |

- A rocket is 100, a grenade 45, a sticky bomb or mine 90, a tank shell 120, a plane or helicopter 250, a bullet 3. That counts in full in the open weak point (from half a second into the charge until the beam ends), 0.35 on it while shut and 0.2 anywhere else, and half as much again while a Destroyer lies there.
- **The Destroyer** plays ME3's own clips from the end of Rannoch (`BioD_Gth002_320ReaperDeath.pcc`):

| Clip | From | When |
|---|---|---|
| Flinch, 2.8 s | `CB_HitReact` | A hit of 40 or more in the open weak point, at most every 7 s |
| Stagger, 7.3 s | `CB_HitReact2` | At two thirds |
| Down, 20.3 s | `CB_OrbitalHit` | At one third: it staggers, falls at 8.2 s, lies there with its chamber open and glowing until 15 s, and gets up |
| Death, 8.4 s | `Gth002_QuarBomb_7`, then `_8` | At nothing: it rears up and keels over, down at 4.85 s |

- Its feet stay where they stood until the clip picks them up. Killed while it is down, it stays down. Its body crushes what it falls on (`crush.rs`, five points of the hull).
- The wreck: seven blasts along the hull (`exp_air_veh_plane` and `exp_grd_petrol_pump` of `exp_core`, 4.5 times their size) and three fires with black smoke (`ent_amb_fire_refinery_stack` of `ent_core_amb`, seen from 900 m). After 75 s it fades out in 5 s. The hotkey, or a mission starting, makes it fade at once; a black screen removes it. An invasion no longer counts it.
- **Sovereign and Harbinger** have no such clips in ME3. A hit in an open port jolts them and puts that port out for 12 to 16 s, at two thirds and one third all ports go quiet, and at nothing they sound the horn and take off.
- After a hit it hunts the player for 25 s (the game doesn't say who fired). The first hit on the armour shows a tip about the weak point. The banner has a bar once it is hurt.
- **Settings:** `fight` (on) and `reaper_toughness` (1.0), in both menus. The pause page has 19 lines now, 35 instead of 39 high.

### Files
- **The bank** `src/reaper_des_anims.bin` (also in `ReaperVI_assets`): 1,865,452 B, SHA-256 `6ac0a9172ac93afaa1c6ef02b647801990261720c850d877e38b7731c1c42f13`. It is the old one (522,252 B) with a `FGHT` block after it. The lying poses are lifted (up to 7.5 m) so the lowest plate is no more than 7 m in the ground. A plugin from before this refuses the new bank, so the two go together. With an old bank the Destroyer leaves instead of dying.
- **Sounds,** all from ME3:

| File | From | Size | SHA-256 |
|---|---|---|---|
| `des_hit_1.wav` | `Play_env_gth002_reaper_hit_01`, 816195777 | 239,084 B | `9a3938925722…` |
| `des_hit_2.wav` | `…_hit_02`, 470683019 | 515,780 B | `a04ecc3c5c1d…` |
| `des_hit_3.wav` | `…_hit_03`, 553927953 | 354,594 B | `345c04db2215…` |
| `des_hit_4.wav` | `…_hit_04`, 241890910 | 616,580 B | `7649eb3a1990…` |
| `des_boom.wav` | `Play_env_gth002_reaper_nuked`, 899018778 | 746,924 B | `59b97ea33563…` |
| `des_rise.wav` | stream `env_gth002_reaper_gets_up_wav` | 727,396 B | `1198c4776244…` |
| `des_death.wav` | stream `env_end001_final_fight_reaper_destroyed_wav` (`BioP_End001.pcc`) | 2,235,480 B | `8eea9c4abea3…` |

- **Setup** (`setup_reaper.py`): also extracts `BioD_Gth002_320ReaperDeath.pcc`. 99 sounds, 100 with Mass Effect 1's.

### In game (2026-12-25, 01:12–01:52, on LarpMoreBetter; the user asleep)
- Destroyer: flinch, stagger, knock-down, getting up, killed standing, killed lying; the wreck burning out by itself after 80 s, by hotkey, and on a black screen; another one called after it; sent away in the middle of a stagger (it finishes, then leaves).
- Sovereign and Harbinger driven off.
- Two Destroyers in an invasion: one killed, the other fought on.
- Real rockets (`SHOOT_SINGLE_BULLET_BETWEEN_COORDS`) counted on its leg and hull. The rest of the damage came from script-made rocket blasts, because the mouse doesn't turn the first-person view from a script. **Not tested: a person aiming the launcher by hand,** and so how hard the fight is.
- Looking for hits costs 0.01 to 0.05 ms a frame. No warnings in the log.

**Whole setup checked:** a full run of `setup_reaper.py` from a copy of the repo, extracting everything from ME3 again, into a made-up launcher in the scratch folder: exit code 0. All it built and installed is identical, byte for byte, to what is installed in LarpMoreBetter and to the repo's generated files: 605 asset files, 16 textures, 100 sounds, `ReaperVI.asi`, the audio script, the three part tables, both animation banks and the three shapes. The test's links were removed afterwards.

**Build:** `ReaperVI.asi` 825,856 B, SHA-256 `e8533f6dc83505cbd059cc4143222b1775cfdabfa9cf40d91e2a454ba486eb3b`, 0 warnings, 56 tests passed (13 ignored), installed in `G:\Games\Larp More Better\bin\plugins\` with the new bank, sounds and audio script. Its version still reads 0.9.1. The user's `ReaperVI.ini` is as it was.

**Pictures and films:** `captures\fights-20261225\`.

### Pending
1. The user's verdict on the fights: how much they take, the sounds (`des_hit_1` to `4`, `des_boom`, `des_rise`, `des_death`), the wreck's 75 s. And from before: the take-off, `big_flyaway.wav`, the crushing.
2. Next idea offered for the fights: calling in an orbital strike as the finisher, as on Rannoch, and an end of their own for Sovereign and Harbinger.
3. Offers: ME3's cutscene model for Sovereign, `SOV_Land` for its landing, a warning in game when the Reapers would be black.
4. A hind leg may brush past a front one when stepping straight off a sheer 33 m wall.

## 2026-12-25 — They stay to fight, and rockets reach them

**The user after a first fight by hand (08:16–08:34, 0.9.1 `e8533f6d…`):** "They are incredibly difficult to drive away. I lost count of how many rockets I fired, and I think a fair number of them auto detonate before actually reaching the reaper because of how tall it is. They're constantly moving, and because they're so massive they're out of range almost as soon as they're in range". The Destroyer is "great to fight", but "it's always moving". Then: "having H and S at the very least stay within it's area when "engaged" in battle by the player might be a good idea, and if the player leaves the engagement zone they just resume their patrols".

**Backup:** `backup\engage-20261225\` (sources, tools, scripts, documents, and the installed `ReaperVI.asi` and `ReaperVI.ini`).

### What the log of that session says
- Sovereign took 10 rockets and had 88% left. Harbinger took 114 over 7.5 minutes before it left: 105 on the armour (20 each) and 9 on a shut port. **Not one of the 124 hit an open port.** The Destroyer took 20 in 77 s, 4 of them into its open core.
- They were never still. `Phase::Patrol` only stood for a charged shot. With the player nearer than `swing_aside_320` (1,062 m for Sovereign, 500 m for Harbinger) they turned aside and walked on past, so their ports looked away. The hits on Harbinger wander over 5.7 km.

### Causes and changes
- **Rockets that burst on the way.** The first attempt was wrong: it raised the launcher's range (`PED::_SET_PROJECTILE_RANGE_FOR_PED`), which has nothing to do with it. What ends a rocket is a countdown of 5 seconds. See "The user's second fight" below.
- **The zone** (`hurt::Engaged`, `ReaperClass::zone_320`): 1,500 m round where a big one stood when it was first shot at, 400 m for the Destroyer. A hit starts it, and so does a blast in the air within 0.6 of its height from its middle. While it lasts the Reaper stands; once the player is 0.22 rad off where it wants them it turns on its shortest strides until 0.05 rad, and right under it (250 m, 20 m) it stands still. It ends 5 s after the player is 10% outside, or after 120 s without a shot. Its health stays as it is.
- **In a fight** it waits 0.45 of the usual time between shots, and its first answer comes within 2 to 11 s. The big two charge for 5.6 s instead of 2.8, so a rocket has time to get up there, and fire at what is 406 m off or more (Sovereign: 812 before).
- **Fewer rockets for the big two:** Sovereign 500 (was 1,800), Harbinger 700 (was 2,400): 25 and 35 rockets on the armour, 5 and 7 into open ports. The weak point reaches 75 m round a port (was 50). After a hit into one the ports hang open and glow for 5 s, after a heavy blow for 14. The Destroyer's health is unchanged.
- **The log** gives how far from the player each rocket went off, and lists near misses without `perf_log`.

**Build:** `ReaperVI.asi` 834,048 B, SHA-256 `2385915e9bca5dd3bdef9777f42c8de1bcfeb1b4332f19ab65932b4c0557c521`, 0 warnings, 58 tests passed (13 ignored), two of them new. Installed in LarpMoreBetter; the user's `ReaperVI.ini` is unchanged.

### The user's second fight (10:20–10:32, build `2385915e…`)
"S isn't moving so I think it's in engagement mode but no health bar has appeared despite me firing a lot of rockets at it." From the log and the running game (read only, apart from one native call, below):

- **The zone works.** Sovereign stood from the first near miss, turned its ports to the player, went back to its patrol with its damage when they left the zone (10:30:48, 17% left), and stood again when they fired from 1,248 m (10:31:50).
- **Every rocket went off 640 to 656 m from the player**, 85 m short of the nearest port. When the player went closer, five in a row went into the open port and it left, 3.5 s after the first (no-reload was on).
- **The range had no effect.** The launcher's range is 225 m (`+0x1A4` of its data) and its rockets fly 645 m regardless. The native also wants the weapon's type (`0x81F9D8A3`), and the plugin gave it `0x1FEF3CBD`, which `GET_SELECTED_PED_WEAPON` returns. Set by hand with the right one through the DevBridge, the next rockets still went off at 654 to 656 m.
- **The real limit** was found by recording five rockets from the game's list of projectiles (pointer at RVA `0x99AAF70`, 256 items of 784 bytes, in use when the low 17 bits of their word at `+0x28` are all set). In an item: weapon `+0x16C`, place `+0x250`, **time left `+0x2B4`**, age `+0x2B8`, time in flight `+0x2BC`, start `+0x2E0`. Time left and time in flight add up to 5.000 in all readings. The code at `0x3B01976` takes each frame's time off it and blows the rocket up at zero. A rocket does 85 m/s on average over its first 1.3 s and 114 over 3.2 s.
- **The health bar** was only drawn once a Reaper had lost health. The bar seen was the beam's charge.

**Changes:**
- `src/rockets.rs` (new) replaces `fight::Reach`. While a Reaper is out, a rocket of the player's gets 14 s in all, once, 1.2 s after the shot. It must have been fired from a launcher (`WEAPON::_IS_WEAPON_LAUNCHER`), within 100 m of where the player is, and have done 70 m/s on average, which leaves grenades out. Only that rocket's own countdown is written; none of the game's code or data for later ones is. The code at `0x25688A3` (7 bytes) and `0x3B01976` (16 bytes) must be as it was read, and the list's item size 784, or nothing is done and the log says so.
- The health bar shows from the moment a fight starts (`HudSnapshot::in_fight`).

**Build:** `ReaperVI.asi` 833,024 B, SHA-256 `21bab7bdf060eebe93e7b2dcaec8447dba675a7f80e82984c7a4ce1f2337136a`, 0 warnings, 59 tests passed (13 ignored). Installed in LarpMoreBetter once the user had closed the game; the build before it (`2385915e…`) and the unchanged `ReaperVI.ini` are in `backup\rockets-20261225\`.

**Not yet checked in game:** rockets past 656 m, whether they still hit the hull that far out, and the health bar.

### Pending
1. Check the build above in game: `fight:` lines more than 660 m from the player. The user on five rockets into an open port, with no-reload on: "Might be too quick for just a normal rocket launcher but it's fine for now". So the big two's health stays as it is until they say otherwise.
2. News helicopters circling the Reapers (the user's idea; recommended as the next thing). Military helicopters in invasions, drawing fire and doing little damage: the user isn't sure, and neither am I.
3. The orbital strike as a finisher, and the rest of the list in the section above.

## 2026-12-25 — v0.10.0: crushing, ME3's take-off, full-size textures and the fights, as a release

**Asked for:** "Update the GitHub and anything related if you could please", then, offered a release after a test of the two newest fixes: "Full update and release please. I'll test the fixes for myself later on".

- Everything in the four sections above, the three faults below, and the version: 0.10.0 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`. "Unreleased" in `CHANGELOG.md` became v0.10.0.
- **Backup:** `backup\release-0.10.0-20261225\` (the files before, the 0.9.1 app, and the plugin that was installed, `21bab7bd…`).

### Three faults found while filming for the user's post
The user, watching the camera work: "Think there may be something up with the textures there", "There seem to be beam objects spawning above the reapers in the sky", "And their beam just goes through other reapers", "Perhaps the code should check for other reapers in the proposed firing line". The release was held for them.

**1. Black from far off (`src/sheets.rs`, new).**
- **Seen:** on a fresh start Harbinger came down flat black. `vise.log` showed the legs' sheets read 29 s after the call and the hull's after about 48 s. Moving the camera nearer in steps (fov 60): legs at 1,700 m, hull at 1,400 m.
- **Cause:** a texture's record counts its three largest sizes apart (`b & 7` = 3; of the game's 352,461 textures none has more). The game reads a sheet when one of those three would show, and takes the smaller ones as loaded with the model. For added sheets nothing loads them. `vise-textures` means to, but `vise.log` says "texture-set entry points differ; cannot request added base mips": it compares 8 bytes at four functions (RVA `0x4F66960`, `0x2EAEB0`, `0x4E3EE00`, `0x4E3AF50`), and in the running game the first has the launcher's `E8 96 96 08 FB 0F 1F 40 00` where the file has `65 48 8B 04 25 58 00 00 00` (`mov rax, gs:[58h]`). The function does the same. The same line is in VODKA's log.
- v0.10.0's 4096 sheets made it worse: with 2048 sheets the three sizes reach down to 512 instead of 1024, so they were read from twice as far.
- **Fix:** the plugin makes the request itself, as `vise-textures` would: the keys of the installed `.dgtex` files, looked up (`0x4F66960`), asked for as one set (`0x2EAEB0`), and watched until loaded (`0x4E3EE00`). Only if those functions are as expected (either form of the changed instruction) and the game's lists (`0x98CC208`, `0x98CC210`, `0x98D26A0`) have room. About 1 MB.
- **In game:** "sheets: the small sizes of 16 are loaded" at the start of every session. Harbinger textured from its first picture in the sky, 3.5 km off, to the ground; Sovereign and Harbinger textured at 2 to 3 km.
- **Tried and dropped:** keeping the waiting parts near the player (the game reads only for what is in view), and records with 4 or 7 sizes counted apart. Both of those crashed the game (`crashes.log`, processes 125832 and 126608). The sheets are as they were.

**2. Loose pieces of beam in the sky (`src/rig.rs`).**
- Cores and rods not in use were hidden and moved up, rods 1,200 m over the projector, and the game goes on drawing some that were told to hide.
- Sent to 600 m under the ground instead, they lay about Sovereign's hull, 490 to 556 m up. **The game brings back at once what is put 200 m down or more, to 20 m above whatever stands there** (13 depths tried, frame by frame: -180 stays, -200 doesn't). Body parts waiting for the rest had that too (they were sent to 2,200 m down).
- **Fix:** all of them wait at -180 m (`STOWED_Z`). In game with all three out: all 117 cores and rods there.

**3. Beams through other Reapers (`src/shape.rs`, `src/reaper.rs`).**
- The game's ray leaves out every Reaper's parts, so only a Reaper's own legs were tested.
- **Fix:** `shape::first_other` finds where a line first meets the real mesh of any other Reaper, to within a metre. A target behind one isn't taken, a charged shot stands down, and a beam that one walks into ends on its hull (after 1.2 s the burst ends).
- **In game:** "harbinger doesn't fire at what is behind another Reaper". A beam ending on a hull wasn't seen (it is covered by a unit test).

**Backup:** `backup\beams-20261225\` (sources, the plugin before, `a4583481…`, and the 16 installed `.dgtex`).

**Also seen:**
- **Not a crash:** at 12:05:01 the game went away as it was starting, and Windows recorded `vise-textures.asi` `+0x285A9`, `0xC0000409`. It did it again at 13:12:03. The dump of the first (`%LOCALAPPDATA%\CrashDumps\larp.exe.19996.dmp`) shows a thread that began at `kernel32!ExitProcess`: my test script had been started under a time limit (`timeout 110`, `timeout 200`), and when that ran out it ended the script and everything started by it, the game included, both times to the second. `vise-textures.asi` only aborts on the way out, as its own thread is still running. Start the game without such a limit.
- In LarpMoreBetter `F3` also opens and closes the game's achievements window. The README says how to keep them apart.
- With HDR on in the launcher, captures are grey.

**The pictures:** the camera script and helpers are in the scratch folder. For them HDR, the frame counter, the banner, the blip and aiming at the player were off for a while (`lmb.toml`, `ReaperVI.ini`; backup `backup\photos-20261225\`, saves in `backup\saves-20261225-photos\`). Both files are back as they were, byte for byte. The best are in `captures\post-20261225\` (not in git).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 61 passed, 13 ignored.
- **In normal play,** with the user's own settings back: Sovereign called with `F8`, textured, firing from its port, 719 m away.
- The released `ReaperVI.asi` is the file tested in game (849,408 B, `4a03db07…`). A later build, after a comment was reworded, differs from it only in the build time and the debug id.
- **Full setup check** (`python setup_reaper.py` from the release folder, into a made-up launcher holding only `vise_core.dll` and three of VISE's plugins, `st13` in the scratch folder): exit 0 in 7 min 32 s. It built 605 assets, 16 textures and 100 sounds, and every one matches what is installed, as do the generated files in `src`, `reaper_vi_audio.luau` and `ReaperVI.asi`. It made the data link itself. The two test links were removed afterwards without touching what they pointed at.
- **Not checked in game:** whether rockets now get past 656 m and still hit the hull that far out, and the health bar from the start of a fight. The release notes say so. (The log does say "fly for up to 14 s", and rockets set off by a script did last 14 s, but all of them hit a building or stopped within 120 m.)

**Published:** commit `cccede7052620c6750492eadee81761e9b3465fa` on `main`, tag `v0.10.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.10.0>. GitHub's digests match the local files.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.10.0.zip` (also in `G:\Game Modding\`) | 889,242 B | `ebd2558ceab5bdc3bd8f81b0b26ae0e38dbb29e2f3ee4e04d07cbdad8079bfd8` |
| `ReaperVI.asi` (also installed in LarpMoreBetter) | 849,408 B | `4a03db07b8c5d2d1393e6542ee9b866d93f9b19d6e380d4fd95c16ce58b1cb49` |
| `ReaperVI-Setup.exe` | 56,320 B | `b62159ad270a6f13174dcc03d441c995666ad77ae25ad2a669ddf64a71d82f8e` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.10.0-installed.zip`, 780 files, 144,015,533 B, `53ea70c1f00d32fb4977527998126b23e8b3613b27d0d8fd421ebf4f12f04eb1`.

### Pending
1. The user's test of the two fixes. In the log: `fight: rockets from launcher … fly for up to 14 s`, then hits or blasts more than 660 m from the player.
2. News helicopters circling the Reapers (recommended as the next thing). Military helicopters in invasions: undecided.
3. The orbital strike as a finisher, and the rest of the list in "Fighting back" above.
4. `F3` opens LarpMoreBetter's achievements window too: ask whether Harbinger's default key should move.

---

## 2026-12-25 — News helicopters

Asked for by the user ("go ahead with the news helicopters"). Military helicopters stay undecided, so there are none.

**Backup:** `backup\news-20261225\` (all sources and documents as of v0.10.0). Nothing outside the project was changed except the installed `ReaperVI.asi`; the one before is v0.10.0's (`4a03db07…`, in the release zip).

**What was tried in the running game first** (scripts in the scratch folder, `hv*.py`):
- The six civilian helicopters side by side: `maverick` `0x7261F9EAA39B720E` comes in stripes of two or three colours, chosen by the game each time, and looks most like a TV station's. `supervolito` `0x1B71D2901009EB57` is the rival's. None has a searchlight (`_DOES_VEHICLE_HAVE_A_SEARCHLIGHT`), and `GET_VEHICLE_LIVERY_COUNT` isn't known to VISE.
- `VISE::_CREATE_VEHICLE` and `VISE::_CREATE_PED` make them at 900 and 1,500 m from the player too, in 2.5 to 5 s with the model still to load. The pilot is `s_m_x_aa_airplanepilot_00` `0x4C7734F50820B5A9`.
- **The game puts what is far away to sleep:** near the player one with a pilot hovers by itself, at 900 m it ignored `SET_ENTITY_VELOCITY` for good. Held still (`FREEZE_ENTITY_POSITION`) and put somewhere each frame, it goes anywhere, its rotors turn, and a rocket's blast still wrecks it (health 1000 to 0). It is drawn at 1,500 m with `SET_ENTITY_LOD_DIST` 4000.

**How it works:**
- `src/flight.rs` has the sums, with no calls to the game: the spot each one films from (on the player's side of the big two, 700 to 1,050 m from the middle and 250 m up, to and fro over an arc; round and round a Destroyer at 140 m, 125 m up), speeding up, braking and leaning, the way round other Reapers, and the height over what stands ahead (the map's height table, 14 s ahead). `Fall` is one that was shot down.
- `src/news.rs` has the helicopters: the first sets off 30 s after a landing, from 1,100 m off its spot, the second 20 s later. One that is shot down spins to the ground and burns there, and the next comes 90 s later. They leave when no Reaper is left on the ground. A mission, a cutscene or a black screen takes them away at once.
- `news_helicopters` in `ReaperVI.ini` (2, from 0 to 3), the pause menu page and the VISE menu. The page's rows went from 35 to 33 high to make room.

**Taking them away again (`src/clear.rs`).** The first build left an empty helicopter in the sky for good, 1,501 m from the player.
- `DELETE_VEHICLE` (`+0x4AB70F0`) goes on to `+0x1D291E0`, which only deletes what belongs to the script that is running, and clears the handle either way. VISE's vehicles come from the game's own create queue with no script behind them. They have population type 8, which `SET_ENTITY_AS_MISSION_ENTITY` skips (`+0x1852C9A` takes types 0, 2 to 5 and 7), so they can't be claimed.
- Also tried, with no effect: `DELETE_ENTITY`, `_DELETE_ENTITY_DEFERRED`, `SET_ENTITY_AS_NO_LONGER_NEEDED`, `SET_VEHICLE_AS_NO_LONGER_NEEDED`, `CLEAR_AREA` with every flag. An ordinary car made the same way stays too, so this isn't about helicopters. `DELETE_PED` does work on the pilot.
- **Fix:** what `+0x1D291E0` does once it has seen to the owner: `+0xB82DB0(vehicle)`, then `+0x9EA7E0(vehicle, 0)`, which puts it in the game's queue of vehicles to delete, under the lock every native holds (`+0xAAD44E0`). The code at six places is compared first; if any differs, no helicopters come at all.
- Wrecks are the plugin's to clear as well: after 40 s, once the player is 150 m away.

**Two gaps found on reading it through, both closed:**
- One that was given up on while the game was still making it (a mission starts, or the Reaper leaves, within about half a second) turned up afterwards with nobody to take it away. It is now remembered (`Late`), looked for near its starting point for up to 12 s, and taken away.
- A helicopter was found again by its model within 60 m of its starting point. The game flies Super Volitos of its own, so one of those could have been taken for ours and deleted later. Only those of population type 8 count now (`natives::made_to_order`). In the running game: our pilot and helicopter 8, 13 cars in the street 6.

**Build:** `ReaperVI.asi` 878,080 B, SHA-256 `3401ec5e3d62dedf97b32726e9948e0121af2108369b24f138eaa5ce77ec9e82`, 0 warnings. Tests: 68 passed, 0 failed, 13 ignored (new: six on the flying, one on which Reaper each films). Installed in `G:\Games\Larp More Better\bin\plugins`, and replaced by v0.11.0's build the same day (next section).

**Checked in game** (LarpMoreBetter 0.8.1, VISE 0.9.10, three runs between 13:30 and 14:18; the first two with earlier builds of the same day):
- **Sovereign:** the first set off 30 s after the landing from 1,127 m, the second 20 s later from 1,603 m. Both circled at 250 to 300 m up, clear of the legs, noses on it. The frame rate stayed where it was (about 37 to 43 real frames a second).
- **Destroyer:** set off from 1,387 m, was there in 25 s, and circled it from above.
- **Sovereign and a Destroyer at once:** one helicopter each.
- **Shot down** (explosion of kind 38 at it, not a rocket fired by hand): spun down burning for 7 to 8 s, went up on the ground, and the wreck burned in the street with the traffic stopping for it. The next one set off 96 s later.
- **Taken away again:** six that left and two wrecks were all gone from the game's own list of vehicles afterwards, with their pilots.
- **Given up on while being made** (the Destroyer sent away 0.17 and 0.23 s after "sets off"): both turned up and were taken away within 0.3 s. Three Super Volitos of the game's own (type 6) flew about all the while and were left alone.
- **Sound:** the game plays the rotor by itself. With one held 43 m away the sound at the player was 14 dB up on the quiet street in all three bands measured.
- **Pause menu:** all 20 lines fit. News helicopters at "None" was saved on leaving the page, and both left at once. The user's `ReaperVI.ini` was put back afterwards (`backup\news-20261225\ReaperVI.ini.installed`, `6ffce1e8…`).
- No warnings or errors in `ReaperVI.log`, and no "perf hitch" of ours in `vise.log`.

**Not checked:** a real mission or cutscene starting while they are about (the same clear-out code ran, but set off by other things), and shooting one down by hand.

**Known:** a rocket's blast at a helicopter close to a Reaper counts as a near miss on the Reaper, and starts the fight.

Pictures and two clips: `captures\news-20261225\` (not in the repository).

---

## 2026-12-25 — v0.11.0: the news helicopters, as a release

**Asked for:** offered a push to GitHub and a release now, or after a try-out: "Do it now please".

- The section above, and the version: 0.11.0 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`. "Unreleased" in `CHANGELOG.md` became v0.11.0. The setup script, the builders and the assets are as in v0.10.0, so anyone on that version only needs the new `ReaperVI.asi`.
- **Backup:** `backup\release-0.11.0-20261225\` (the files before, the 0.10.0 app, and the plugin that was installed, `3401ec5e…`).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 68 passed, 13 ignored.
- **The released `ReaperVI.asi` in game** (878,080 B, `2c15014d…`, "ReaperVI v0.11.0 loaded"): the Destroyer called with `F1`, two helicopters came and circled it, it was sent away, both left, and the first was out of the game's list 26 s later. No warnings or errors in the log.
- **Full setup check** (`python setup_reaper.py` from the release folder, into a made-up launcher holding only `vise_core.dll` and three of VISE's plugins, `st14` in the scratch folder): exit 0 in 9 min 31 s, with the game running beside it for part of that. It built 605 assets, 16 textures and 100 sounds, and every one matches what is installed, as do the generated files in `src`, `reaper_vi_audio.luau` and `ReaperVI.asi`. It made the data link itself; that test link was removed afterwards without touching what it pointed at.
- **Not checked in game:** see "Not checked" in the section above. The release notes say so.

**Published:** commit `1eb4c6315c45830d3ebf5dfe3a80527e8a51612a` on `main`, tag `v0.11.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.11.0>. GitHub's digests match the local files.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.11.0.zip` (also in `G:\Game Modding\`) | 919,323 B | `e55594b919bbee4dd62ccd5ada60c03e4c7b5ef83b7ad6e9902e30c0433d958f` |
| `ReaperVI.asi` (also installed in LarpMoreBetter) | 878,080 B | `2c15014d5806960807fa10fce3ad99724e25923c14a06af7cc1bbc508989492d` |
| `ReaperVI-Setup.exe` | 56,320 B | `42ddaf055d7c4685cd1096f024cc6ce42a69f589abae507e5769aa73c25ff2fc` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.11.0-installed.zip`, 783 files, 144,060,309 B, `b00534b8bedeb703bdb680065acfac3e835f0d6b8dcc0af0dee35e05c06d6dc5`.

---

## 2026-12-25 — Hotkeys by name in the settings file

**Asked for:** asked whether Harbinger's `F3` should move: "Keep them as defaults. In the settings ini make it so you can rebind them using the name of the key as opposed to a 0x... entry please".

**Backup:** `backup\keynames-20261225\` (sources and documents as of v0.11.0, the installed `ReaperVI.asi` `2c15014d…` and `ReaperVI.ini` `6ffce1e8…`).

- **Settings:** `hotkey_sovereign = F8`, `hotkey_harbinger = F3`, `hotkey_destroyer = F1`. They were `hotkey_vk`, `hotkey_harbinger_vk` and `hotkey_destroyer_vk`, with a virtual-key code. The defaults are the same.
- **`src/keys.rs`** (new): names to codes and back. Which names there are follows from what VISE passes on (`dx12_imgui_overlay.cpp`, `handle_wndproc`: `WM_KEYDOWN` and `WM_SYSKEYDOWN` only, so no mouse buttons) and from `reaper::on_key`, which ignores presses with Shift, Ctrl or Alt. For signs such as `'` Windows is asked (`VkKeyScanW`), because their codes differ between a British and an American keyboard.
- **Older files** are changed over when the plugin starts (`config::with_key_names`): the old lines are renamed where they stand, with their keys and remarks, and any that are missing are added. The user's file only had Sovereign's. A name that isn't known leaves the default and gives a warning in `ReaperVI.log`.
- The two lines in the logs that list the hotkeys say their names too.

**Build:** `ReaperVI.asi` 904,192 B, SHA-256 `b5e5d03d7bb27488bb1ca9e221a3ce04236654b2df2ea1b3480ea6c9c5c8f80f`, 0 warnings. Tests: 71 passed, 0 failed, 13 ignored (new: the names, every name read back, and the changing over of older files). Installed in `G:\Games\Larp More Better\bin\plugins`. Replaced by v0.11.1's build the same day (next section).

**Checked in game** (15:19 to 15:22) with the user's file plus `hotkey_harbinger_vk = '` and `hotkey_destroyer_vk = 0x6D # was F1`:
- The file was changed over at the start to `F8`, `Apostrophe` and `NumMinus # was F1`, and the log listed those.
- `-` on the number pad called the Destroyer, `'` Harbinger and `F8` Sovereign. `F1` did nothing. No warnings or errors.
- Afterwards the user's file was given its own keys back, under the new names (`F8`, `F3`, `F1`). Nothing else in it differs from the backup.

---

## 2026-12-25 — v0.11.1: the hotkeys by name, as a release

**Asked for:** offered a push to GitHub and a release as v0.11.1: "Yes, push to GitHub".

- The section above, and the version: 0.11.1 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`. "Unreleased" in `CHANGELOG.md` became v0.11.1. The setup script, the builders and the assets are as in v0.10.0, so anyone on v0.10.0 or v0.11.0 only needs the new `ReaperVI.asi`.
- The README said that a key whose name isn't known "stays as it was". It is the default key that is used (`config::hotkey`), and the README says so now.
- **Backup:** `backup\release-0.11.1-20261225\` (the files before, the 0.11.0 app, the plugin that was installed, `b5e5d03d…`, and the user's `ReaperVI.ini`, `b59fd267…`).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 71 passed, 13 ignored.
- **The released `ReaperVI.asi` in game** (904,192 B, `6e15916d…`, "ReaperVI v0.11.1 loaded"), with `hotkey_destroyer = banana` put in the user's file for the test: the log warned that no key is called that and that the setting stays `F1`. `F1` called the Destroyer, `F8` Sovereign and `F3` Harbinger. A news helicopter came. The same keys sent all three away, each "despawned cleanly", and the helicopter was gone from the game's list. No other warnings or errors in the log. The user's `ReaperVI.ini` and `lmb.toml` were put back afterwards (checked by hash).
- `vise.log` has one "perf hitch" of ours in that run (26 ms), while all three were out and the setup check below was running beside the game. Not looked into.
- **Full setup check** (`python setup_reaper.py` from the release folder, into a made-up launcher, `st15` in the scratch folder): exit 0 in 9 min 53 s, with the game running beside it for part of that. It built 605 assets, 16 textures and 100 sounds, and every one matches what is installed, as do the generated files in `src`, `reaper_vi_audio.luau` and `ReaperVI.asi`. The test's data link was removed afterwards without touching what it pointed at.
- **Not checked in game:** still what "News helicopters" above lists. The release notes say so.

**Published:** commit `289870dd240dfb5ab9cc893448e0d9fd84d8caf0` on `main`, tag `v0.11.1`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.11.1>. GitHub's digests match the local files.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.11.1.zip` (also in `G:\Game Modding\`) | 936,519 B | `f073f74bf5760d2bd977ac0790cb2226e0d9afdc4afa2d0c191b5019b25f6789` |
| `ReaperVI.asi` (also installed in LarpMoreBetter) | 904,192 B | `6e15916dd109ddb107cfc14a21c02a3325f47682c39f92de1234093d22dd4513` |
| `ReaperVI-Setup.exe` | 56,320 B | `dc1fd2fa8e079861d74eef9dce54594ead785c125e0aa229c0512883863f75b4` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.11.1-installed.zip`, 784 files, 144,089,489 B, `7d669987217db2260e153efdd29a78f305ce0283296e3ba71f3cb9eb9dc8b1bf`.

---

## 2026-12-26 — v0.11.2: the setup on other people's PCs

**Reported** by a player who used the setup: a 404 when it fetched UModel, then `FileNotFoundError: ... 'G:\\Game Modding\\_me3_reaper_extract\\umodel_out\\BioD_Cat002_080Reapers\\Texture2D\\SovereignA_Body_Diff.png'`. **Asked for:** "Really need to make sure there aren't any hardcoded directories in the scripts that could cause issues on other people's systems".

**Backup:** `backup\setup-paths-20261226\` (setup, tools, app source, documents and the 0.11.1 app).

**Causes and fixes:**
- **Fixed paths.** `tools/build_reaper_props.py` had 14 constants on `G:`. `main()` took the arguments over into them only after the branch for `--class destroyer`, which had returned by then, so `build_dgtex_suite` read Sovereign's textures from the constant. So it was in every release since v0.8.0. The arguments are now taken over before that branch, the defaults are `.work` and `.tools` in the setup's own folder, and `--stock-pool` has to be given. `build_destroyer.py` (`DES_ROOT`), `extract_me3_audio.py`, `resolve_me3_audio.py` and `preview_destroyer.py` have no fixed paths left either. The unused half of `extract_me3_audio.py` is gone.
- **Moving targets.** The setup cloned the newest VISE, whose `ttpf.py` already differs from v1.0.1's, and took the newest OpenRAGE. It now downloads VISE's scripts at the commit of v1.0.1 (`7dfdc11b…`, as a zip, so git isn't used any more) and OpenRAGE v0.9.0. vgmstream still comes from its "nightly" release.
- **UE Viewer.** `gildor.org` answers a request for `umodel_win32.zip` with 404 unless it comes from its own page. The author asks people to link to the page and not to the downloads, and `robots.txt` excludes `/down/`, so the setup doesn't pretend to be that page. `ensure_umodel` finds the zip (or the unpacked folder) in the Downloads folder (from the registry, in case it was moved), beside the script or in `.tools\_downloads`. Otherwise it opens the page and waits. With `--non-interactive` it stops with exit code 3, and the setup app shows what to do and opens the page.
- **Folder names in other alphabets.** UE Viewer only opens paths that fit Windows' code page (1252 here). With `Моды` as the output folder it exits with 0 and writes nothing. `plain_path` gives it Windows' short name (`CAA4~1`), or stops with a message on drives without short names, such as `G:` here. vgmstream and OpenRAGE have no such trouble. Text that doesn't fit the console's code page is printed with `?` and no longer stops the script (`PYTHONIOENCODING=:replace`).
- **Windows on another drive.** `find_vcvars64` had `C:\Program Files` in it. It takes `ProgramFiles` and `ProgramFiles(x86)` from the environment.
- **Setup app:** a whole drive as a folder lost its backslash (`D:`).
- **Plugin:** `build_dir_candidates` (`src/maptypes.rs`) cut the assets' path at the length of the working folder's, in bytes. Inside a letter such as `ü` that is a panic, which ends the game. Only when the working folder isn't the launcher's. Now `below()`, with a test.

**Kept out from now on:** the test `the_setup_names_no_folder_of_this_pc` (`src/lib.rs`) reads the setup, the tools, the app and the audio script, and fails on any path with a drive letter except the usage example at the top of the setup. It fails on v0.11.1's `build_reaper_props.py`, as it should.

**Build:** `ReaperVI.asi` 903,680 B, SHA-256 `5a38744c406fe063faa90d6cf7593c3af037ffdc4213285a876c9a4ce8d80515`, 0 warnings. `ReaperVI Setup.exe` 57,344 B, `310fac30796bfe9b0ccf3f97dd5dc07ec3f5d2b344d4deb75d825380cdfc05e1`. Tests: 73 passed, 0 failed, 13 ignored.

**Checks:**
- The earlier full setup checks couldn't show the fault, because those folders exist on this PC. The check now runs with a `sitecustomize.py` that stops Python from opening, listing or starting anything under `G:\Game Modding`. With it, v0.11.1's builder fails on the same file as in the report.
- **Full setup, `G:\Game Modding` blocked** (`st16` in the scratch folder, with its own tools and UE Viewer from the zip): exit 0 in 8 min 3 s. 605 assets, 16 textures and 100 sounds, all identical to the installed ones, as are the generated files in `src` and `reaper_vi_audio.luau`. Only `ReaperVI.asi` differs, being the new one. No path under `G:\Game Modding` in its log. (This run started before the changes for folder names and the program folders.)
- **Full setup from a folder called `Моды для GTA` into a launcher under `Мой лаунчер`** (`st17`, same block): exit 0 in 7 min 38 s, the same result.
- **From scratch, as a new user does it** (the user's idea). `_tools\{VISE,_downloads,donor,openrage,umodel,vgmstream}`, `_me3_reaper_extract` and Python's Pillow 12.1.1 were moved to `_backups\setup-tools-20261226\`, with no git or cargo on the app's PATH. Then `ReaperVI Setup.exe` from the unpacked release zip: it found Mass Effect 3, GTA VI and Vodka Continued by itself. *Uninstall* removed the mod from `G:\Games\Vodka Continued` with nothing left behind. *Install* asked for UE Viewer, and with the zip put in the Downloads folder it downloaded Pillow 13.0.0, VISE's scripts, OpenRAGE and vgmstream and finished in 7 min 21 s: "ReaperVI is installed." Against the backup, 722 files are identical and `ReaperVI.asi` is the new one. None of the 1,222 other files there changed.
- **In game with that install** (Vodka Continued v1.1.2-beta.2, 19:36 to 19:41): "ReaperVI v0.11.2 loaded", `F1` called the Destroyer and `F8` Sovereign, both with their textures and sounds and firing, and the same keys sent them away. No warnings or errors in `ReaperVI.log`. Harbinger wasn't called.
- **UE Viewer:** the zip as downloaded, a second copy (`(1)`), an unpacked folder, a zip that is still downloading, the Linux version and nothing at all each do what they should, and so does waiting for Enter. In the setup app, *Install* without it shows the message.
- **Not checked:** a PC that really is somebody else's (another Windows, another edition of the games). Opening UE Viewer's page from the message was left out (*Cancel* was pressed).

**Left as it was:** the tools and Pillow are back in their places, the user's `ReaperVI.ini` (`b59fd267…`) and save are back, and the link the setup made (`G:\Games\game\data`) is gone, because VISE 1.0.1 finds the game through Vodka's own settings. Vodka Continued now has v0.11.2, LarpMoreBetter still v0.11.1. Backups: `_backups\vodka-continued-reapervi-20261226\` (the mod as it was there) and `_backups\saves-20261226-1937\`.

**Published** ("yes" to pushing and releasing it): commit `e98ec657635c94f1a69cb556a4af54e80334064e` on `main`, tag `v0.11.2`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.11.2>. GitHub's digests match the local files, which are the ones the checks above used (`backup\release-0.11.2-20261226\`).

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.11.2.zip` (also in `G:\Game Modding\`) | 939,344 B | `f04505403fa9f53fe1419879933a1ccb057f1f1f11717fd36acaa31519a28fa2` |
| `ReaperVI.asi` (also installed in Vodka Continued) | 903,680 B | `5a38744c406fe063faa90d6cf7593c3af037ffdc4213285a876c9a4ce8d80515` |
| `ReaperVI-Setup.exe` | 57,344 B | `310fac30796bfe9b0ccf3f97dd5dc07ec3f5d2b344d4deb75d825380cdfc05e1` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.11.2-installed.zip`, 784 files, 144,092,374 B, `04b478adfb7181c3051c1204fb0d9ef9bd62b588742ac1a5134c0888d1a2bd77`.

### Pending
1. The user's own test: the news helicopters (one shot down by hand, and a mission starting while they are about), rockets past 650 m, the health bar from the start of a fight, and beams that end on another Reaper.
2. Military helicopters in invasions: undecided, not to be built unasked.
3. The orbital strike as a finisher, and the rest of the list in "Fighting back" above.

## 2026-12-27 — Beams that can be dodged, and near misses that don't kill

**Reported** by a player on Discord: "Beam appearance needs a bit of work" and "Have been killed instantly by the impact shake when on foot or a bike". **Asked for:** near misses that hurt instead of killing ("Yes"), then "If we can dial our beams in to be the same size, and move at the same speed as mass effect 3 relatively I think it'll help, maybe adding in a degree of inaccuracy in their path to give the player a better chance at avoiding them".

**Backup:** `backup\survive-20261227\` (source, documents, the installed `ReaperVI.asi`, `ReaperVI.ini` and log, and in `assets\` the four old beam props and the old `beam_me3.dgtex`). Saves: `_backups\saves-20261227-1020\`.

**What Mass Effect 3 does**, measured in the race to the Conduit in London: a body 1.6 m across with a hot middle of 1.0 m, a red glow 3 m wide and a faint one of 8 to 12 m, running over the ground at 7.4 to 10.7 m/s. Ours: Sovereign's and Harbinger's body was 8.75 m wide and swept at 57 m/s, the Destroyer's 1.1 m wide.

**Why a miss killed.** All of it was left to the game's own blasts. In game, with Jason's 150 to 200 health:

| Blast (`ADD_EXPLOSION` type, scale) | What it takes |
|---|---|
| A beam's (0, ×2.8), one | 117 at 4 m, 75 at 9 m and 14 m, nothing at 20 m. It throws him over out to 14 m |
| A beam's, 1.2 s of them | 243 at 9 m, 150 at 14 m, 75 at 16 m, nothing at 24 m |
| A leg going into a building (40, ×2.6) | 200 at 8 m, nothing from 14 m |
| The beam's flames (3, ×1.9) | 17 at 5 m |
| All of them, proof against fire and explosions (`SET_ENTITY_PROOFS`, 6) | nothing, and he stays on his feet |

On top of that the sweep was centred on the player in every frame, so it went through them half way along, whatever they did.

**Changes:**
- **`src/sweep.rs` (new), a beam's path.** It comes down 9 to 14 m short of the target, runs away from the Reaper within 0.6 rad of the line of fire at 7.4 to 10.7 m/s, towards where the target was going when it fired, passes up to 5 m to one side of the player (2 m for other targets) and is slow to follow a change of course (2.5 a second). In a simulation of the shots at four distances (test `moving_out_of_the_way_pays`), standing still or running on along its line is hit about 27% of the time, stepping off its line under 1%, running blindly to one side 34 to 41%.
- **`src/harm.rs` (new), what the player suffers.** The plugin's own blasts and the cars it blows up within 60 m make a player in the open proof against fire and explosions until 1.2 s after the last one. What a beam does goes by how near it came: 1.6 m is a hit and kills, up to 7 m costs 50% down to 8% of full health but always leaves 10%, under 4.5 m also knocks them over. Nothing behind a wall. A foot still kills. In a car or an aircraft it is still the game's doing. The log says what the player died of.
- **The beams' look.** Every Reaper's beam has the body of 1.6 m (`BEAM_R_M` in `src/model.rs` and in the builder), the Destroyer's charged shot twice that. Close up the rod looked like a pipe: its rim was dark and it threw a shadow. The rim now keeps the glow's red (`generate_beam_me3_png`), the rods throw no shadow (`SET_ENTITY_FLAG_SUPPRESS_SHADOW`), and the glow round a beam grows with it on screen (`src/ui.rs`).

**Faults found on the way:**
- **The game froze at the first hit** (11:21, its watchdog ended it after 30 s). `harm::beam` held the lock on the player's state while it called `kill_ped`, which came back to `harm::crushed` and the same lock. No native is called under it any more; the test `nothing_in_the_game_is_called_under_the_lock` reads the source for it.
- **Beams meant to pass went through the player.** The path ran across the line of fire, and a slanting beam that lands behind somebody passes through them. Hence the path along it, and a simulation in three dimensions.
- **"With something in between" on an open apron.** The check for cover met Jason himself. `no_wall_between` only asks for the map and objects.
- **Nobody was knocked over.** `_REQUEST_RAGDOLL_FOR_PED` with the kind "script" answers yes and does nothing in any mode (it waits for a mission's script to say what the body should do; its task is made at `0x1446321d0` without a message). With "relax" he is down for 1.0 to 1.4 s, shielded or not.
- **Scooters counted as cars.** `IS_PED_ON_ANY_BIKE` says no to somebody on an electric scooter (vehicle class 8). The vehicle's model is asked instead: a bike, a bicycle or a quad.
- **The log blamed a blast for a fall**, one that couldn't have hurt him. Blasts the player is shielded from aren't named any more.

**Build:** `ReaperVI.asi` 914,432 B, SHA-256 `8bdab2e318d0dd0bcdffca5578e497f3bbc6eb02f161a0e2010645ffe2f9a96c`, 0 warnings. Tests: 83 passed, 0 failed, 13 ignored. The version was still 0.11.2 at this point.

**Assets rebuilt** (all others are v0.11.2's):

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI_assets\reaper_sov_beam.zdr`, `reaper_har_beam.zdr` | 10,528 B | `72a409f2…` |
| `ReaperVI_assets\reaper_des_beam.zdr` | 10,528 B | `3b10c6b4…` |
| `ReaperVI_assets\reaper_des_beam_heavy.zdr` | 10,528 B | `0cbaf5ae…` |
| `mods\textures\reaper_vi\beam_me3.dgtex` | 700,928 B | `36f6603b036b578cc41bfc46a109442e7847e1578a370b0f647e996fc4a700bf` |

They were made with the builder's functions one by one, not by a full run of the setup.

**Checked in game** (Vodka Continued v1.1.2, 11:00 to 12:33, `beam_interval_s = 4.0` for more shots, except in the last session):
- **Destroyer:** near misses of 3.5 to 4.4 m took 57 to 70 of 200 health, 81 for a charged shot at 4.0 m, and he got up again. The last session, with the user's own settings and the final build: 4.2 m, 199 to 140 health, on the ground for 1.0 s, the protection gone 3 s after the last blast.
- **Harbinger:** misses of 3.0 to 4.2 m took 58 to 77, one of 1.6 m took 99 of 139, and two hits were logged (with the player made invincible for the pictures). **Sovereign:** one miss of 3.8 m, 66 of 200.
- **On an electric scooter:** the blasts threw him off, a miss of 3.5 m took 70 of 200. Without the protection the same blasts killed him.
- **A direct hit kills**, and he comes back as usual (Destroyer, after the freeze was fixed).
- **A leg going into a building** 36 m and 37 m from him took nothing. Nearer than that only as single blasts set off by a script.
- **The beams' fire** burns whoever stands in it to death in about 9 s and does nothing to somebody 2 m away. A fall is logged as "not of a Reaper".
- No warnings or errors in the last session's log.

**Not checked:** a motorbike or bicycle (only a scooter could be had), a car crushed right beside the player, a foot coming down on them with this build, cover behind a wall, and how it plays for somebody who really tries to dodge.

**Left as it was:** the user's `ReaperVI.ini` (`b59fd267…`), the save with the achievements and the phone's data, and Vodka Continued's performance display (F9 had switched it on). Vodka Continued now has this build, LarpMoreBetter still v0.11.1.

---

## 2026-12-27 — v0.12.0: beams that can be dodged, as a release

**The user's own test** (Vodka Continued, 19:08 to 19:13, a Destroyer, on foot): "Destroyer beams feel better to avoid", and of the direct hit "Felt fair enough to me". From `ReaperVI.log`: nine shots at the player. Five were broken off by rockets while charging and two within a second of firing (one by a stagger, one by the Destroyer's end). One passed 5.5 m away and took 29 of 139 health. One hit and killed, about 1.1 s after it came down 11 m from the player. No warnings or errors. Sovereign and Harbinger weren't called. So the beams stay as they are.

**Asked for:** offered a push and a release as v0.12.0: "Yes".

- The section above, and the version: 0.12.0 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`. "Unreleased" in `CHANGELOG.md` became v0.12.0. The source is otherwise what the user played.
- **Backup:** `backup\release-0.12.0-20261227\before\` (the files before, the 0.11.2 app, the plugin that was installed, `8bdab2e3…`, the user's `ReaperVI.ini`, `b59fd267…`, and the log of their test).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 83 passed, 0 failed, 13 ignored.
- **Full setup from the release zip** (`st20` in the scratch folder, into a made-up launcher, with Python kept away from `G:\Game Modding` as for v0.11.2, and that check's downloaded tools): exit 0 in 24 min 38 s, at low priority beside the user's running game (7 to 8 minutes otherwise). 605 assets, 16 textures and 100 sounds, all identical to the installed ones, so the four beam props and `beam_me3.dgtex` that were made one by one are what the setup makes. The generated files in `src`, `reaper_vi_audio.luau` and `ReaperVI.asi` match too. The link it made to the game's data was removed.
- The three `reaper_*_meta.json` were out of date in the repository (the old beam widths, and textures at half size from before v0.10.0). They are only a record of a build, which the setup writes again. They are now what it wrote.
- No path or name of this PC in the files or in the two programs (the only matches are examples).
- Unpacking it over an older setup folder is safe: the setup reuses the raw extracts from Mass Effect 3 only and builds every model and texture again. Installing keeps `ReaperVI.ini`, *Uninstall* removes it.
- **The released `ReaperVI.asi` hasn't been started in game.** The user's game was running, so the build they played (`8bdab2e3…`) is still installed. The two differ in the version number only.

**Published:** commit `5fcc88c3e3035bda284d95b10e5a06d1b608eb19` on `main`, tag `v0.12.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.12.0>. GitHub's digests match the local files (`backup\release-0.12.0-20261227\`). The zip is the one the setup check unpacked, but for the three metadata files above.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.12.0.zip` (also in `G:\Game Modding\`) | 956,358 B | `9f52c03c2139b29e48ec9048414f677388d2250fe5cf142c4b8c7c0f33b84777` |
| `ReaperVI.asi` | 914,432 B | `3fe919edfee015691a0d530c37335033736794ea2566beec350ba42d86ec98ca` |
| `ReaperVI-Setup.exe` | 57,344 B | `ac9705f697fb7e9a081fea98e42470c447bb04f7b1ee248fd33e798f72825faf` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.12.0-installed.zip`, 786 files, 144,044,907 B, `bdf3bc832e90f6644c810861f078a33bbc2da43c88e66ed2a8f8f62b0828dbac`. It has the released plugin and the assets as installed in Vodka Continued.

### Pending
1. Install the released build in Vodka Continued once the game is closed, and see it load.
2. The user's own test of Sovereign's and Harbinger's beams, and of a near miss on a motorbike or behind a wall.
3. The user's own test from before: the news helicopters (one shot down by hand, and a mission starting while they are about), rockets past 650 m, the health bar from the start of a fight, and beams that end on another Reaper.
4. Military helicopters in invasions: undecided, not to be built unasked.
5. The orbital strike as a finisher, and the rest of the list in "Fighting back" above.

## 2026-12-28 — The user's Sovereign key is F2 in Vodka Continued
- **Target:** `G:\Games\Vodka Continued\plugins\ReaperVI.ini`, `hotkey_sovereign = F8` to `F2`, on the user's request (first to `F5`, for a few minutes). **Backup:** `backup\ReaperVI-vodka-continued-before-F5-20261228.ini`. Only their settings: the default stays F8.
- **Cause:** in Vodka Continued F8 also switches the driving camera's auto-center (`launcher.log`: `camera auto-center hook installed (F8 cycles auto/off/on) mode="off"`), and remembers it. The user's camera no longer followed the car.
- **Why not F5:** `modmee.ini` has `editor_key=F5`, that mod's character editor. Nothing found that uses F2 (launcher's readme and changelog, the plugins' `.ini` files, the scripts).
- ReaperVI reads its keys at the start only. **Not yet checked in game.**

## 2026-12-29 — Throwaway test for military aircraft (nothing changed in the mod)

**Asked for:** more effective ways to fight the Reapers, and military help. The user agreed to a test with throwaway scripts ("yes, go ahead with the test") in Vodka Continued v1.1.3 before the design is written. No source file was changed and no plugin was built or replaced (`ReaperVI.asi` there is still `8bdab2e318d0dd0b…`).

**Backup:** `G:\Game Modding\_backups\saves-20261229-military-test\` (200 MB): `data\` (all of `G:\Games\Larp More Better\data`), `vodka-plugins\`, `vodka-scripts\`, `vise.ini`, and lists of both folders.

**Changed for the test and put back:** `G:\Games\Vodka Continued\plugins\ReaperVI.ini` (`hotkey_sovereign = F24`, `hotkey_destroyer = F23`, `beam_interval_s = 6.0`, `news_helicopters = 0`), and scripts in `scripts\` (`zz_claude_*.luau`, `reaper_watch_cam.luau`). Afterwards the ini, the list of scripts, the list of plugins and `vise.ini` were the same as the backup, and `diff -rq` of the saves found only two log files different (`achievements.log`, `phonemod.log`). The game had saved over the user's slot (`SARC0015` v2847 to v2867, `Player` v274 to v275); the backup's saves were put back.

**Found:**
- **Aircraft** (model hash: MurmurHash3 x64 128, seed 0, low 64 bits of the lower-case name). There: `lazer` `0x6C0088BE0B1440A1` (the only armed jet; gear up with `VEHICLE::CONTROL_LANDING_GEAR` 3), `valkyrie` `0x8BE72B3190F3264E`, `cargobob` `0x27169B29EB40B641` (both US Air Force grey), `buzzard` `0x964E35F77D2E6F77` (`DOES_VEHICLE_HAVE_WEAPONS` is false), `crake` `0x785D0AEFE4DFABBB` (civilian). Not there: hydra, savage, hunter, akula, annihilator, annihilator2, besra, strikeforce, titan, avenger, volatol, buzzard2.
- **The game's own rockets stop about 125 m from the player.** Made with `SHOOT_SINGLE_BULLET_BETWEEN_COORDS` 60, 80, 100 and 120 m away they flew 94, 94, 75 and 45 m in 1.2 s; from 140 m or more they didn't move, hung there for 5 s and vanished without a blast. The speed argument changes nothing. Not tried: the player as their owner.
- **Missiles moved by the script**, with `ADD_EXPLOSION` kind 38 at the end, count as hits: about 2% of a Destroyer's health on the hull, 9 to 11% for one that flew into the open port. Several runs brought it to 65% (it staggered) and 56%.
- **Sovereign:** both runs missed with every missile that was logged (201 to 484 m from its middle). The script aimed at fixed offsets from its body, not at its shape. A miss by the script starts Sovereign's fight with the player, as any near miss does.
- **Beams and aircraft:** the Destroyer's beam went up from 56 m to 100.5 m and its first shot destroyed a Valkyrie (health 1000 to 0). It was aimed at the player, whom the script held in the air 14 m behind the helicopter. The script held the wreck in the air too. The film of it (`e2.mkv`) starts about 5 s after that shot, so it shows a wreck that is already burning, with the player as a small figure behind it. A beam that misses something in the air ends at its aim point. In a fight the player is always chosen before an aircraft.
- **Smoke:** no `proj_*` effect could be started from `core`. `veh_engine_smoke_plane_jet_fighter` can, but leaves separate puffs, no trail.
- **Cost:** 30 to 34 ticks a second with the jet and missiles, 32 without; longest frame 34 ms.
- **Wanted level:** four stars were seen soon after the beam had destroyed the helicopter near the player. They faded, and `GET_PLAYER_WANTED_LEVEL` said 0 at the end. Most likely the place: the user pointed out that the airfield is a restricted area. Not yet checked anywhere else.

**Not tested:** the low missile run under Sovereign, the orbital strike, aiming a laser, a jet's engine sound.

**Design:** `docs\superpowers\specs\2026-12-29-military-and-strikes-design.md`, approved by the user the same day (next section).

## 2026-12-29 — The military joins in (stage 1 of the design)

**Asked for:** "Yes, go ahead with the military part", after the design in `docs\superpowers\specs\2026-12-29-military-and-strikes-design.md`. The plan with its steps, and what was changed while building it, is `docs\superpowers\plans\2026-12-29-military-support.md`. Nothing is committed or released yet. The version still says v0.12.0.

**Backups:** the sources as they were are in `backup\military-20261229\before\`. The saves, plugins, scripts and `vise.ini` of the game are in `G:\Game Modding\_backups\saves-20261229-military-build\`; the plugin there is `8bdab2e318d0dd0b…`, as released.

**What it does:** 20 s after a fight with a Reaper begins, or in an invasion, up to four military aircraft come by themselves: LAZER jets, and a Valkyrie as the third (as the second against a lone Destroyer, which gets two). They fire missiles at the hull and the legs, never at the ports. Each takes 0.54% of the health of one of the big two and 0.9% of a Destroyer's, about 8% a minute together. They can make a Reaper stagger at two thirds and stop at one third, where the health bar has a small mark. The Reapers shoot back at them with their ordinary beams, one gun at a time, and one shot in two hits. Another aircraft comes a minute after one was lost. The pause menu page has "Military support" (Send away / Bring in) and "Aircraft" (0 to 6); the ini has `military_aircraft = 4`.

**New files:**
- `src/craft.rs`: one aircraft with its pilot that the mod flies, from asking for the model to the wreck. The news helicopters use it too, so `src/news.rs` lost two thirds of its lines.
- `src/jet.rs`: the way a jet flies its runs. `src/missile.rs`: the way a missile flies. `src/trail.rs`: the smoke behind it. `src/military.rs`: who comes when, what they fire at, and the damage.
- `tools/build_military.py`, called by `tools/build_reaper_props.py --class military`: the missile, the smoke and their textures, and two sounds. All of it is made from scratch; nothing comes from either game except the donor's file layout, as with the Reapers.

**Changed:** `src/shape.rs` (`mark`: a spot on the armour that a missile can reach), `src/fight.rs` (`take_help`), `src/reaper.rs` and `src/sweep.rs` (beams at aircraft; `beam_end` and `ends_at` say where a beam ends, so one that misses in the air goes on into the sky without a blast), `src/flight.rs`, `src/pause_page.rs`, `src/config.rs`, `src/ui.rs`, `scripts/reaper_vi_audio.luau`, `setup_reaper.py`.

**Why the mod flies its own missiles:** the game's own stop about 125 m from the player (see the test above). Each one ends in the game's explosion 38, which hurts what is near it, and is marked as the mod's own so that it doesn't count as the player's shot.

**Found in game and changed** (Vodka Continued v1.1.3, VISE 1.2.0; first run with build `372ccf06dc80e529…`, 983,040 B):
- **A missile went off 33 m from the player.** The spot it was aimed at was far enough away, but it met a leg on its way there. `shape::mark` now keeps its whole way clear of the player and of the ports (test `the_way_to_a_mark_keeps_clear`, seen failing first).
- **The missiles' blasts couldn't be seen,** neither on a Destroyer from 230 m nor on Sovereign from a kilometre. Explosion 38 at its normal size shows as a spark there; of kinds 0, 2, 3, 6 and 38, at one and three times the size, only some showed at 220 m at all. The mod now adds the sight of an aircraft blowing up (`takeoff::fireball`, the effect `exp_air_veh_plane` from `exp_core` that the Destroyer's end already uses): twice its size on a Destroyer, six times on the big two, three times for an aircraft that is shot down or hits the ground. It does no damage of its own.
- **The smoke looked like a rope from close by,** and after a first change like a string of pebbles. The game has no see-through material among the donors, and it draws a fading object as a pattern of dots, so soft edges have to be modelled: each 90 m piece is now 45 clouds of flakes round a lump each (60,390 corners, 42,600 faces; `smoke_mesh` in `tools/build_military.py`). It also starts thinner (`THICK` 235 to 210) and loses more than half of that in the first second (test `it_soon_gets_thin`).

**Not the mod:**
- Films of daylight came out white. The game runs in HDR (`hdr = on` in its `settings.ini`), and the window capture clips that. The DevBridge's screenshot of the same moment is exposed properly.
- Dark blue streaks on the ground under Sovereign, in two frames out of 585 of one film. They weren't in seven other films. Not explained.

**The stop at a third, in game:** Harbinger was shot down to 37.3% with test blasts (counted as the player's), then left to the military for 90 s. Their hits took it to 33.4% in 21 s. Ten more hits after that took nothing. The same test on a Destroyer ended at 35.3% when its time was up, so it didn't reach the stop there. Helicopter 3 and jet 4 were shot down in that time and hit the ground 694 m and 1,100 m from the player.

**An invasion, in game:** started from the pause menu ("Invasion: Start"). Sovereign and two Destroyers came down, and the military followed by itself 10 s after the last landing: jet 2 for Sovereign, helicopter 3 for Destroyer #4, jets 1 and 4 for Destroyer #5. All of the Reapers were hit. Jet 1 was shot down and another came 67 s later. When the invasion ended after its six minutes, all of them left with the Reapers. 28.4 frames a second with three Reapers, four military aircraft and two news helicopters. No hit of the military was logged as one on a port (none of the 110 before the invasion, and none of those listed from it), and there were 0 wanted stars.

**A jet that was shot down fell without fire or smoke** (film of jet 1 in the invasion), although the design says it burns. None of the game's own fire was to be seen on it. Now the fire of the Destroyer's wreck (`ent_amb_fire_refinery_stack`, 1.2 times its size) goes down with it and burns for another 25 s on the ground (`craft.rs`: `FIRE`, `BURNS_S`), for the news helicopters too, and a military aircraft leaves the missiles' smoke behind it (`Trails::burns`, test `what_falls_smokes_and_shows_no_missile`, seen failing first).

With the fire (build `d924a9d7f5b49702…`, 986,112 B): a jet fell burning from 288 m up for 7 s, blew up on a roof and burned on there. A helicopter spun down from 241 m, crashed on a motorway 345 m from the player and burned there under black smoke. Both were shot down by the test with an explosion at their place. The smoke hid the jet's tail, so it now begins 9 m behind the middle (`TAIL_M`, same test). From close by (the camera was 55 m away) that smoke still looks grainy, with lumps in it.

The player died once in this test, 2.0 s after the Destroyer had fired its charged shot at them; no missile was near. `SET_PLAYER_INVINCIBLE` doesn't help in a car that blows up.

**Other checks in game:**
- **Pause menu:** "Bring in" against a Reaper nobody fights brought four aircraft; "Send away" sent all four off. The page fits on the screen.
- **Black screen** (the player's death): the aircraft were gone at once and came back 40 s later.
- **Stagger:** a hit of the military's at two thirds made the Destroyer stagger, as the design has it.
- **Frame rate** with Sovereign: 31.7 a second with four aircraft (slowest hundredth 36.8 ms, longest 40 ms), 31.2 without them (36.3 ms, 40 ms).
- **The player's safety:** no missile went off nearer than 95 m to them after the change above. 0 wanted stars at every check.
- **Sounds:** both play (the jet from up to 2,398 m away, the launch from up to 925 m).

**Not tested:** a mission starting while the military is about, LarpMoreBetter, an aircraft hitting a Reaper as it falls, and the setup from scratch with the new parts.

**With the user's own settings** (build `a0473855cf9a17e9…`, their `ReaperVI.ini` back in place, the Destroyer called from the pause menu): the first shot after its landing killed the player, who stood still in a parked car 150 m away, so there was no fight and no military, as it should be. "Bring in" then brought a jet and a helicopter within 6 s against a Reaper nobody fought. The smoke now leaves the jet's tail free. The jet crashed on a wooded hill and slid down to the road, but the mod's fire stayed where it had first hit. It now goes along with the wreck (`craft::tidy`).

**Smoke from the inside:** a camera 20 m from a falling jet's trail saw its flakes as shreds of paper. A piece now fades out between 140 m and 50 m from the camera (`NEAR_M`, `Piece::alpha_from`, test `it_is_not_seen_from_inside`, seen failing first), and one that has faded to nothing is hidden instead of drawn with an opacity of 0. The three files from before this are in `backup\military-20261229\before-near-fade\`.

**Last run** (final build): a jet fell burning 266 m from the player, blew up in a field and burned on there, with the fire on the wreck. From 85 m away its smoke was faint and no longer looked like shreds, and a missile attack on the Destroyer still showed its smoke from 170 m. No warnings in the log.

**Tests and build:** 118 passed, 0 failed, 13 ignored (those that only print). 0 warnings. `ReaperVI.asi` 987,136 B, SHA-256 `4fd3e3c29a6d9810dc46577f0c26ff5c5fc4a7162d99cac20659df049493b6b4`. It still says v0.12.0.

**Installed in `G:\Games\Vodka Continued\`** (LarpMoreBetter keeps v0.11.1):

| File | Size | SHA-256 |
|---|---|---|
| `plugins\ReaperVI.asi` | 987,136 | `4fd3e3c29a6d9810…` |
| `plugins\ReaperVI_assets\reaper_mil_missile.zdr` | 16,160 | `8f0434ff088969df…` |
| `plugins\ReaperVI_assets\reaper_mil_missile.ztyp` | 720,912 | `ff0b186f789bd869…` |
| `plugins\ReaperVI_assets\reaper_mil_smoke.zdr` | 6,581,280 | `57baee4e70a36bbf…` |
| `plugins\ReaperVI_assets\reaper_mil_smoke.ztyp` | 720,912 | `e6618b3d756ba2b6…` |
| `mods\textures\reaper_vi\mil_missile.dgtex` | 700,928 | `ca44bd804c45f32d…` |
| `mods\textures\reaper_vi\mil_smoke_diff.dgtex` | 700,928 | `ae4ea504edcd1701…` |
| `mods\textures\reaper_vi\mil_smoke_norm.dgtex` | 700,928 | `0a650260483d3bd6…` |
| `scripts\reaper_vi_audio.luau` | 16,566 | `720231bd1ddca610…` |
| `scripts\reaper_vi_audio\mil_jet.wav` | 970,244 | `89dced97bffbca82…` |
| `scripts\reaper_vi_audio\mil_launch.wav` | 282,284 | `68c322ba26c06cba…` |

To go back to v0.12.0 as released: delete the nine files with `mil_` in their names and copy `ReaperVI.asi` and `reaper_vi_audio.luau` from the backup above.

**Put back afterwards:** the saves (identical to the backup), the user's `ReaperVI.ini` (it had test hotkeys, `target_player = false` and for a time `beam_interval_s = 8.0`), and Kerosene's `restore_point.ini`. The test camera and the frame counter are gone from `scripts\`.

**A death in the run before the last** (13:23:53, `harm: the player died 0.0 s after a blast went off 3 m from them, in a vehicle`, with `target_player = false`): that run's log was overwritten, so this is worked out from the code. A military missile sets off no blast within 45 m of the player (`SPARE_M`, `Force::fly_missiles`), and no aircraft crashed at that time. What is left is the Destroyer itself, whose beam still goes for cars and people around the player with that setting (`scan_candidates`). Today's work didn't change that choice.

**Not tested:** a mission starting while the military is about; LarpMoreBetter; an aircraft that hits a Reaper on its way down; the setup from scratch with the new parts; aircraft against Harbinger on film; the fire following a wreck down a slope (seen only on flat ground since the fix).

**Next:** the user plays it. Stage 2, the laser strikes, starts only after that. Open: their verdict on the two sounds.

## 2026-12-29 — A video of the military, and torn shapes seen from far away

- **User:** "Can you record a video to show it off so I can see while I'm at work, is that framerate the real framerate or frame gen?"
- **No code was changed.** The installed `ReaperVI.asi` is still `4fd3e3c29a6d9810…` (987,136 B).
- **Frame rate:** the figures in this log are the real ones, counted from the game's own ticks (`vise.on_tick`). Measured during a fight: 33.0 a second real, while the DevBridge's `status` said 98.83. That is three times as many, as `settings.ini` has `frame_generation = 3x` (DLSS).
- **Video:** `captures\ReaperVI-military-2026-12-29.mp4` (43.7 s, 1920x1080 at 30 a second, H.264, 28,808,389 B, SHA-256 `f25ba3bc7509dfdc…`; `captures\` is ignored by git). It shows the helicopter and a jet against the Destroyer, Sovereign with a jet, the Destroyer's charged beam, two aircraft going down and the health bar with its mark. The two aircraft were blown up by the filming script, because none was shot down in 100 s of waiting; the fall, the fire and the crash are the mod's.
- **How it was filmed:** `hdr = off` in the game's `settings.ini` for the session, so daylight has its right colours. The window was captured on the graphics card at 2560x1440 (`gfxcapture` straight into `h264_nvenc`), which gives about 50 pictures a second; `um win record` managed about 20 at 4K. The clock has to be set again after the player dies, as the game moves it on by hours.
- **The player died more than once** while filming, with `target_player = false`. The log names the cause for one death: `the player died 0.1 s after a blast went off 15 m from them, in a vehicle`. After a death the player sits in a car, and that setting only spares the player on foot: the Destroyer still goes for vehicles.

**Open fault: torn shapes in the sky, seen from far away.** Tall thin streaks and torn sheets (blue, purple, grey, white) flicker up from the ground, each for a single picture or so.
- **When:** only with the camera more than about 1 km from the spot they rise from. Not from 70, 300-900 m.
- **Not there** in a freshly started game before any Reaper was called, seen from 2 km. **There** from the same camera about three minutes later, with the Destroyer in a fight and two aircraft lost. Many more with Sovereign about, rising from the stretch of road it had walked over.
- **Still there** with each of these hidden in turn: both news helicopters, a helicopter wreck, the player, and the only destroyed car found within 400 m (twice). Still there with the Destroyer and all aircraft gone.
- **Moving vehicles away proved nothing:** `s12.py` moved the vehicles on the ground 9 km off while filming and streaks went on, but Sovereign had turned, so the picture before and after can't be compared well. Of 105 vehicles in the game's list none counted as destroyed (`IS_ENTITY_DEAD`).
- **Cause not known.** They look like the blue shreds seen during take-offs before (see "Leaving Reapers aren't solid"), which were put down to flung cars and people without those being seen. Pieces that come off blown-up vehicles have not been tested.
- **In normal play** they could show when Sovereign or Harbinger is more than about 1 km from the player. That has not been checked from the player's own view.

**Put back afterwards:** the saves and `settings.ini` (identical to the backup `_backups\saves-20261229-military-build\`, `hdr = on`), the user's `ReaperVI.ini` (`16088bd92ccbbe41…`) and Kerosene's `restore_point.ini` (identical). No test scripts are left in `scripts\`. The game is closed; the user's launcher was left running.

**Next:** the user plays stage 1. The torn shapes need their cause found.

## 2026-12-29 — Missiles come from the wings and from rocket pods, the jet flies like a jet, and its wheels go up

- **User**, after the video: "Ok, so first of all, where are the missiles firing from on the heli and jet? Secondly, the jet flying doesn't really seem real, and it has its landing gear out the whole time." And: "Obviously from the jets you'd expect them to fire missiles from the hard points on the wings but for the helicopter, if it's an unarmed heli you can't just have missiles appear out of nowhere".
- **Backup** of the code, `tools/build_military.py` and the installed files before this: `backup\military-20261229\before-flight\` (`installed\ReaperVI.asi` 987,136 B, `4fd3e3c29a6d9810…`).

**Landing gear.** The mod gave `VEHICLE::CONTROL_LANDING_GEAR` (`0xEA900015AEBAFFA7`, `h,i32->`, 3 = up at once) once, in the tick that seats the pilot. The game drops it: `GET_LANDING_GEAR_STATE` (`0xE0A329F24C24000F`, `h->i32`, 0 = down, 3 = up) said 0 right afterwards and still 0 at 5.7 s. The same order given later, from 1,464 m away, worked at once and held. `craft.rs` now repeats it every 0.25 s until the state says 3, and then checks every 2 s. In the game: `jet 1: wheels in, told 17 times`, 23 times for the next one, about 5 s after each was made some 2.8 km away.

**Where missiles leave from.** They started from one fixed spot, the same for both aircraft, which was neither under the jet's wing nor at anything on the helicopter, and it didn't turn with the aircraft.
- `Lies::axes` and `Lies::spot` (`flight.rs`) work out the aircraft's own right, nose and top from its yaw, pitch and roll. Compared with `GET_ENTITY_FORWARD_VECTOR` and `_GET_ENTITY_RIGHT_VECTOR` at twelve attitudes from upright to on its back: no difference to four decimals.
- **Jet:** `UNDER_WING = [3.05, -0.1, -0.43]` (m to the right, ahead, up), the Maverick-type missile on its model, measured in photographs. One leaves the left wing, one the right. The missiles on the wing are part of the game's model, can't be hidden and stay there after a launch. The mod's own missile shrank from 5 m to their 3.3 m.
- **Helicopter:** the Valkyrie has no weapon and nothing to hang one on, so the mod hangs two 19-tube rocket pods on arms at the cabin's sides: a new prop, `reaper_mil_pods` (`mm3_64` `0xFF0C4DCC3F461BE6`), attached at the aircraft's middle. It doesn't fire until they are on it. They go when it is shot down or leaves. `IN_POD = [1.8, 1.6, -0.55]` is the mouth of the pod.
- **Rockets:** in the first film the missile was nearly as thick as the whole pod. The helicopter now fires `reaper_mil_rocket` (`0xF64A8D32907AEC4F`), 1.5 m long and 68 mm thick like the tubes, with 4 m of flame. The pool in `trail.rs` has 4 of them beside the 10 missiles.

**How the jet flies.** The old model moved a point along a nearly level path at a steady speed and tilted the aircraft to suit. The new one (`jet.rs`) has only the wings and the weight to bend its way: it rolls to point its top to where it wants to go, then pulls, up to 6 g, no faster than a stick and an airframe allow. It comes in at 650 m, rolls onto its back, pulls its nose down, dives at the Reaper, fires two missiles (from 1,500 m at the big two, from 700 m at a Destroyer: `FIRE_M`), pulls up beside it and climbs away. It gains speed going down and loses it going up (157 to 182 m/s in the trace of a run at Sovereign).
- Tests: `it_flies_like_a_jet` (nothing snaps; only the wings and the weight bend its way; it does roll over; its speed changes), `it_dives_at_it_and_pulls_up`, and the older ones for keeping clear and coming back. The first of them caught a jerk in the pull-up after the last tuning (`LIFT_MORE` 7 to 6).
- In the game: a run every 36.3 s, eight in a row, both missiles on target each time. It used to be 40 to 44 s.

**Built and installed** (Vodka Continued, game closed): `ReaperVI.asi` 993,280 B, SHA-256 `e6be1e378ad74bcfbf76103b5ec5262ce67d8210bee2624550ae69b85d76a126`, 0 warnings, 122 tests passed, 14 ignored (they print or time things; the flight trace among them was run by itself).
- New in `plugins\ReaperVI_assets\`: `reaper_mil_pods.zdr` (158,752 B, `ca1190f6f537d7dc…`) and `.ztyp`, `reaper_mil_rocket.zdr` (12,528 B, `02f3c1137c7a2243…`) and `.ztyp`. Changed: `reaper_mil_missile.zdr` (16,160 B, `d9c058cf5f509c72…`). The smoke came out identical, byte for byte.
- New in `mods\textures\reaper_vi\`: `mil_pods_diff.dgtex` (`5b188e20e1ed0025…`) and `mil_pods_norm.dgtex` (`66aa7eddb14598fd…`), 700,928 B each.
- The setup now expects 21 textures and 304 props. To uninstall, the list of files with `mil_` in their names has grown from nine to fifteen.

**Checked in the game** with the Destroyer, on film:
- Wheels up on every picture of the jet, from the side, from below and on its back.
- One missile from under each wing, 0.35 s apart, and one rocket from the mouth of each pod.
- The pods sit against the cabin from the front, the side, below and behind. When the helicopter was blown up they went with the explosion; nothing was left hanging in the air.
- Hits by the military still stop at a third of the Destroyer's health (31.2%, hit after hit).
- No warning and no error in the log over 11 minutes.
- **Clip:** `captures\ReaperVI-military-flight-2026-12-29.mp4` (22.2 s, 1920x1080, 24,780,521 B, `ca13ca6675a8fed4…`; ignored by git). The first two scenes were filmed with the build before the rockets; the jet is the same in both.

**Not tested:** the new flight against Sovereign and Harbinger in the game (only in the tests), several jets at once, the pods going when a helicopter leaves in peace (the same code takes them away as when it is shot down), LarpMoreBetter, the setup from scratch with the new parts.

**For testing:** the launcher's Play button ignores a click unless the pointer is moved onto it first (`move`, then `click`). A film that takes the name of one deleted just before inherits its creation time in Windows, so times worked out from that are wrong: use a new name for each take.

**Put back afterwards:** saves (identical to `_backups\saves-20261229-military-build\`), `hdr = on`, the user's `ReaperVI.ini` (`16088bd92ccbbe41…`), Kerosene's `restore_point.ini` (identical). The game is closed; the user's launcher was left running. Nothing was committed or pushed.

**Next:** the user plays stage 1. The torn shapes seen from far away still need their cause found.

## 2026-12-29 — The game's own smoke, flame and sounds for the military, and what its own pilots can do

- **User:** "The missile fired from the jet looks distinctly fake, are the standard models and effects unusable?", "In future please don't guess things. Take the time to research if needed", "The jet is also missing sound effects so I'm assuming the helicopter will be too", "Is there no way to force NPC's to target and attack a specific area? Just wondering if that may work better to provide targets for them to attack rather than manually scripting their response", and about the flight built so far: "don't discard the scripting progress you've made so far".
- **Backups** in `backup\military-20261229\`: `before-game-effects\` (before the new missiles, with the installed files), `before-sound\` and `before-game-sounds\` (`military.rs`, the sound script, `setup_reaper.py`, `build_military.py`, and in `installed\` the four files replaced), and `scripted-flight-working\` (everything as it was before the test with the game's pilots: sources, tools, docs and 14 installed files).

**Missiles.** The answer to the first question is that they can be used, and that the design notes were wrong to say they couldn't. The effect names tried at first don't exist, and the number taken for the missile's model was its weapon's.
- **Flame and smoke** (`trail.rs`) are the game's. The first version used `proj_trail_missile` from `weap_core`, started in three places at once so that it kept up with the missile. The mod's own smoke prop is gone.
- **Two faults in that version,** found on film from the ground (`v1ground`). Two more flames flew behind each missile: the effect holds two flame emitters (`proj_trail_rpg_afterburner_side` and `_top`) next to its smoke, so three of it made three flames. And the smoke stopped after a short stub when the Destroyer's charged shot had thrown up dirt near the camera. Repeated with a script: under the blasts of a charged shot (one of type 0, a ring of six of type 2, then one every 0.11 s) the smoke broke up into puffs and stopped; three small blasts did nothing. What limits it wasn't found; `ptfxqualitysettings.#mt` holds no number for it.
- **Other effects tried,** one emitter each at 180 to 340 m/s: `proj_trail_rpg` winds about, `proj_trail_rocket` and `proj_trail_generic` are hardly to be seen, `proj_trail_flare` is a bright red light, `proj_trail_mgl` leaves gaps, `veh_plane_wingtip` shows nothing. `proj_trail_missile` attached to the prop (`0x5841BD5608DDAE5F`, `u32,h,v3,v3,f32,b,b,b,b,i32->i32`, read from its code) leaves no smoke. `ped_parachute_smoke_trail` from `core`, the skydivers' smoke, stays whole, has no flame, lasts some seconds and held under the same blasts.
- **Now:** one flame at the tail of a missile or rocket, and the skydivers' smoke in three places along the way flown in a frame, at 0.28 times the flame's size (some 5 m wide). A falling aircraft keeps its three flames. Test: `a_missile_has_one_flame`. Backup: `before-one-flame\` (`trail.rs`, and the installed `ReaperVI.asi` `9d2d956e0e755cf8…`).
- One of these test scripts crashed the test game at 18:22:32: it gave `OBJECT::DELETE_OBJECT` the handle, and the native wants the handle's address. The mod does that right.
- **Shape:** the game's `w_ammo_jet_rocket_01` can be made as an object but stays black, as it has no colour picture of its own. So `build_military.py` builds a missile and a rocket to lengths and radii measured on the game's models: 2.525 m and 1.239 m, within some 4 mm.
- Installed: `reaper_mil_missile.zdr` `544e9a996fb29860…`, `reaper_mil_pods.zdr` `ca1190f6f537d7dc…`, `reaper_mil_rocket.zdr` `775ebd3f633449d7…` with their `.ztyp`; `mil_missile_diff` `60441df452219103…`, `mil_missile_norm` `ebc2f930650d795b…`, `mil_pods_diff` `5b188e20e1ed0025…`, `mil_pods_norm` `66aa7eddb14598fd…`. Removed after backing up: `reaper_mil_smoke.zdr` and `.ztyp`, `mil_missile.dgtex`, `mil_smoke_diff.dgtex`, `mil_smoke_norm.dgtex`. The setup now makes 303 props and 20 textures.
- Seen on film: one missile from under each wing of the jet; the helicopter's rockets leave the pod along its axis with a white flame and smoke behind them.

**Sound.** The jet's sound was there but too quiet. In recordings of a fight it was at -35 to -47 dB (below 1 kHz) with everything else at -12 to -30 dB, because it was at full volume only within 130 m and the jet is mostly 1 to 2 km away. It was also mixed for the player's camera, not for the one that is on screen.
- `reaper_vi_audio.luau` now listens from `CAMERA::GET_FINAL_RENDERED_CAM_COORD` and `GET_FINAL_RENDERED_CAM_ROT` (radians).
- **The helicopter had none.** The game's own rotor on a Valkyrie flown by the mod measured 3 to 8 dB above a quiet street at 58 m, 2 to 5 dB at 134 m, and nothing reliable from 269 m on.
- **The recordings are now the game's own.** Names were found by hashing (`mm3_64` of `<name>.awc`) against the 7,162 sound files in `audio.rpf`. Both are in `audio.rpf/entries/000072_b01aeadaaeded0b0.rpf/entries/`: `jet_lazer.awc` = `000016_41f7a99979b065f9.awc` (15 recordings) and `valkyrie.awc` = `000049_00db8a34aea972f8.awc` (82). A recording's number is the lowest 29 bits of `joaat` of its name. Used: `jet_lazer_distant_loop_01` (`02ef037e`), `jet_lazer_afterburner_loop_01` (`0845bfa3`), `valkyrie_distant_loop_01` (`0a06e378`) and `valkyrie_rear_rotor_loop_01` (`178fc2fd`).
- **Setup:** `extract_gta6_sounds` takes them out of the user's own game with OpenRAGE (15 s, once) and `build_military.py --game-sounds` lays the short loops end to end into `mil_jet.wav` and `mil_heli.wav`, 11 s each. If they can't be read it warns and makes up sounds instead. Tried on their own: taken, already there, and not to be had. Nothing of Rockstar's is in the repository. The sound of a launch (`mil_launch.wav`) is still made up; the game's name for it wasn't found.
- **How far they carry** (`LOUD_M`, `HEARD_M`, `LAUNCH_M` in `military.rs`): jet full volume to 800 m, heard to 4,000 m; helicopter 160 and 2,500 m; launch 300 and 3,000 m. An aircraft that flies off is no longer cut off: what is left of its sound dies away where it went.
- **Measured in a real fight** (`v1fight`, player's own camera, below 1 kHz): the jet is at -22 to -26 dB when it passes at 460 to 1,070 m, and at -28 to -36 dB from 1.5 to 2.3 km; before the change it was at -35 to -47 dB. The helicopter is at -24 to -32 dB, mostly -25 to -29, at 257 to 300 m. Everything together is at -11 to -26 dB.

**The game's own pilots** (tried with throwaway scripts; what came of it is in the mod, see the end).
- **A crash of the user's game at 17:25:23 was caused by this test, while they were playing.** `crashes.log`: 0xC0000005 at `+0x254a024`, reading `0x17a0`. The code there picks a pilot's weapon and looks up their firing pattern, which a pilot made by a script doesn't have. `PED::SET_PED_FIRING_PATTERN(pilot, 0)` makes one; called before the order, there was no crash in any of the ten or so later runs.
- `TASK_PLANE_MISSION` (6, attack) with only a place to attack: the jet crept about and flew off. With a vehicle held inside the Destroyer as its target it flew attack runs by itself: nose within 3 to 19 degrees, breaking off at 350 to 570 m, coming back from up to 1.5 km. In about three minutes two missiles were seen, neither of which could be tied to the jet, and nothing hit.
- `TASK_VEHICLE_SHOOT_AT_COORD` works: with the jet moved by a script, as the mod does it, its pilot fires the jet's own missile (`0x750a50d2`) at the point. Four of four hit from some 450 m; one of fifteen from farther off. The missile leaves at 55 to 75 m/s whatever the jet's own speed (tried held still, held with a speed given, and let go), so a jet at 150 m/s overtakes it, and it lasts 5 s or some 640 m. After some 16 missiles the first jet fired no more; endless ammunition for the pilot changed nothing, and an unused jet fired at once.
- **Left to themselves they are no use:** ordered to attack (`p11`, `p12`, `p13`), one jet fired 1 missile in 80 s, another 3 (3 hits), and four together 1 in 60 s (no hit). Let go already lined up with a vehicle hidden in the Reaper (`p14`), 12 missiles gave 10 hits. (On the film sent to the user the flight path jumped about 4 s in. That was the test script taking the jet back from the game's pilot. In the mod the jets are never handed over.)
- **What works is one order at the right moment while the mod flies the jet:** `VEHICLE::SET_VEHICLE_SHOOT_AT_TARGET` (`0x99A4C19248641873`, `h,h,v3,b,b->`: pilot, target, place, false, false). One call lets one missile go; its code is a single virtual call and keeps no state. **The target can be the Reaper's own body prop,** so no hidden vehicle is needed: 8 of 8 missiles ended on the hull (`p18`). Without a target, with only a place, 6 of 8 did.
- `WEAPON::_GET_PROJECTILE_LAUNCHED_BY_PED` (`0x45C31B9F8782A497`, `h->h`) gives each missile once, right after it has left. After that it can be followed like any other entity (16 of 16).
- **It lasts 5.0 to 5.1 s and then goes off in the air,** some 740 m on. `PED::_SET_PROJECTILE_RANGE_FOR_PED` changes nothing (`p19`), and `WEAPON::_REMOVE_ALL_PROJECTILES_OWNED_BY_PED` doesn't remove it (`p20`). `ENTITY::SET_ENTITY_VELOCITY` (`0x91692E90E3664484`) in every frame speeds it up and steers it: 1,076 to 1,180 m in 3.9 to 4.2 s, a hit every time (`p21`). Its nose is the model's +X and stays within 1.6 degrees of the way it flies (`p22`, `p23`).
- After its blast the missile stays where it is for 2 to 3 frames before it is gone.

**The jets now fire the game's own missiles** (`military.rs`, `missile.rs`, `craft.rs`, `fight.rs`, `shape.rs`, `natives.rs`, `trail.rs`). Backup of what was there before: `before-game-missiles\` (sources, design notes, changelog, and in `installed\` the `ReaperVI.asi` `c29c9970f8cd7e70…`, 986,112 B, and the sound script).
- **The flight stays the mod's,** as the user asked, and so do the helicopter's rockets. When a jet comes within reach (`FIRE_M`: 1,350 m of one of the big two, 700 m of a Destroyer) its pilot is given two orders 0.35 s apart (`Salvo`), each at another spot on the armour. The mod then steers each missile there by its velocity, from the jet's 170 m/s up to 340 m/s. If a pilot doesn't fire within a second, the mod's own missile props are used as before; that didn't happen in any test.
- **Fault 1: hits weren't counted.** In the first fight four missiles "went off 15 to 33 m from their spot". Traced: the blasts were 2 to 15 m from the spots. The check looked 27 m further along the way, although the missile had already stopped at the hull. Now `Flown::stopped` tells when it has struck something, and the hit is judged there with `shape::near`. Tests: `it_is_known_when_the_game_has_stopped_one`, `a_blast_beside_it_is_near_it`.
- **Whose blast it is:** the game's blast of such a missile looks like that of a player's rocket. `fight::in_flight` holds the way each of them is about to fly and `fight::went_off` where one has just gone off, so that they aren't taken for the player's. Test: `a_missile_of_the_military_is_its_own_too`. A blast of the same kind set off by the test script during a fight still counted as the player's.
- **Fault 2: some flew through.** Against Sovereign 4 of 18 went off in the air after 4.3 to 5.1 s, 154 to 496 m from where they were to go: part of the skin isn't solid to the game. An attempt to turn them towards the middle of the body didn't help. Now one that still flies 0.07 s after it got to its spot (`Flown::slipped`) has its blast set off there by the mod, and the missile itself is kept out of sight 180 m below ground until it runs out, as it can't be removed. Test: `one_that_meets_nothing_solid_goes_straight_on_and_is_known`.
- **Smoke:** the missile's own grey trail can be seen from beside the jet but not from the street. So it gets the skydivers' smoke as well. At 0.7 of a prop missile's size that was a thick cream sausage; compared in the game at sizes 1.76, 0.7 and 0.35 (`sm8`), 0.7 gives a slim white line that stays for some seconds, which is 0.25 of a prop missile's (`SHARE`). `proj_trail_rocket` breaks up into puffs at that speed.
- **Dashes in the smoke** (seen in the first wide takes for the video, build `697d9696387da643…`; backup of `trail.rs` and that build: `before-less-smoke\`). A trail was whole at first and broke up into dashes 34 m apart. Measured with trails of a script at 340 m/s, 25 ms a frame (`sm9` to `sm12`):
  - Not the cause: the drawing distance (`SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST` works as called, and changes nothing here), the size, or how many frames' way the starting points cover (over four frames it got worse).
  - The cause: the game has room for only so many of these puffs at once. One trail with 3 starting points is whole even 400 m away, the same trail with 12 is not. Five trails with 3 each broke up after about a second, and with 12 each after a quarter of that. A jet's two missiles and a helicopter's four rockets had 18 between them.
  - First a missile got 2 starting points and a rocket 1 (`smokes_of`; build `a5b4baa9d8c6b993…`). Filmed again (`e1wide3`), a helicopter's rockets still left tan dashes. Tried by script, two rockets at a time (`r8a`): the smoke alone was whole, with the flame effect `proj_trail_missile` next to it it broke up. That effect has an emitter for smoke of its own (`proj_trail_missile_cam`, read from the effect's record in `weap_core.#pt`), which shows as the tan dashes and takes puffs from the same store.
  - Now a rocket or missile of the mod's burns with `veh_plane_afterburner` from `veh_core`, which has no smoke. It looked too faint to be used at first, because an effect can have quantities a script sets (`GRAPHICS::SET_PARTICLE_FX_LOOPED_EVOLUTION`, `0x4F05327FC98B0C76`, `i32,u32,f32->`, read from its code at `0x03C18130`) and this one's "throttle" was at 0. At 1 and a size of 0.35 it is a white flame with a violet end, some 1.4 m long (`f2a`). Filmed with it (`r9a`): four rockets with one starting point each leave whole trails, with two each they break up. So everything has one now (`smokes_of`), 6 for a jet's two missiles and a helicopter's four rockets. With that the jets' own missiles left beads instead of a line (`g1wide1`, `g1wide3`): their smoke was the thinnest, with a size of about 0.73 close by. Filmed side by side at 340 m/s (`r10a`): 0.73 from one place is beaded, 0.73 from two is whole, 1.0 from one is whole too. So `SHARE` for them went from 0.25 to 0.5, and nothing of the military's now has smoke of a size under 1.0. Test: `a_trail_from_one_place_is_wide_enough_to_be_whole`. A burning aircraft keeps `proj_trail_missile`. Tests: `a_missiles_flame_has_no_smoke_of_its_own`, `a_fights_smoke_stays_within_what_the_game_has_puffs_for`. Backup: `before-clean-flame\` (`trail.rs`, `natives.rs` and that build).
  - What stays: this smoke is only seen within some 450 m of the camera. Further off there is the missile's own flame and thin trail. Eight other effects were tried at 150 to 1,100 m; `proj_trail_missile` reaches further but is grey and broken up too, the others end sooner or show nothing.
- **Checked in game:** Destroyer 10 hits of 10, Sovereign 17 of 17, Harbinger 18 of 18, all "by the military" (the helicopter's rockets included), none counted as the player's. 131 tests passed, build without warnings.
- **Only the player starts a fight.** The user asked why the Destroyer stood still while it was filmed, and whether hits by the military make it do so. They don't: `take_help` takes health and can stagger it, but neither starts nor prolongs a fight (`engage` is only called for the player's hits and near misses). It stood because the test script had fired a rocket for the player. Checked in game with the final build, military brought in from the pause menu and nobody else shooting: in 78 s it took 10 hits (91.0% left), walked 541 m, never took up a fight, and no hit counted as the player's (`peace.py`).
- The user saw two jets hanging still in the air: those were the test's, held between runs. A script can't delete them; they went at the next start.

### Streaks in the sky: set off by damage to the player's own Baller (2026-12-30)

**What is seen.** Yellow, blue and black poles, sheets and spots in the sky for one or two frames. They start 45 to 80 s
after the first blasts and last until the game is restarted. An earlier reading of this fault as corn plants thrown upwards
was wrong, and so were the military, the enlarged object lists, the camera, the beam rods, the solid body, the scorch marks,
the shadows, the fire kind of blast, the blasts' height, and trees.

**Method.** A bad session's 207 beam blasts were logged by a test build and replayed at the same times by a script, with
ReaperVI not loaded, on a fresh start of the game each time (VISE 1.2.2, Vodka Continued 1.1.4, Legacy renderer). One film of
105 s and two of 8 s per session. `streak.py` counts tall streaks only; `blob.py` counts shapes of any form (its small
groups of hits were passing helicopters, checked by eye).

| Replay without ReaperVI | Bad sessions |
|---|---|
| All 207 blasts | every one, also with the blasts' visuals off, 0.5 m higher, and with each launcher switch below |
| No blasts | 0 of 2 |
| Three shots that don't reach the car, twice each (162 blasts) | 0 of 2 |
| One shot by the car, six times (168 blasts) | 1 of 1 |
| The same two sets, car taken away first | 0 of 4 |
| 168 blasts, Standout Customs and ViceGarage not loaded | 1 of 2 |
| 168 blasts, `_SET_VEHICLE_DEFORMATION_DISABLED` / `SET_VEHICLE_CAN_BREAK` false | 1 of 1 / 1 of 1 |
| 168 blasts, `ENTITY::SET_ENTITY_CAN_BE_DAMAGED` false on the car | **0 of 4** (car undamaged) |
| 168 blasts, a plain Baller of the same model (`0xAC66DA55BED1EB5F`) in its place | 0 of 2 (damaged) |
| 168 blasts, a traffic car (`0xFE29572E616C25AD`) in its place | 0 of 2 (damaged) |

- **Launcher switches that made no difference** (one bad session each): `LARP_COPY_SLAB_REUSE=0`,
  `LARP_INSTANCE_LIST_GUARD=1`, `LARP_NO_TEARING=1`, `LARP_ASYNC_COMPUTE=0`, `LARP_DIRTY_4K=0 LARP_COLD_SKIP=0` (the log
  doesn't confirm the last two).
- **Not live physics:** in a bad session the streaks went on with the car frozen (12 faulty shapes in 20 s, 10 before) and
  after it had been moved 800 m away (13). So the damage sets the fault off, and it then affects other drawing too.
- **Doesn't fit yet:** seven sessions with blasts on a 24 m strip beside the car stayed clean, although the car was wrecked
  outright in at least five. Probably it has to be damaged without being destroyed; not tested.
- **Not known:** which fitted part or paint of that car matters, and whether the fault is the game's or the launcher's. The
  Native renderer wasn't tried (the user stays on Legacy).
- **No fix is in ReaperVI yet.** Candidate: `SET_ENTITY_CAN_BE_DAMAGED` false on the player's own car while Reapers are
  about. It changes the game for the user, who was asked and
  said "Not right now" (2026-12-30), so it is on hold.

**Put back, 17:20:** saves, `ReaperVI.ini`, Kerosene's two changed files, the built `ReaperVI.asi` (996,864 bytes, SHA-256
`0840fea5…5734`); HDR on, renderer `normal`, no test scripts left. The test scripts stay in the scratch folder `mil\`.

**Showcase video, disclaimer added (2026-12-30, 17:34):** the user liked the video and asked for a small note that it is early
and may change. "Early version, subject to change" now stands at the bottom right of every shot and under the title on the end
card. Rebuilt from the same clips, nothing else changed: `captures\ReaperVI-military-2026-12-30.mp4` (35.0 s, 2560x1440 at
60 fps, 68,093,165 bytes, SHA-256 `ea67a5c8384e5d9d…`) and `-small.mp4` (1080p, 24,177,341 bytes). Both replace the earlier files.

**Next:** the user plays stage 1 (the military). The car protection is on hold; laser strikes come only after stage 1.

**Pushed to GitHub, 2026-12-30:** at the user's request the military support, its setup steps, the design and plan, and the README's and
changelog's note on the streaks went to `main`. No release and no version change: `Cargo.toml` stays at 0.12.0 and the changelog says
"Unreleased". Checked before the push: 134 tests passed, 14 ignored, 0 warnings, the setup's dry run, and no game files, private details or
fixed paths among the changes. The setup hasn't been run from scratch with its new sound step.

## 2026-12-30 — v0.13.0: the military, as a release

**Asked for:** "Remember to create the new release as well", so that others can say what they think of it too. After the user's first own fight (below) holding it back for the fixes was offered: "No, you can continue with the release."

- **Version:** 0.13.0 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`; "Unreleased" in `CHANGELOG.md` became v0.13.0. The source is otherwise commit `0607fe7`.
- **Backup:** `backup\release-0.13.0-20261230\before\` (the files before, the 0.12.0 app, the installed plugin and the user's `ReaperVI.ini`).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 134 passed, 0 failed, 14 ignored.
- **Full setup from the release zip** (`st21` in the scratch folder, into a made-up launcher, with Python kept away from `G:\Game Modding`, and the tools an earlier check had downloaded): exit 0 in 865 s, beside the user's running game. 611 assets, 20 textures and 103 sounds, all identical to the installed ones, the new `mil_jet`, `mil_heli` and `mil_launch` among them. The generated files, `reaper_vi_audio.luau` and `ReaperVI.asi` match too. The link it made to the game's data was removed.
- No path or name of this PC in the package. `MODLOG.md` and `docs/` are left out of it.
- **The released `ReaperVI.asi` hasn't been started in game.** The user was playing the build before it (`0840fea5…`), which differs in the version number only.

**The user's first own fight with the military** (Sovereign, 17:57 to 18:00, six aircraft): "Tbh I quite like it so far". Their notes: the aircraft need pilots that can be seen from close by, the missiles look and sound like pea shooters for what they do, and the jets can't be heard. From `ReaperVI.log`: 42 hits by the military of about 0.5% each, half of them more than 629 m from the player, and three more of 4% each that were counted as the player's rockets. Those are for the next version.

**The streaks:** the user saw none after Sovereign had destroyed their Baller. One sighting, but it fits the test strip's sessions, in which the car was destroyed outright and nothing followed. So damage without destruction still looks like what sets them off.

**Published:** commit `120405c5bfcde2318b4834a70f5274de085be233` on `main`, tag `v0.13.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.13.0>. GitHub's digests match the local files (`backup\release-0.13.0-20261230\`), which are the ones the setup check used.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.13.0.zip` (also in `G:\Game Modding\`) | 1,052,094 B | `ffeab7c076730ef764441e76f472837263a00dbdb0e8e8f977061d5e021e42c4` |
| `ReaperVI.asi` | 996,864 B | `db667b3e52fea63b40205359956045b52c1e3e3659c7a2644821adb18f6da5b3` |
| `ReaperVI-Setup.exe` | 57,344 B | `8d881e90132e480b21f82e6d684a0fc25ee7bf24386557336b96b0eeb40d3b1e` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.13.0-installed.zip`, 805 files, 146,936,038 B, `811283e4073b9da0c4e06dcb4471156d035b84960760c599bcca27ff7c1f4d07`. It has the released plugin and the assets as installed in Vodka Continued.

## 2026-12-31 — Git history rewritten, commit IDs changed

- **What:** all commits and tags on GitHub got new IDs (`main` `cde6c36` -> `95f0968`), to take personal details out of the commit data and user-folder paths out of this log. Commit IDs in this log were updated to match. Dates, messages and code are the same at every commit.
- **Checked:** every old commit compared with its new one, `git fsck` clean, a fresh clone scanned, all 9 releases and their files still there.
- **Backup:** `_backups\git-history-cleanup-20261231\` (local only).
- Don't push or merge from a copy made before this date. New commits use the GitHub no-reply address.

## 2026-12-31 — Crews, searchlights, bigger blasts and louder jets, and a video at night

**Asked for** after the user's first own fight with Sovereign: people in the helicopters and jets, "more so the helicopters", for those who look with a free camera; missiles that don't "look and sound like pea shooters" for the damage they do; jets that can be heard. Then, on the evening of 2026-12-30: a showcase video at night without text, and searchlights on the helicopters. The user picked the sound `boom_2`. They haven't picked one of the three flybys yet: `fighter_2` is built in. Tested in the night of 2026-12-30 to 31 on Vodka Continued 1.1.5 with VISE 1.2.2, with the user's permission.

**Backups:** `G:\Game Modding\_backups\saves-20261230-night\` (saves, all plugins and their settings, scripts, `vise.ini`; the plugin installed before was 996,864 B, `0840fea5…`). Source: `backup\military-notes-20261230\before\` and `before2\`; the sounds and how they were made in `sounds\` beside them.

**What changed:**
- **Crews** (`src/craft.rs`): pilot and co-pilot in the Maverick, the Super Volito and the Valkyrie, a pilot in the LAZER; navy pilots in the military's. They are made visible and removed along with their aircraft, wrecks included.
- **Searchlights** (`src/lamp.rs`, `LAMPS` and `lamp_typ` in `tools/build_military.py`): a prop on the front strut, turned to the Reaper no faster than 0.35 rad/s and wandering over it. The light itself is a `CLightAttrDef` (672 B) in the archetype file, made from the game's `am_lights_misc.#typ`. Near: 20,000 cd, 480 m, for a Destroyer. Far: 150,000 cd, 1,350 m, for the big two. On from 20:00 to 6:30. A helicopter that is still flying in has none until it is within reach.
- **Blasts** (`src/military.rs`, `src/takeoff.rs`): size 3 to 7 on a Destroyer, and 9 to 45 on the big two, growing with the player's distance up to 1,500 m. The effect is now `exp_air_veh_heli_lod`.
- **Sounds:** `mil_boom` for each hit (full loudness up to 1 km, heard up to 5 km), `mil_flyby` for a jet that passes within 1.3 km, and a louder `mil_jet`.
- **Double count** (`src/fight.rs`, `src/military.rs`): missiles of the military that slipped through the hull no longer count as the player's rockets.

**Two mistakes of mine on the way:**
- **The first searchlights crashed the game** (00:56, and again at 01:03 and 01:06 when provoked): `int3` at `+0x3202C`. The donor lamp casts shadows (flags `0x1180`). For such a light the game lists everything in its cone, here half the city, in memory of which it has 3,072 KB a frame (allocator `+0x31E30`, list builder `+0x25D8030`). With the camera beside a helicopter that rose from 0.6 to over 3 MB. With `0x100` alone it still crashed; with `0x80` alone it peaked at 2.5 MB. Without shadows (`LAMP_FLAGS = 0x1000`, the visible beam only) it is 0.14 to 0.52 MB, the same as with no lamps.
- **The first big blasts threw debris as big as houses.** `exp_air_veh_plane` flings aircraft parts that grow with it. That can't be seen at night, and stood out in daylight at size 18 to 30. Twelve effects were compared by day at 1,300 m; `exp_air_veh_heli_lod` is fire, sparks and black smoke only, by day, by night and from 200 m.

A crash during start-up at 00:10 was a different one, inside the launcher (`vodka-continued.exe+0x2df1be`). Its cause isn't known.

**Checks:**
- 0 warnings; `cargo test --release --offline`: 141 passed, 0 failed, 14 ignored.
- In game with the final build: a Destroyer and Sovereign by day (no debris; 30 hits by the military) and both again at night for the video. No warnings or errors in `ReaperVI.log`, no crash.
- With the lamps as they are now, but before the last change of the blasts: four minutes each with Sovereign and Harbinger while the camera hopped from helicopter to helicopter, at most 523 KB of the 3,072. Script-made objects: 136, 141, 136 around two rounds with a Destroyer, so nothing is left behind.
- The booms fall on their flashes, near ones louder. The recorder's sound runs 1.06 s off the picture, not the 0.3 s its own file says; the cuts allow for that.
- **Not checked:** the setup from scratch with the new models and sounds, LarpMoreBetter, Harbinger with the new blast effect, a mission that starts meanwhile. How the whole mix sounds is for the user to judge: a big fight is loud and dense.

**Afterwards:** the game closed, saves and `ReaperVI.ini` put back and compared with the backup (identical), HDR on again, test scripts removed. The new build stays installed. Not committed, no release.

**Video:** `captures\night-20261231\reapers-at-night-1440p.mp4` (46.5 s, 72,459,963 B) and `-1080p.mp4` (27,453,301 B). No text, minimap or health bar. The big jumps between frames were looked at: explosions and burning wreckage.

| Installed file | Size | SHA-256 |
|---|---|---|
| `ReaperVI.asi` | 1,003,008 B | `705cabb5846e89eed830c50934d8a3b179bd41e656e3f1d25d48e70c23427ef3` |
| `reaper_mil_lamp_near.ztyp` / `_far.ztyp` | 655,376 B each | `cf9f5cac…` / `d15fb436…` |
| `reaper_mil_lamp_near.zdr` = `_far.zdr` | 54,096 B | `0ea7416c…` |
| `mil_boom.wav` | 480,044 B | `1fe5def9…` |
| `mil_flyby.wav` | 864,044 B | `03a3d200…` |
| `mil_jet.wav` | 970,244 B | `0c6a5d6f…` |
| `reaper_vi_audio.luau` | 17,223 B | `1486dae5…` |

## 2026-12-31 — The searchlights were far too bright

**The user, about the night video:** "they look far too intense". While the first dimmer version ran, seen through the KVM: "those look far better".

- **Files:** `LAMPS` and `lamp_typ` in `tools/build_military.py`; the two `reaper_mil_lamp_*.ztyp` in `plugins\ReaperVI_assets\`. The plugin is unchanged.
- **Backup:** `backup\lamp-brightness-20261231\` (the script and the installed files before).
- **Beam and light:** near 20,000 to 7,000 cd, and the strength of its shaft 8 to 3; far 150,000 to 50,000 cd, and 2 to 0.3. The far beam was still solid white next to a helicopter with 0.7, which is why it went down once more after the user had seen it.
- **The white star** around a lamp that shines towards the camera was the donor's lens flare: `+404` names the flare, `0` for none. Two other settings were tried first and didn't change it: `+408` (thought to be its share of the light) and `coronaIntensity` at `+372`. The donor has 100 cd, so its flare had grown with the light. With `0` a small glint is left when one looks into the lamp from right in front of it.
- **The police searchlight** (asked by the user): the lamps are the mod's own. `_DOES_VEHICLE_HAVE_A_SEARCHLIGHT` said no for the police Maverick, the Buzzard, the Valkyrie, the LAZER, the Maverick and the Super Volito when made by a script, and `SET_VEHICLE_SEARCHLIGHT` did nothing. A police helicopter of the game's own in a chase wasn't checked. The game's files do have a `veh_proxy_searchlight.#dr`.

**Checks:** a Destroyer and Sovereign at night with the final files, about 15 minutes, no warnings or errors in `ReaperVI.log`, no crash. The installed files are the ones built from the script as it is now. Saves, `ReaperVI.ini` and HDR put back as before.

**Not solved:** in one take of the version before the last, the picture was smeared to the right and downwards for half a second. It wasn't in the ten other takes of that session, nor seen in the eleven after it. The minimap can't be hidden by a command; the video is filmed at 3840x2160 and cropped to 82%.

**Video, filmed again:** `captures\night-20261231\reapers-at-night-1440p.mp4` (40.6 s, 56,910,792 B) and `-1080p.mp4` (26,673,754 B). The shot of the burning jet is from the first version; no lamp is in it. The first version is in `first-version-lights-too-bright\` beside them.

| Installed file | Size | SHA-256 |
|---|---|---|
| `reaper_mil_lamp_near.ztyp` | 655,376 B | `c9e53f58b205d9d0…` |
| `reaper_mil_lamp_far.ztyp` | 655,376 B | `8265169f610ce25d…` |

### Pending
- The user's word on the blasts, the sounds (which flyby) and the searchlights. Released as v0.14.0 in the meantime (below).
- Stage 2 (laser strikes) once they are happy with stage 1.

## 2026-12-31 — v0.14.0: crews, searchlights, bigger blasts, as a release

**Asked for:** "Push it to GitHub and make a new release", and that nothing in it identifies the user.

- **Version:** 0.14.0 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`; "Unreleased" in `CHANGELOG.md` became v0.14.0.
- **Backup:** `backup\release-0.14.0-20261231\before\` (the source and documents before, the 0.13.0 app, the installed plugin and `ReaperVI.ini`).

**Checks:**
- 0 warnings; `cargo test --release --offline`: 141 passed, 0 failed, 14 ignored.
- **Full setup from the release zip** (`st22` in the scratch folder, into a made-up launcher, with Python kept away from `G:\Game Modding`, and the tools an earlier check had downloaded): exit 0 in 489 s. 615 assets, 20 textures and 105 sounds, all identical to the installed ones, the two searchlights and the new `mil_boom` and `mil_flyby` among them. The generated files, `reaper_vi_audio.luau` and `ReaperVI.asi` match too. The link it made to the game's data was removed.
- **Identifying details:** names, emails, user folders and the PC's name were searched for as plain text and as UTF-16, so inside the `.asi` and the `.exe` as well. None in the package, the repo's files, all versions of them in the history, the commits' authors and messages, the text of every release, and the 27 files attached to the older ones. The search was first tried on a file with such details planted in it.
- **The released `ReaperVI.asi` hasn't been started in game.** It differs from the build tested on 2026-12-31 (`705cabb5…`) in the version number only.

**Published:** commit `84e82075ac38810b430c0540e509dc98a7aded82` on `main`, tag `v0.14.0`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.14.0>. GitHub's digests match the local files (`backup\release-0.14.0-20261231\`), which are the ones the setup check used.

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.14.0.zip` (also in `G:\Game Modding\`) | 1,065,341 B | `1ed120ae9397f73284002fbe140873930c627c996353a73f3962bc20d335fd3c` |
| `ReaperVI.asi` (installed in Vodka Continued too) | 1,003,008 B | `89d65591634db1f3ae284d091e39debf5d59329dc892226da20e3af107ebd0de` |
| `ReaperVI-Setup.exe` | 57,344 B | `0559cd476bd69a65a0f0054de876b0224d07a35692ca6ef599045c9670eb261c` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.14.0-installed.zip`, 812 files, 148,265,221 B, `afd329e303bf65db722689d30ae43e1219960d1059c131e05cbd7fb5f0dcf577`. It has the released plugin and the assets as installed in Vodka Continued.

## 2026-12-31 — No military because another mod had hooked the game's code

**Reported by the user**, with v0.14.0: a Destroyer came, the military was brought in from the menu, and nobody came.

- **Cause:** `src/clear.rs` compares six functions of the game with what it expects before any aircraft is made. Two of them began with a jump into another mod, VISF (`mods\visf.dll`, 5,324,800 B, dated 2026-12-31 12:55): the queue of vehicles to delete, `+0x9EA7E0` (`E9 8B 5D F4 FE CC CC CC`), and the leaving of the natives' lock, `+0x4D9DAB0` (`E9 AB 2B B9 FA CC`). Read from the running game. So `works()` said no at 13:20:48, for the news helicopters as well, and the menu went on offering "Bring in" and "Send away".
- **What those hooks do** (disassembled from the file): the first turns down up to seven vehicles that VISF keeps for itself and passes all others on; the second does work of its own while the natives' lock is held and passes the call on. The game's own calls go through both, so ours can too.
- **Fix:** `fits()` takes a function that begins with a jump (`E9`), if at most the 14 bytes after it are filler or unchanged and at least 8 bytes behind that are as expected. Which functions were changed is logged. `craft.rs` now checks that an aircraft is gone; after 10 s the game is asked once more, and after another 10 s no more are made in that session. The menu says why nobody can come.
- **Backup:** `backup\hooked-delete-20261231\` (the sources before, the installed v0.14.0 plugin, the user's ini and log).
- **Checks:** the new test failed with the old rule and passes with the new one; 146 passed, 0 failed, 14 ignored; 0 warnings. `ReaperVI.asi` 1,009,664 B, `604923ef67419319cf5b535384f2d264e88e9168fa77f20e81807d63ba406af8`, installed in Vodka Continued. **Not yet seen in the game:** the user wants to try it themselves. Not committed or released; v0.14.0 has this fault for everybody who uses VISF.

## 2026-12-31 — v0.14.1: the military comes again, as a release

**Asked for:** push the military fix and release it on GitHub.

- **Version:** 0.14.1 in `Cargo.toml`, `Cargo.lock`, `app/ReaperVISetup.cs` and `app/app.manifest`; "Unreleased" in `CHANGELOG.md` became v0.14.1. Only `ReaperVI.asi` is new for players.
- **Backup:** `backup\release-0.14.1-20261231\before\` (the changed sources and documents, the 0.14.0 app, the installed plugin and `ReaperVI.ini`).

**The fix has now been seen in the user's game** (Vodka Continued with VISF, the build `604923ef…` of the section above). At 18:42:52 the log named the two changed functions, `+0x9EA7E0` and `+0x4D9DAB0`, and went on. News helicopters came at 18:43, the military was brought in at 18:45:53, and its missiles hit the Destroyer 33 times up to the time of the release, with no warnings or errors.

**Checks:** 0 warnings; `cargo test --release --offline`: 146 passed, 0 failed, 14 ignored. No identifying details in the package, its `.asi` and `.exe`, the release text or the files in git. **Not done:** the released `ReaperVI.asi` hasn't been started in game (it differs from the tested build in the version number only), and the full setup wasn't run again, because nothing in it changed but the version.

**Published:** commit `0da8120e6f3f402c4b5c8d58bf3e29bf1e6bbc0d` on `main`, tag `v0.14.1`, <https://github.com/lanadelslayo/ReaperVI/releases/tag/v0.14.1>. GitHub's digests match the local files (`backup\release-0.14.1-20261231\`).

| File | Size | SHA-256 |
|---|---|---|
| `ReaperVI-v0.14.1.zip` (also in `G:\Game Modding\`) | 1,070,763 B | `73a1d5604b9b05952281dc687ebe9edc079504c7024833b73cd03ee918fd3fba` |
| `ReaperVI.asi` | 1,009,664 B | `091c24d2499ba63eedf10288e16343367a6778279f20e405743336c95dce2daf` |
| `ReaperVI-Setup.exe` | 57,344 B | `9ff94a6b8f132c22a1490d1fab7c9bc424af23af3b61e0c1983525e44b290145` |

The user's own full copy, not published: `G:\Game Modding\ReaperVI-v0.14.1-installed.zip`, 812 files, 148,273,657 B, `21c1b98b1a5d6ecaca5020ddf134cd63a91a964bbe6069905c4886e6df80adc7`. It is the v0.14.0 one with the new plugin, setup app and sources.

Vodka Continued still has the build `604923ef…`, because the game was running. It does the same and only calls itself v0.14.0.

**Found in the same session, not changed:**
- Against a Destroyer on its own only one jet comes, half of `military_aircraft = 6`. Followed for 40 s, it was within 1 km of the player for about 12 s and otherwise up to 2.4 km out, so the user hadn't noticed any. For the rewrite's Aircraft add-on: pairs that turn back sooner.
- The first jet and at least one helicopter were gone within about 25 s of the player's death at 18:49:04, with no line in the log that says why. New ones set off from 18:49:48.
- The Destroyer walked through the raised highway over the river near (-1065, -690), and `leg_impact` logged nothing: it is blind where the map isn't loaded. The rewrite's design deals with this.

### Pending
- The user's word on the blasts, the sounds (which flyby, and whether a big fight is too loud) and the searchlights.
- Stage 2 (laser strikes) once they are happy with stage 1.

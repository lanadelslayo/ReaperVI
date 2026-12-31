# ReaperVI — Sovereign, Harbinger and a Destroyer for GTA VI (VISE)

A **2 km Sovereign-class Reaper**, the **2 km Harbinger** and a **160 m Destroyer**, all at their canon size, separately or together. Each descends on Vice City in single-player PC **GTA VI (`1.0.2.1`)**: it lands, stalks the area, hunts you and the traffic around you, and burns the streets with its red beams. It's a native Rust [VISE](https://github.com/letilav0/VISE) plugin (`ReaperVI.asi`) with **zero base-game file overrides**. It's offline and story mode only.

This repository ships **code only**. Every model, texture and sound is rebuilt on your PC from your own copies of *Mass Effect 3 Legendary Edition* and *GTA VI* by the setup script.

## Features
- **Invasions** (`src/invasion.rs`). Now and then, in free roam, the Reapers come by themselves.
  - A horn sounds far off and a storm gathers over 40 seconds. Then one to five of them come down round you, one after another: Destroyers alone, or behind Sovereign, or behind Sovereign and Harbinger.
  - They stay for about 6 minutes, then take off one by one. If you travel on, those left behind leave and others come down near you.
  - **Never in a mission.** One only starts after a minute of free roam, with you alive and outdoors. If a mission or a cutscene begins during one, the Reapers leave at once.
  - Another only joins while there is room: the plugin's time per frame, your frame rate and the game's own lists all count.
  - By default 20 to 45 minutes of free roam lie between two. Start or end one, or turn them off, in the pause menu (**VISE Plugins > ReaperVI**) or the VISE menu.
- **Its own page in the pause menu,** under **VISE Plugins**. Call Reapers, start invasions and change the settings from there, with the keyboard, the mouse or a controller. See [Controls](#controls-and-configuration).
- **Destroyer (`F1`): 160 m (its canon size), 120 body parts, 123 add-on models.**
  - ME3's destroyer without the cannon on its back, built from its own four meshes, textures and skeleton, with its own BioWare animations (`CB_Idle`, `CB_Walk`, `CB_Fire`, `CB_OpenMouthPose`).
  - **Gliding landing.** It doesn't drop straight down like the others. It picks a way in with few buildings in it, and comes in folded up for flight, nose down, on a long glide. It flares nose-up as it brakes, unfolds its legs (ME3's fold, staggered leg by leg) in the last few seconds, and sinks onto them. Its hind feet touch down first, like an airliner's main gear. Its nose then comes down onto its front feet with a stomp, a crouch and a flash, and it slides to a stop on its planted feet.
  - **Walks on its legs.** Every step is planned (`src/gait.rs`). It walks at about half its canon pace (about 8 m/s on average, in two pushes per 9.6 s cycle), two diagonal feet at a time. As a foot lifts, it picks its next foothold where the body will be when it lands: a level spot on the street or on a roof, clear of towers and of its other feet. A foot that is down stays exactly where it landed until it lifts again, on turns too. The body rises, dips and leans with what its feet stand on, and waits if a leg is near full stretch.
  - **Its feet grip.** The two big claws on each foot stand spread on the ground, each at its own height. They close to a point as the foot lifts, and open again just before it lands, as in ME3. Their hydraulic pistons follow, and so does the dew claw.
  - **One projector**, behind the four armoured face plates. As it charges, the plates swing open as in ME3 and bare the glowing emitter. The beam fires straight ahead from the emitter, so the Destroyer turns to face what it shoots.
    - **Ordinary shots are fired on the move:** a 3 s charge and a 3.4 s burst, without breaking its stride. It breaks off if it walks up to its target or has to turn away from it.
    - **A charged shot follows every two or three of those.** It stops, plants all four feet and charges for 6 s. Its body draws back, then lunges forward as it fires (ME3's own `CB_Fire` move) while its feet stay where they are. The beam is twice as thick and lasts 5 s, with bigger blasts. It then straightens up and walks on.
  - Its head proper, the pod below the plates, has five three-segment claws that move with ME3's idle, walk and fire animations.
- **Harbinger (`F3`): 2,000 m, 141 entities, 92 add-on models.**
  - It's built from its own ME3 mesh (`HarbingerA_MDL`), and walks on four legs with Sovereign's animations enlarged.
  - Three beams fire from the front plate, each with its own cone, target and timer.
  - Its six amber eyes glow in any light, with the long horizontal lens streaks they have in ME3.
  - It uses its own laser sounds, and mixes its growls with the horns while it hunts.
  - All three can be out at once. They don't walk through each other (`src/traffic.rs`): each looks ahead along its own path and theirs, walks round on whichever side costs it least, turns on short strides where there is little room, and waits if there is no way past.
- **Sovereign (`F8`): 2,000 m, 117 entities, 85 add-on models.**
  - The body moves on 26 bones: the hull, FrontClav (which carries the two projector arms), 12 leg segments, the two-part spire, the shoulders, the hips and the six upper claws. They're driven by BioWare's own *Mass Effect 3* `SOV_Idle` and `SOV_Walk` animations, plus a descent-and-unfold landing.
  - Sizes are set at build time (`--height`, `--harbinger-height`, `--destroyer-height`). `src/parts_gen.rs`, `src/parts_har.rs` and `src/parts_des.rs` are generated to match.
  - They are built at canon size by default (ME3's own meshes are 2 km tall). At that size Sovereign splits into 83 body pieces and Harbinger into 90 (cut so no piece reaches past the game's streaming limit), all shown at once, and is drawn and textured from up to 10 km away. Smaller builds still work, e.g. `--height 640 --harbinger-height 960`.
- **Real ME3 textures.** Sovereign's and Harbinger's colour and normal maps are ME3's own at their full 4096×4096, and stream at runtime through `vise-textures.asi` (`.dgtex`), with no `.rpf` repacking. (Mass Effect 1's Sovereign has one 4096×2048 sheet for the whole ship, about half as sharp.)
- **Planned steps.** All three choose where each foot goes (`src/gait.rs`) and step there with a two-bone IK. Sovereign and Harbinger lift one foot at a time, the Destroyer two. A foot that is down stays exactly where it landed until it lifts again.
- **Sovereign's twin beams.**
  - They fire from the round ports on the two underside projector arms (each beside the barrel with the lit holes, pointing forward and down along it). The left one covers from 2° across the bow to 26° out; the right one from 4° across to 24° out, fitted to where its own legs leave it a clear shot.
  - The beams are **self-lit 3D rods**, on a stock GTA VI emissive shader, so they stay red in any weather or time of day. A soft 2D glow is drawn around them.
  - The rods are hidden behind the Reaper's own legs: the leg collision comes from capsules fitted to the leg meshes (48 for Sovereign, 40 for Harbinger). When a beam hits, you get explosions, fire and camera shake.
- **Beams you can dodge** (`src/sweep.rs`).
  - They are as wide as Mass Effect 3's (a bright body 1.6 m across), and run over the ground as fast as those that chase Shepard to the Conduit in London: 7.4 to 10.7 m/s.
  - A beam comes down 9 to 14 m short of you and runs towards where you were going when it fired. It passes up to 5 m to one side, and is slow to follow if you turn, brake or change your speed. Stand still, and about one in four hits you. Watch which side it goes to and run to the other, and hardly any do.
- **A hit kills, a near miss hurts** (`src/harm.rs`). On foot, on a bike or on a scooter, a beam that passes within 7 m costs up to half of your health, and a close one knocks you over, but never takes the last of it. What does kill you is the beam itself, or a foot. In a car or an aircraft, the blasts are as dangerous as any. The log (`ReaperVI.log`) says what you died of.
- **Hunting.** It picks targets near you (you, vehicles, pedestrians), commits to each for 20–35 s, and charges and fires each projector on its own timer.
- **The Reaper horn.**
  - ME3's iconic horn sounds once as it lands (a London horn).
  - While it hunts, it plays one of 7 takes from Tuchanka, London and the Earth prologue, chosen at random every 22–34 s.
  - The Destroyer has its own horns, calls, landing roar, footsteps, servos and laser, from its fights on Rannoch and Tuchanka.
  - Sovereign and Harbinger have the capital ships' touchdown, footsteps, servos and take-off, and the ground tears where their beams hit. Sovereign's voice and laser are those of the Reapers on Earth.
  - Its range scales with the Reaper, as the other sounds' do, so you hear it across the map. Footstep stomps, servo whine and beam charge/sweep sounds play too, all positioned in 3D through VISE's XAudio2 audio (`scripts/reaper_vi_audio.luau`).
- **Solid bodies.** Every body part, hull to feet, carries 16 to 72 collision boxes fitted to its mesh, so vehicles, aircraft and people can hit it. The Reapers themselves move by script: nothing can push them over.
- **They crush what they step on** (`src/crush.rs`). A foot that comes down on vehicles or people, or a leg that swings into them, wrecks the vehicles and kills the people. It can be turned off (`crush`).
- **You can fight them** (`src/fight.rs`, `src/reaper/hurt.rs`).
  - Explosives hurt them wherever they go off on the hull, whoever fired them. The armour takes most of it. The weak point is where the beam comes from, and only while it charges or fires: there a rocket counts five times as much, and bullets count too.
  - **A Destroyer can be destroyed,** with Mass Effect 3's own animations from the end of Rannoch. It flinches at a hit in the open core, staggers at two thirds of its health, and goes down at one third. It lies there for a few seconds with its firing chamber hanging open and glowing, then gets up again if you let it. At nothing left it rears up, blows up in stages and falls. What is under it is crushed. The wreck burns for 75 seconds, then fades away.
  - **Sovereign and Harbinger can be driven off.** Mass Effect 3 never shows one of the big ones die on the ground, so these leave. A hit in an open port puts it out for 8 seconds, a heavy blow puts out all of them and leaves them hanging open for 14, and once it has had enough it sounds its horn and takes off.
  - **Shoot at one from nearby and it stays to fight** (1,500 m for the big two, 400 m for the Destroyer; a near miss counts). It stops walking, turns to keep facing you and fires more often, and the big two charge twice as long. Leave that zone, or leave it alone for two minutes, and it goes back to its patrol with what health it has left. Hit from further off, it comes after you.
  - Your rockets fly for up to 14 seconds while a Reaper is out. The game blows them up after 5, about 645 m away, which is short of a port 400 m up. Once the Reaper is gone they are as the game has them.
  - A bar in the banner shows what is left of it.
  - `reaper_toughness` sets how much they can take, and `fight` turns it off.
- **News helicopters** (`src/news.rs`). Half a minute after a Reaper has landed one comes to film it, and a second a little later. They circle on your side of it, nose towards it, keep clear of every Reaper and fly over towers in their way. They can be shot down; then another comes after a minute and a half. They leave when the Reapers do. `news_helicopters` sets how many there may be, 0 for none.
- **Crews and searchlights** (`src/craft.rs`, `src/lamp.rs`). Every aircraft has its crew sitting in it, for those who go and look with a free camera. From dusk to dawn (20:00 to 6:30) the helicopters of the news and of the military light up the Reaper they are there for.
- **The military joins in** (`src/military.rs`). About 20 seconds after a fight or an invasion has begun, fighter jets and an armed helicopter come by themselves and attack.
  - They go for the hull and legs, never for the weak points, and wear a Reaper down to a third of its health at the most. The rest is up to you. The health bar has a mark there while they are about.
  - The Reapers fire at them: about one shot in three goes to an aircraft, and about half of those bring it down. The port is open meanwhile, which is your chance. Another aircraft comes a minute later.
  - No missile is aimed at anything within 60 m of you, and they never give you a wanted level.
  - The pause menu sends them away and brings them in, also against a Reaper nobody has fired at. `military_aircraft` sets how many there may be at once; for a Destroyer on its own half as many come.
- **Taking off.**
  - Sovereign and Harbinger leave as Sovereign does in ME3's invasion of Earth (`SOV_TakeOff`): it crouches, springs off its feet, folds its legs behind it and climbs away.
  - What goes with it is from Sovereign leaving Eden Prime in Mass Effect 1 (`src/takeoff.rs`): dust boiling up round its feet, lightning striking its hull, vapour from its flanks, and that scene's roar if Mass Effect 1 Legendary Edition is installed beside ME3.
  - The Destroyer lifts off and climbs away nose-up, folding its legs.
  - They fade into the haze before 10 km, where the game stops drawing things.
- **Several at once.** Each part of a Reaper takes a slot in a few of the game's fixed-size lists, and GTA VI stops when one is full. ReaperVI asks for bigger lists in memory while the game starts (`src/pools.rs`), and doesn't send a Reaper there is no room for.
- **Buildings.** It scans ahead for buildings too tall to walk on and walks round them, choosing the clear heading nearest its goal. If it is boxed in, it slows down while it turns out. Its feet plant on lower roofs: up to 112 m for Sovereign and Harbinger, and 35 m (about 11 storeys) for the Destroyer, whose hips stand only 27–35 m up. A swinging foot rises before it reaches the wall. Legs that still go into a building set off a blast, a crash and camera shake.
- **Storm weather and lightning** as it arrives (optional).
  - While the storm is in, its rain fog and far haze are held down, so you can see the Reaper from a long way off.
  - Once every Reaper has landed, the storm clears over two minutes. It blends back into the weather the game had before, and the game's own weather then carries on from there.
  - A Reaper spawned with its hotkey lands straight ahead of you, at most 1,100 m away, so a canon-size one isn't lost in its own storm.
  - If Kerosene or another trainer changes the weather while the storm is in or clearing, ReaperVI leaves the weather to it and doesn't put its own back.
- **Clouds above the Reapers.** Every GTA VI weather draws its cloud layer from 200 m to 1,500 m, which would hide a 2 km Reaper's body. While a Reaper is out, the layer is raised to start 300 m above the tallest one, so it comes down out of the cloud deck and stays in full view. The layer eases back after the last one leaves.
- **Zero base-game overrides.** Models load from `plugins/ReaperVI_assets/`, textures from `mods/textures/reaper_vi/` and audio from `scripts/reaper_vi_audio/`.

## Requirements
- An owned PC copy of **GTA VI (`1.0.2.1`)** with **VISE `v0.9.8` or newer** (v0.9.10 is the one tested), on whichever launcher you use with it, with `vise-textures.asi` and `vise-luau.asi` enabled.
- An owned PC copy of **Mass Effect Legendary Edition** (ME3).
- **Python 3.10+** ([python.org](https://www.python.org/downloads/windows/); tick *Add python.exe to PATH*).
- Only to build from source or use custom sizes: **Rust** (`msvc` toolchain) plus the **Visual Studio C++ Build Tools**.

## Easiest: the setup app (release download)
Each [release](https://github.com/lanadelslayo/ReaperVI/releases) has a zip with a prebuilt `ReaperVI.asi`, the setup script and **`ReaperVI Setup.exe`**, a small Windows app. You don't need Rust.

1. Close GTA VI. Extract the zip anywhere.
2. Run `ReaperVI Setup.exe`. It finds Python, Mass Effect 3 LE, GTA VI and your launcher. Any launcher works: it looks for the folder that has VISE in it (`vise_core.dll`), and if there are several, picks the one you played with last. Use *Browse* for any folder it misses.
3. Press **Install**. The first time, it asks you to download one tool by hand: [UE Viewer](https://www.gildor.org/en/projects/umodel) (`umodel_win32.zip`), which reads Mass Effect 3's files. Its author asks people to get it from that page. Leave the zip in your Downloads folder and press **Install** again. The window shows each step and the log. It takes about 7 minutes on the test PC, most of it in step 5.
4. Start GTA VI with VISE. Press `F8` for Sovereign, `F3` for Harbinger or `F1` for the Destroyer. Or pause the game and open **VISE Plugins > ReaperVI**.

*Uninstall* in the same window removes every ReaperVI file.

**Black Reapers?** VISE can't find the game's textures from your launcher's folder. Run the setup again: it links them (`game\data` beside the folder with `vise_core.dll`), and replaces a link that has broken. Do this after you change launchers, extract a new version of yours into another folder, or move GTA VI. If the link can't be made, the setup says what to do instead. (Up to v0.9.1 they could also be black from far off, and for some seconds after landing. v0.10.0 fixes that.)

The prebuilt plugin contains code only. Everything that comes from Mass Effect 3 (models, textures, animations, sounds) is built on your PC from your own copy. That includes the two animation banks and three shape files the plugin reads from `plugins/ReaperVI_assets/` at load time. The prebuilt plugin is compiled for the canon sizes. To use custom sizes, pick *Custom sizes* in the app, which rebuilds the plugin with Rust.

The app is built from [`app/ReaperVISetup.cs`](app/ReaperVISetup.cs) by [`app/build_app.cmd`](app/build_app.cmd). That script uses the C# compiler that ships with Windows' .NET Framework 4.x, so nothing else needs installing.

## Quick start (all-in-one setup script)
Close GTA VI first: the plugin and its files are locked while the game runs. Then double-click [`setup_reaper.cmd`](setup_reaper.cmd), or run:

```powershell
python setup_reaper.py
```

It does the whole job, start to finish:

1. Picks up UE Viewer (`umodel`), which you download yourself from [its author's page](https://www.gildor.org/en/projects/umodel): the setup opens the page if it can't find `umodel_win32.zip` in your Downloads folder or beside the script. Installs Pillow. Downloads the other open-source tools: VISE, OpenRAGE and `vgmstream-cli`.
2. Extracts Sovereign's mesh, animations and 4K textures from ME3 LE (`BioD_Cat002_080Reapers.pcc`), Harbinger's mesh (`BioD_End001_900Facility.pcc`), and the Destroyer's meshes and textures (`BioD_Gth002_999Reaper.pcc`) and animations (`BioD_Kro002_875Reaper.pcc`). The take-off animation comes from `BioD_ProEar_140Invasion.pcc`.
3. Extracts and decodes the Reaper audio from ME3 LE: the landing horn, 7 hunting horns, beam charge, Harbinger's laser and growls, the Destroyer's own set (24 clips from Rannoch and Tuchanka), and the capital ships' set (46 clips from the Earth prologue, Thessia and London). If Mass Effect 1 LE is installed beside ME3, Sovereign's take-off from Eden Prime comes from there (`snd_PRO_AL.isb`). The sound of a missile being launched is worked out by the setup itself.
4. Extracts the game's own recordings of its fighter jet and its military helicopter with OpenRAGE, for the aircraft that join in (if they can't be read, the setup makes up sounds instead), and 4 stock GTA VI files:
   - `Prop_Am_Camera_Action_01a.#dr` and `am_electronics.#typ`, the model and archetype templates for the body parts.
   - `le_led_diode_02_red.#dr`, the self-lit shader for the beams and projector cores.
   - `am_lights_misc.#typ`, the template for the searchlights' light.
5. Converts everything:
   - 305 `.zdr` + 305 `.ztyp` props (Sovereign 85, Harbinger 92, Destroyer 123, and the military's missile, rocket pods and rockets, and two searchlights)
   - 20 `.dgtex` textures
   - `src/reaper_anims.bin`, `src/reaper_des_anims.bin`, `src/reaper_sov_shape.bin`, `src/reaper_har_shape.bin`, `src/reaper_des_shape.bin`, `src/parts_gen.rs`, `src/parts_har.rs` and `src/parts_des.rs`
6. Compiles `ReaperVI.asi`. If a prebuilt `ReaperVI.asi` sits beside the script (a release) and the sizes are the defaults, it uses that instead and needs no Rust.
7. Installs into the folder of your launcher that has VISE in it (`vise_core.dll`), whichever launcher that is, including the animation banks and shape files in `plugins/ReaperVI_assets/`. If `vise-textures` couldn't find the game's textures from there, it links `game\data` beside that folder to the game's own `data` (without it the Reapers are black). Then it checks the result.

Pass the paths yourself if they aren't detected. Add `--dry-run` to preview without changing anything:

```powershell
python setup_reaper.py `
  --me3-dir "G:\SteamLibrary\steamapps\common\Mass Effect Legendary Edition\Game\ME3" `
  --gta6-dir "G:\Games\GTA VI" `
  --runner-dir "G:\Games\My Launcher"
```

`--runner-dir` takes the launcher's folder or the one in it with `vise_core.dll`. (`--vodka-dir`, its old name, still works.)

Other flags:

| Flag | What it does |
|---|---|
| `--height <m>` | Sovereign's height in metres (default 2000, canon) |
| `--harbinger-height <m>` | Harbinger's height in metres (default 2000) |
| `--destroyer-height <m>` | The Destroyer's height in metres (default 160, canon) |
| `--uninstall` | Removes every ReaperVI file |
| `--skip-build` | Assets only, no compile |
| `--skip-audio` | Skips the audio extraction |
| `--skip-install` | Builds everything but doesn't install |
| `--tools-dir`, `--work-dir` | Where tools and intermediate files go |
| `--force` | Re-downloads and re-extracts |
| `--non-interactive` | Fails instead of asking for paths or for UE Viewer (exit code 3 if that is missing) |
| `--build-from-source` | Compiles `ReaperVI.asi` even when a prebuilt one is beside the script |
| `--detect` | Prints the detected folders as JSON and exits (the setup app uses it) |

## Manual build
1. **Extract Sovereign from ME3 LE** with `umodel_64.exe -export -game=massl -png -psk BioD_Cat002_080Reapers.pcc`. You need `SovereignA_MDL.psk`, `BioAnimSetData_0.psa` and `SovereignA_{Body,Legs}_{Diff,Norm,Spec}.png`. For Harbinger, add `BioD_End001_900Facility.pcc HarbingerA_MDL SkeletalMesh`, which gives `HarbingerA_MDL.psk`.
2. **Extract the audio:**
   ```powershell
   python tools/resolve_me3_audio.py --me3-dir <ME3> --vgmstream <vgmstream-cli.exe> --out <dir>
   ```
   The clips and their exact ME3 sources are listed in `REAPER_AUDIO_PACK` in that file.
3. **Extract the GTA VI donors** with `openrage.exe --game <GTA VI> extract <path> -o <dir>`:
   - `levels.rpf/levels/americas/props/electronics/am_electronics.rpf/Prop_Am_Camera_Action_01a.#dr`
   - `levels.rpf/levels/americas/props/electronics/am_electronics_metadata.rpf/am_electronics.#typ`
   - `levels.rpf/levels/americas/props/lighting/am_lights_emitters.rpf/le_led_diode_02_red.#dr`
4. **Build the props, textures, animations and part table:**
   ```powershell
   python tools/build_reaper_props.py --vise-dir <VISE> --psk <...> --psa <...> --takeoff-psa <Sov_anims.psa> --tex-dir <...> `
     --donor-dr <...> --donor-typ <...> --emissive-donor <...> --stock-pool <GTA VI>\data\ttdb\props\ttdb_props_1_3.ttpf `
     --height 2000 --out <dir> --dgtex-out <dir>
   ```
   Run it again with `--class harbinger --psk <HarbingerA_MDL.psk> --height 2000` and the same output folders, then with `--class destroyer --height 160 --destroyer-dir <umodel output folder>` (it reads `BioD_Gth002_999Reaper\SkeletalMesh3\RPR_BOS_*_NKDa_MDL.psk`, `...\Texture2D\RPR_BOS_*` and `BioD_Kro002_875Reaper\AnimSet\BioAnimSetData_5.psa` there). Then once more with `--class military`, which needs nothing from Mass Effect, for the military's missile and smoke. Their sounds come from `python tools/build_military.py --sounds <folder>`.

   This step also writes `src/parts_gen.rs`, `src/parts_har.rs` and `src/parts_des.rs`, which the plugin compiles against (rebuild the plugin after it). It also writes `src/reaper_anims.bin` and `src/reaper_des_anims.bin`, the animation banks the plugin reads at load time, and `src/reaper_sov_shape.bin`, `src/reaper_har_shape.bin` and `src/reaper_des_shape.bin`, the shapes it uses to tell when a leg hides a beam's glow.
5. **Build `ReaperVI.asi`** (use a Visual Studio x64 Developer Prompt if linking fails):
   ```powershell
   cargo build --release --offline
   ```
6. **Install into your launcher's folder**, the one with `vise_core.dll`:
   - `target/release/reaper_vi.dll` goes to `plugins/ReaperVI.asi`.
   - The `.zdr`/`.ztyp` files go to `plugins/ReaperVI_assets/`, and so do `src/reaper_anims.bin`, `src/reaper_des_anims.bin` and the three `src/reaper_*_shape.bin` files (without those, beam glows near a leg can start late).
   - The `.dgtex` files go to `mods/textures/reaper_vi/`.
   - `scripts/reaper_vi_audio.luau` goes to `scripts/`, and the 101 `.wav` clips (102 with Mass Effect 1's) to `scripts/reaper_vi_audio/`.

## Controls and configuration
- **`F8`** calls Sovereign, **`F3`** Harbinger and **`F1`** the Destroyer. Press it again and it takes off; once more, and it is gone at once. (One that hasn't landed yet goes at once.) During an invasion each key sends away every Reaper of its class. In LarpMoreBetter `F3` also opens the achievements window. To keep them apart, change Harbinger's key, or the list key in that window's own settings.
- **Changing the keys:** write the name of the key in `plugins/ReaperVI.ini`, and start the game again:

  ```ini
  hotkey_sovereign = F8
  hotkey_harbinger = Home
  hotkey_destroyer = Num5
  ```

  | Keys | Names |
  |---|---|
  | Function keys | `F1` to `F24` |
  | Letters and numbers | `A` to `Z`, `0` to `9` |
  | Number pad (with Num Lock on) | `Num0` to `Num9`, `NumPlus`, `NumMinus`, `NumMultiply`, `NumDivide`, `NumDot` |
  | Moving about | `Home`, `End`, `PageUp`, `PageDown`, `Insert`, `Delete`, `Up`, `Down`, `Left`, `Right` |
  | Signs | The sign itself, such as `[` or `;`, or its name: `Minus`, `Equals`, `LeftBracket`, `RightBracket`, `Semicolon`, `Apostrophe`, `Comma`, `Period`, `Slash`, `Backslash`, `Backtick`, `Hash` (`#` has to be written as `Hash`) |
  | Others | `Space`, `Enter`, `Tab`, `Backspace`, `Escape`, `CapsLock`, `NumLock`, `ScrollLock`, `Pause`, `Menu` |
  | No key | `None` |

  Capitals and spaces don't matter (`page up` is fine). Mouse buttons, `Shift`, `Ctrl`, `Alt` and combinations with them don't work. If a name isn't known, that Reaper gets the key it started with (`F8`, `F3` or `F1`), and `ReaperVI.log` says so. A file from an older version, with codes such as `0x77`, is changed over by itself.
- **The VISE Plugins menu:** pause the game, open **VISE Plugins** and pick **ReaperVI** (VISE v0.9.8 or newer). It works with the keyboard, the mouse and a controller.

  | Part of the page | What it has |
  |---|---|
  | Reapers | Sovereign, Harbinger and the Destroyer: call one, or send it away, make it fire or sound its horn. The Destroyer also has its charged shot. |
  | Invasions | Start or end one, turn the random ones on or off, the shortest and longest gap between two, how long they last, and the most Reapers at once |
  | Settings | Whether they fire, the time between shots, the storm, smashing and avoiding buildings, crushing what they step on, whether they can be hurt and how tough they are, solid bodies, the status banner and the volume |

  What you ask for happens when you close the menu, because the game is paused until then. The settings are kept in `ReaperVI.ini` when you leave the page.
- **VISE menu** (Insert): start or end an invasion, turn the random ones on or off, and set how often they come, how long they last and how many Reapers there are at most. For each Reaper: spawn (patrol or static), send away, fire a beam, sound the horn. The Destroyer also has a button for its charged shot.
- **`plugins/ReaperVI.ini`** is created on first launch. Its keys:

| Key | What it sets |
|---|---|
| `hotkey_sovereign`, `hotkey_harbinger`, `hotkey_destroyer` | The keys that call and send away Sovereign (`F8`), Harbinger (`F3`) and the Destroyer (`F1`), by name (see above) |
| `invasions` | Invasions start by themselves in free roam (on) |
| `invasion_gap_min`, `invasion_gap_max` | Minutes of free roam between two (20 to 45) |
| `invasion_length` | Minutes from the last landing until they leave (6) |
| `invasion_most` | The most Reapers out at once in one, your own included (5, up to 8) |
| `patrol_radius_m`, `patrol_speed_mps`, `follow_player_district` | Where and how fast it roams |
| `beam_enabled`, `beam_interval_s`, `target_player` | Firing |
| `beam_3d`, `beam_2d_glow` | Self-lit rods, and the glow drawn around them |
| `solid_body` | Solid body parts (read when it spawns) |
| `buildings` | Steering round tall buildings, feet on lower roofs, building impacts |
| `crush` | Vehicles and people under their feet are crushed (on) |
| `fight` | They can be hurt: a Destroyer destroyed, the other two driven off (on) |
| `reaper_toughness` | How much they can take (1; 0.5 is half as much, 2 twice). Counts from the next one that comes |
| `news_helicopters` | How many news helicopters come to film them (2; 0 for none, 3 at most) |
| `military_aircraft` | How many military aircraft attack them at once in fights and invasions (4; 0 for none, 6 at most) |
| `storm_weather` | Storm and lightning as it arrives |
| `storm_rain_fog_keep`, `storm_aerosol_max`, `storm_fog_density` | How much rain fog is kept (0.15), the most far haze (1.0) and the most fog (0.0006) while the storm is in |
| `storm_clear_s` | How long the storm takes to clear once they have landed (120 s; 0 for at once) |
| `spawn_dist_max_m` | The furthest a hotkey-spawned Reaper lands from you (1,100 m; 0 for no limit) |
| `cloud_lift`, `cloud_lift_margin_m` | Raise the cloud layer above the tallest Reaper out (on), and by how much (300 m) |
| `audio_volume` | Volume of all its sounds |
| `show_blip`, `show_hud` | Map blip and on-screen info |
| `hover_clearance_m` | Static-preview height |
| `attach_parts` | Attach the pieces that share a bone to one of them, so far fewer are moved each frame (on; read when it spawns) |
| `perf_log` | Logs where the plugin's time goes every 10 s, and checks each Reaper's parts once, for testing (off; read at start-up) |

Logs go to `plugins/ReaperVI.log` and `vise.log`. What changed in each version is in [`CHANGELOG.md`](CHANGELOG.md). The full development history, with offsets, hashes and fixes, is in [`MODLOG.md`](MODLOG.md).

## Known issue

**Coloured streaks in the sky.** On the author's PC, damage to one particular customised car set off a drawing fault: tall yellow, blue or black shapes that flash up for a frame or two until the game is restarted. It happens without ReaperVI as well, but a beam can do the damage. An uncustomised car of the same model didn't cause it. If you see it, restart the game and keep that car away from the Reapers. The tests are in [`MODLOG.md`](MODLOG.md).

## Uninstall
```powershell
python setup_reaper.py --uninstall
```
It removes:
- `plugins/ReaperVI.asi`, `ReaperVI.ini`, `ReaperVI.log` and `ReaperVI_assets/` (props, animation banks and shapes)
- `mods/textures/reaper_vi/`
- `scripts/reaper_vi_audio.luau` and `scripts/reaper_vi_audio/`

## Credits and disclosure
- Built on [VISE](https://github.com/letilav0/VISE) (prop and texture streaming, `vise-textures.asi`, Luau, XAudio2 audio) and [OpenRAGE](https://github.com/Two-Play/openrage). Assets are extracted with [UE Viewer](https://www.gildor.org/en/projects/umodel) and [vgmstream](https://github.com/vgmstream/vgmstream).
- *Mass Effect*, Sovereign, Harbinger and the Reaper destroyer are trademarks of Electronic Arts / BioWare. *Grand Theft Auto VI* is a trademark of Rockstar Games.
  - No proprietary game assets are distributed in this repository.
  - Files the setup script builds come from your own game installs. Don't redistribute them.
- Developed with AI coding assistance (Antigravity / universal-modder, Claude Code).

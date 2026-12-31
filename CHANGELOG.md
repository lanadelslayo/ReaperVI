# Changelog

Every version of ReaperVI, newest first. v0.8.0, v0.9.0, v0.9.1, v0.10.0, v0.11.0, v0.11.1, v0.11.2, v0.12.0, v0.13.0, v0.14.0 and v0.14.1 were published as [releases](https://github.com/lanadelslayo/ReaperVI/releases); the other versions are commits in this repository. The full development history, with causes, offsets and test results, is in [`MODLOG.md`](MODLOG.md).

## v0.14.1 (2026-12-31)

Only `ReaperVI.asi` is new, so from v0.14.0 you can just replace that file.

### Fixed
- **No military aircraft or news helicopters came when another mod had hooked the game's code for removing vehicles**, as VISF does. If they really can't come, the pause menu now says why.

## v0.14.0 (2026-12-31)

Run the setup again for this one: there are new models and sounds as well as `ReaperVI.asi`.

### Added
- **Crews.** Two people sit in every helicopter and a pilot in every jet, and they can be seen from close by.
- **Searchlights.** From dusk to dawn the helicopters of the news and of the military light up the Reaper they are there for.
- **A boom for every missile that hits**, heard from kilometres away, and the roar of a jet that passes near you.

### Changed
- The military's missiles go off in much bigger fireballs. On Sovereign and Harbinger they grow with your distance, so they can be seen from where those are fought.
- The jets are louder.

### Fixed
- Some of the military's missiles went through the hull and were then counted as rockets of yours, with your damage.

## v0.13.0 (2026-12-30)

Run the setup again for this one: there are new models, textures and sounds as well as `ReaperVI.asi`.

### Added
- **The military joins in** (`src/military.rs`). About 20 seconds after a fight or an invasion has begun, fighter jets and an armed helicopter come and fire missiles at the Reapers' hull and legs. The jets roll over, dive at a Reaper, fire the missiles under their wings and pull up; the helicopter carries rocket pods. The jets' missiles are the game's own: the pilot fires them, and the mod steers them to their spot. The helicopter's rockets are the mod's, with the game's flame and smoke. The sounds of the jet and the helicopter are the game's too; the setup takes them from your copy of the game. They wear one down to a third of its health at the most; finishing it is up to you. The health bar has a mark there while they are about.
- **Reapers fire at those aircraft**, about one shot in three, and about half of those bring one down. Its port is open while it does.
- **Pause menu:** MILITARY, with "Military support" (send them away, bring them in) and "Aircraft" (none to 6). Also `military_aircraft` in the ini.

### Changed
- A beam at something in the air goes on into the sky or down to the ground. It used to stop in mid-air with a blast.
- An aircraft that is shot down falls burning, with black smoke, and burns on the ground for a while. That goes for the news helicopters too.

### Known issue
- Damage to a customised car can set off coloured streaks in the sky, with or without ReaperVI. Restarting the game clears them. See the README.

## v0.12.0 (2026-12-27)

Run the setup again for this one: the beams' models and their texture are new as well as `ReaperVI.asi`.

### Changed
- **The beams are Mass Effect 3's in size and speed.** Measured in the race to the Conduit in London: a bright body 1.6 m across, running over the ground at 7.4 to 10.7 m/s. Sovereign's and Harbinger's were 8.75 m wide and swept at 57 m/s. The Destroyer's grows from 1.1 m to 1.6 m, and its charged shot is twice as wide as that, like the beam that brings Shepard down.
- **They can be dodged** (`src/sweep.rs`). The sweep used to be centred on you in every frame, so it always went through you half way along, whatever you did. Now a beam comes down 9 to 14 m short of you, runs towards where you were going when it fired, passes up to 5 m to one side and is slow to follow a change of speed or direction.
- **Near misses hurt instead of killing** (`src/harm.rs`), on foot, on a bike or on a scooter. A close one knocks you over. The blasts along a beam, a leg going into a building and a car blowing up under a foot used to kill you many metres away. Now what a beam does to you goes by how near it came. The beam itself and a foot still kill.
- **Beams look right from close by.** They had dark edges, like a pipe, and threw a shadow. The edges now glow red, the glow keeps up when a beam passes near the camera, and the shadow is gone.

### Added
- The log says what the player died of.

## v0.11.2 (2026-12-26)

This one is about the setup. If ReaperVI is installed and working, you don't need it.

### Fixed
- **The setup works on PCs other than the one it was written on.** In step 5 the Destroyer's build looked for Sovereign's textures in a folder on the author's own drive (`G:\...\SovereignA_Body_Diff.png`) and stopped with `FileNotFoundError`. It did so in every release since v0.8.0. All the fixed paths are gone from the tools, and a test keeps them out.
- **UE Viewer (`umodel`) no longer ends in a 404.** Its site only gives the file to visitors of its own page, and its author asks people to link to that page. The setup now opens the page for you, and picks up `umodel_win32.zip` from your Downloads folder.
- **Folder names in other alphabets.** UE Viewer can't write to a folder such as `Моды` on a Windows set to English, and says nothing about it, so the setup stopped later with files missing. It now uses Windows' short name for such a folder, or tells you to move it on a drive without those. The plugin could also stop the game while loading, in rare cases, when the launcher's path had letters such as `ü`.
- **The setup uses the versions of VISE's scripts and OpenRAGE it was tested with.** It took whatever was newest on the day, so a change there could have stopped it.
- **Windows on another drive than `C:`.** The setup asks Windows where its program folders are when it looks for the Visual Studio build tools.
- In the setup app, a whole drive (`D:\`) can be given as a folder.

Thanks to the player who tracked both down and reported them.

## v0.11.1 (2026-12-25)

Only the plugin changed. If you have v0.10.0 or v0.11.0, replacing `ReaperVI.asi` is enough.

### Changed
- **The hotkeys go by name in `ReaperVI.ini`** (`src/keys.rs`): `hotkey_sovereign = F8`, `hotkey_harbinger = F3`, `hotkey_destroyer = F1`, where it used to be `hotkey_vk = 0x77` and the like. Write the name of any other key instead, or `None` for no key. The README lists them all. A file from an older version is changed over by itself and keeps its keys. The keys they start with are the same.

## v0.11.0 (2026-12-25)

Only the plugin changed. If you have v0.10.0, replacing `ReaperVI.asi` is enough.

### Added
- **News helicopters** (`src/news.rs`, `src/flight.rs`). Half a minute after a Reaper has landed a helicopter comes in from over a kilometre away and films it from a safe distance, on your side of it, and a rival channel's follows. They keep clear of every Reaper and fly over what stands in their way. They can be shot down, and after a minute and a half another one comes. When the Reapers go, so do they. `news_helicopters` in `ReaperVI.ini`, and both menus, set how many there may be (2; 0 for none, 3 at most).

## v0.10.0 (2026-12-25)

Run the setup again for this one: the textures, two animation banks and eight sounds are new.

### Added
- **You can fight them** (`src/fight.rs`, `src/reaper/hurt.rs`). Rockets, grenades, sticky bombs and the like hurt them wherever they go off on the hull. The weak point is where the beam comes from, while it charges or fires: a rocket there counts five times as much, and bullets count too.
  - **A Destroyer can be destroyed.** It flinches, staggers, goes down with its firing chamber hanging open, gets up again, and dies, all with Mass Effect 3's animations from the end of Rannoch. The wreck burns for 75 seconds and fades away.
  - **Sovereign and Harbinger can be driven off.** A hit in an open port silences it for a while, and once they have had enough they sound the horn and leave.
  - Shoot at one from nearby and it stays there and faces you until you leave its zone. Rockets fly for up to 14 seconds instead of 5 while a Reaper is out, so they reach it. Its health shows as soon as the fight starts.
  - A bar in the banner shows what is left of it. `fight` and `reaper_toughness` in `ReaperVI.ini`, and both menus, set it.
  - Seven new sounds go with it: Rannoch's Destroyer under the fleet's fire and getting up again, and London's last one going up.
- **They crush what they step on** (`src/crush.rs`). Vehicles under a foot that comes down blow up, and people under it die. So do those a leg swings into. It goes by the real shape of the claws, so you can stand between them. `crush` in `ReaperVI.ini`, and both menus, turn it off.
- **A real take-off for Sovereign and Harbinger.** They leave with Mass Effect 3's own animation from the invasion of Earth (`SOV_TakeOff`): a crouch, a spring off the feet, and the legs folding behind as it climbs away. It was made up before.
- **Mass Effect 1's effects go with it** (`src/takeoff.rs`), from Sovereign leaving Eden Prime: dust boiling up round the feet, lightning striking the hull and vapour from its flanks. If Mass Effect 1 Legendary Edition is installed beside ME3, the setup takes that scene's roar as well.
- **They fade into the haze as they leave.** The game draws nothing further off than 10 km, so a 2 km Reaper used to be cut off leg by leg, still large in the sky.

### Changed
- **Sharper textures for Sovereign and Harbinger.** The builder used to shrink Mass Effect 3's 4096×4096 sheets to 2048 (colour) and 1024 (surface detail). They are now used at full size.
- **The hotkeys send a Reaper away properly.** Pressed again, it takes off instead of vanishing. Press once more and it is gone at once.

### Fixed
- **Reapers are no longer black from far off** (`src/sheets.rs`). The game only loaded their textures within about 1.5 to 3 km, so one coming down was a flat black shape until it had landed. Now the small sizes of every texture are loaded from the start. VISE means to do this for added textures, but takes a change the launchers make for a different game version, and leaves it.
- **Beams don't go through other Reapers.** One picks another target if a Reaper stands in the way, and if one walks into a beam, the beam ends on its hull.
- **No more loose pieces of beam in the sky.** The spare ones were kept above the Reaper, and the game draws some of them though they are hidden. They are kept under the ground now.

## v0.9.1 (2026-12-24)

Only the setup and the README changed. If you have v0.9.0 and your Reapers aren't black, you don't need this one. The models are the same.

### Fixed
- **The setup replaces a broken link to the game's textures,** such as the one left after GTA VI was moved. It used to only warn, and the Reapers stayed black. It only takes away a link that leads to a missing or empty folder, never what is behind it.
- **The setup app says so when something needs doing.** Its closing message used to say "ReaperVI is installed" even when the textures couldn't be linked or a part of VISE was missing. That was only in its log.

### Changed
- The README says more about the ReaperVI page in the pause menu, and what to do about black Reapers.

## v0.9.0 (2026-12-24)

Coming from v0.8.0, run the setup again: the plugin and the models have to be of the same version. `ReaperVI.ini` is kept.

### Added
- **Invasions.** Now and then, in free roam, the Reapers come by themselves (`src/invasion.rs`).
  - A horn sounds far off and a storm gathers over 40 seconds. Then up to five Reapers come down round you, one after another, with several of one kind at once.
  - They stay for about 6 minutes, then take off one by one. If you travel on, others come down near you in place of those left behind.
  - Never in a mission: none starts until you have been in free roam for a minute, and one that is on ends when a mission or cutscene begins.
  - How many come depends on your frame rate and on what the game has room for. On the test PC, five at once (Sovereign, Harbinger and three Destroyers) was the most.
  - With several out, their horns take turns.
  - **They are on by default,** 20 to 45 minutes of free roam apart. The VISE menu can start or end one, change the settings, or turn them off. `ReaperVI.ini` has the same settings (`invasions`, `invasion_gap_min`, `invasion_gap_max`, `invasion_length`, `invasion_most`).
- **Reapers can take off.** At the end of an invasion each rises with its legs hanging, folds them, and flies out of sight. A Reaper that is leaving isn't solid, so it doesn't fling what it touches.
- **The Destroyer has its own sounds,** from its fights in Mass Effect 3.
  - From Rannoch: the roar it rises with (as it lands), its horns and calls while it hunts, its footfalls and servos, and its laser cover opening as it charges.
  - Its ordinary shot is Tuchanka's Destroyer laser. Its charged shot is Rannoch's laser, which Mass Effect 3 also gives Harbinger.
  - It used to borrow Sovereign's sounds.
- **Sovereign and Harbinger have their own sounds too,** from the capital ships of Mass Effect 3.
  - From the Earth prologue: the touchdown, footfalls, servos, nine voices for Sovereign, and Sovereign's laser.
  - From Thessia and London: ten more footfalls, Harbinger's servos, the ground tearing where a beam hits, and a Reaper taking off.
  - Their sounds now carry in proportion to their size. The distances were still those of a 320 m Reaper, so the servos of a 2,000 m one could not be heard from the ground.
  - Sovereign's old beam clip was almost silent for its first 4 seconds, and the beam burns for 4.8.
- To hear all the new sounds, run `setup_reaper.py` again: it extracts 70 more clips.
- **The Destroyer has two kinds of shot.**
  - Its ordinary shot is now fired on the move. It used to stop for every shot.
  - After every two or three of those it takes a charged shot. It stops, plants its feet and charges for 6 s. Its body draws back, then lunges forward as it fires, as in Mass Effect 3. The beam is 2.2 times as thick and lasts 5 s, with bigger blasts and a wider sweep.
  - The VISE menu has a "Charged Shot" button for it.
- **The Destroyer plans its steps** (`src/gait.rs`).
  - Each foot picks its next foothold as it lifts: a level spot on the street or on a roof, clear of towers and of its other feet, that the leg can reach. If straight ahead won't do, it tries 16 spots around it, or a shorter step.
  - A foot that is down stays exactly where it landed until it lifts again, on turns too.
  - The body rises, dips and leans with what its feet stand on, and slows down when a leg is near full stretch.
  - Footstep sounds, camera shake and the body's dip now come from real landings.
- **Sovereign and Harbinger plan their steps too.** They used to play Mass Effect 3's walk as it is, and their feet slid 4 to 18 m a step. Now one foot steps after another, each onto a spot it has picked, and none of them slides. The hull lowers itself in good time for legs near full stretch, and walks at an even pace.
- **The Destroyer's feet grip.** The claws on each foot stand spread on the ground, close as the foot lifts, and open again just before it lands, as in Mass Effect 3. The dew claws and hydraulic pistons move too.
- **Sovereign and Harbinger move more of their bodies.** The spire, shoulders, hips and upper claws were frozen to the hull. They now follow BioWare's animations.
- **Room for several Reapers** (`src/pools.rs`). GTA VI keeps script-made objects in lists of a fixed size and crashes when one is full. With their new moving parts, all three Reapers together need more than the first list holds. The plugin asks for bigger lists in memory while the game starts, then puts the game's code back. No game files are changed.

  | List | GTA VI | With ReaperVI |
  |---|---|---|
  | Script-made objects (`CScriptEntityExtension`) | 400 | 4,000 |
  | `0x3EEA2DA9` | 500 | 4,000 |
  | `0x89F23F04` | 2,000 | 6,000 |

- **A ReaperVI page in the pause menu,** under VISE Plugins. It calls Reapers and sends them away, starts and ends invasions, and has the main settings. It takes VISE v0.9.8 or newer.
- **The setup works with any launcher.** It looks for the folder that has VISE in it instead of one called `vodka-win64`, wherever that is. With several, it takes the one played with last and names the others.
  - It tells whether the game is running by the files that are in use, whatever the launcher's program is called.
  - If VISE couldn't find the game's textures from that folder, which leaves the Reapers black, it links them.
  - `--runner-dir` is the new name of `--vodka-dir`, which still works.
- Each hotkey now sends away every Reaper of its class that is out.
- A Reaper is refused, with a message on screen, if the game has no room left for all of its parts.
- `ReaperVI.ini`: `attach_parts` (on) and `perf_log` (off, for testing). See the README.

### Fixed
- **Reapers no longer walk through each other** when their paths cross, as Destroyers did in invasions. Each now looks ahead along its own path and everyone else's (`src/traffic.rs`). It walks round, turns on short strides where there is little room, or waits for the other to pass. They used to turn only when nearly touching, and a tower in the way made them forget the other Reaper. (Tested in simulation, not in game yet.)
- **A crash after many shots.** The beams started small script fires that the game never let go of, until a list of its own was full. The v0.8.0 release has this fault too. The beams' blasts no longer start those fires, and the log warns if one of these lists fills up.
- **A freeze of about 0.3 s the first time a Reaper was called.** The models are now registered a few at a time.
- **Slow frames while a Reaper was being built:** about 2 ms a frame, was about 15 ms.
- **Feet standing in the air** over open water, at the water's edge and beside tall buildings. Away from the player the game has no solid ground to test, and the mod took a building's roof for the street. It now tells the two apart, and feet go down to the seabed.
- **Sovereign's and Harbinger's feet sinking into roofs over 94 m high.** They reach every roof they are meant to step on (up to 112 m).
- **The Destroyer's claws coming up to 3 m off their spots** on steep or uneven ground, and a foot being pushed off its spot as the body passed low over it.
- **The Destroyer landing up to 1.8 km away** when it was called with Sovereign or Harbinger standing near you.
- **With three Reapers out, each one ignored one of the others** when it landed or steered clear.
- **A beam's glow starting late, or missing, near a leg.** What hides it is now judged by the legs' real shapes, not by the boxes round them. The setup builds these from your ME3 files (`reaper_*_shape.bin`).
- **A beam's glow showing over distant buildings** it passes behind.
- **The beams' glow and the banners blinking out for single frames.** The overlay drew nothing whenever the plugin was busy at that moment: with three Reapers out, in 3 of 12 test pictures.
- **Sovereign's and Harbinger's back thighs poking through their shins** when the knee bent far.
- **The Destroyer's face and neck cables**, which were drawn inside out.
- Planted feet no longer twitch slightly.
- **The Destroyer's longest shots.** Its beam ran out at 280 m, but it can fire at things up to 360 m away. (Found in the code; no shot that long has been seen in game.)

### Changed
- **The Destroyer walks about a fifth quicker.** (Not tested in game yet.)
- **Collision fits the hull much more closely.** Each part has up to 72 boxes instead of 16, placed where they cut away the most empty air. The worst overhang on the Destroyer's shell went from 15 m to 6.4 m. The parts have to be built again (`setup_reaper.py`).
- **The Destroyer lands on its feet.** It used to level out and skim for about 3 seconds before they touched. It now sinks onto its hind feet at full stretch, and they meet the ground at touchdown. The whole way in is faster too.
- **The Destroyer looks for a clear way in.** It tries several landing spots, headings and steeper approaches, and takes the one with the fewest buildings in its way. It used to fly through them.
- **Legs keep clear of each other as they walk.** Hind feet no longer reach past the front ones, for all three Reapers.
- **Feet stand on bridges.** A narrow bridge over water was taken for nothing, so a foot went through it. Feet now avoid bridges where they can and stand on the deck where they can't, and the big two shift their landing to miss them.
- **Sovereign's and Harbinger's claws rest on what they stand on.** As the leg leaned, the claw's point sank up to 13 m, through bridges and roofs. It now stays within about 1 m, and the foot stands on what is under most of the claw. They also land and step where the ground is level under the whole claw when they can, so a leg seldom goes through a raised road.
- **Reapers no longer come together piece by piece in the sky.** Their parts now wait far under the ground until all of them are there.
- Beams land in a soft red glow, sized to the beam, instead of a white ball. On the sea it sits on the water, not on the seabed.
- Pieces on the same bone are attached to each other, so far fewer are moved each frame.
- The checks for ground, walls and towers are shared between the Reapers that are out.
- More parts per Reaper:

  | | Entities before | Entities now | Models before | Models now |
  |---|---|---|---|---|
  | Sovereign | 107 | 117 | 75 | 85 |
  | Harbinger | 124 | 141 | 75 | 92 |
  | Destroyer | 76 | 154 | 63 | 123 |

- Parts are only moved when it would show from where the camera is.
- With all three walking and firing, the plugin takes about 3 ms a frame (RTX 3080 test PC). It was 4 to 5 ms in v0.8.0, with far fewer moving parts.

### Known issues
- The newest part of Sovereign's and Harbinger's landing and steps, looking for ground that is level under the whole claw, has been tested over a copy of the city's heights, but has had little time in game.
- The Destroyer's back leg may brush a front one as it steps straight off a sheer 33 m wall.
- One crash seen on v0.8.0 with three Reapers out is not explained. It came from a different full list and hasn't come back.
- Now and then the game holds the plugin up for 2 to 7 ms in a single frame.
- Far from you, a foot at the very edge of a roof can stand on the street inside the building, because the game only gives rough heights there.

## v0.8.0 (2026-12-23)

The first published release: code only, with a setup app.

### Added
- **`ReaperVI Setup.exe`**, a Windows app that installs and uninstalls the mod. It finds the game folders and shows its progress.
- **A prebuilt `ReaperVI.asi`.** Setup at the default sizes no longer needs Rust or Visual Studio.
- `setup_reaper.py`: `--detect` and `--build-from-source`.

### Changed
- The Reapers' animations are built on your PC and read when the plugin loads. They are no longer compiled into the plugin, so it carries no game content.
- If the animations are missing, the plugin says so in its log and doesn't spawn a Reaper.

## v0.7.0 (2026-12-23)

### Added
- **The clouds stay above the Reapers.** The game's cloud layer used to hide the upper body of a 2 km Reaper (`cloud_lift`, `cloud_lift_margin_m`).

### Changed
- **Sovereign and Harbinger are 2,000 m tall by default**, their canon size.
- If Kerosene or another trainer changes the weather during the storm, ReaperVI stops managing the weather.

## v0.6.0 (2026-12-22)

### Added
- **Canon-size (2 km) builds.** All the pieces of a Reaper now appear at once.
- **A storm that clears naturally**, over about two minutes, into the weather you had before. It used to snap back.
- The storm's rain fog and haze are held down while a Reaper lands, so you can see it from further away.
- `ReaperVI.ini`: `storm_clear_s`, `storm_rain_fog_keep`, `storm_aerosol_max`, `storm_fog_density` and `spawn_dist_max_m`.

### Changed
- **Sovereign fires from the round ports on its projector arms**, with new firing angles that keep the beams off its legs.
- A Reaper called with a hotkey lands at most 1,100 m away where it can. A second one takes the nearest clear spot.

## v0.5.0 (2026-12-22)

Includes v0.4.0, which was never pushed by itself.

### Added
- **The Destroyer** (`F1`, 160 m), from Mass Effect 3's own model, textures and animations.
  - It glides in folded up, unfolds late and lands on its hind feet first.
  - Its armoured face plates open to bare one projector. It stops, charges for 3 s and fires.
  - The claws under its head move.
  - Its planted feet stay pinned to the ground, and it turns with its legs.
- **Solid bodies.** Vehicles, aircraft, people and bullets hit the Reapers.
- **Buildings.** The Reapers walk round towers and stand on low roofs. A leg that goes into a building sets off a blast.
- **Beams in the style of Mass Effect 3**: its beam texture, glow and charge-up crackle, and a flare at Harbinger's guns.

### Removed
- The glowing balls that showed at the guns all the time.

## v0.3.0 (2026-12-21)

### Added
- **Harbinger** (`F3`, 960 m in this version), with four legs, three beams from its front plate, six glowing amber eyes with lens streaks, and its own sounds.
- Sovereign and Harbinger can be out together. They steer around each other.

## v0.2.0 (2026-12-20)

### Added
- **Mass Effect 3's Reaper horns**: one while landing, and seven others at random while it hunts.
- **Projector arms that aim** at the target. Each one has its own target and timing.
- **Hunting.** Sovereign goes after you, vehicles and people instead of patrolling a set area.

### Changed
- Sovereign is 640 m tall, up from 320 m.
- The beams light themselves, so the weather no longer turns them brown. They are also thinner and darker.
- The beams no longer fire through Sovereign's own legs.
- The setup script rebuilds the whole mod from your own games.

### Fixed
- Beams that vanished when both ends were off the screen.

## v0.1.1 (2026-12-20)

### Added
- `setup_reaper.py`, which extracts, converts, builds and installs the mod in one go.

## v0.1.0 (2026-12-19)

The first version: a 320 m Sovereign (`F8`) that comes down out of the clouds in a storm.

### Added
- Mass Effect 3's own model, 2K textures and walk animations.
- Feet that follow the ground.
- Two beams that set off explosions and fires.
- Positional sound.
- Nothing in the base game is replaced: the models and textures load as add-ons.

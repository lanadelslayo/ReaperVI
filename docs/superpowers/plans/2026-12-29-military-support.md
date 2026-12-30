# Military Support Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** US Air Force jets and helicopters come by themselves in fights and invasions, wear a Reaper down to a third of its health with missiles, draw its fire, and can be sent away or brought back in the pause menu.

**Architecture:** The mod flies the aircraft itself, as it does the news helicopters. What both share (making, seating a pilot, losing, crashing, taking away) moves from `news.rs` into `craft.rs`. Pure sums (`jet.rs`, `missile.rs`, the muster in `military.rs`, the health limit, the shot at an aircraft) are kept apart from the calls into the game, so they can be tested without it.

**Tech Stack:** Rust (msvc, `cdylib`), VISE plugin ABI 1.2 to 1.10, GTA VI natives. No new crates.

**Spec:** `docs/superpowers/specs/2026-12-29-military-and-strikes-design.md`, stage 1 only.

## Global Constraints

- GTA VI 1.0.2.1, offline story mode, any VISE launcher. No fixed folders.
- Nothing from Mass Effect or Rockstar in the repository. A model hash of the game's own is fine, as in `news.rs`.
- No disk or log work on the game thread beyond `log::info`, no `VirtualQuery` on game memory, 0 warnings.
- Military hits never count as port hits, never start a fight with the player, never take a Reaper to a third or below.
- No missile is aimed within 60 m of the player. The beams' speed and accuracy against the player stay as they are.
- If `clear::works()` is false, no aircraft come.
- Commit only when the user asks. Before each task: copy the files it changes to `backup/military-20261229/<task>/`.
- Checks: `cargo test --release --offline` and `cargo build --release --offline` in `G:\Game Modding\ReaperVI`.

## Review Focus

1. The player leaves in the middle of a fight, or a mission starts while an aircraft is being made: it must be taken away and not hang in the sky. Task 2.
2. A Reaper takes off, dies or is sent away with missiles on their way to it: they must end quietly, not hit where it was. Task 4.
3. `They can be hurt`, `Aircraft` or `Reapers fire` is changed in the menu while aircraft are out. Task 5.
4. The player stands under the Reaper, or flies among the aircraft: no missile near them, and no shot aimed at the player's own aircraft as if it were the military's. Tasks 3 and 6.
5. All aircraft are shot down at once, or the game can't make one: the others still come, and nothing is asked for every frame. Tasks 2 and 5.

---

### Task 1: What it should look and sound like (throwaway, in game)

**Files:** scripts in the session's scratch folder only. Nothing in the repository.

**Produces:** four answers written into the table at the end of this file, used by Tasks 4 and 7: the smoke effect and its size, the missile's model hash (or none), whether a jet needs a sound of ours, whether there are wanted stars away from the airfield.

- [x] **Step 1:** Back up the saves and settings as for the test this morning (`_backups/saves-20261229-military-build/`), start the game, and go to open ground away from the airfield.
- [x] **Step 2: Smoke.** Move `ent_core_amb` / `ent_amb_smoke_factory_stack_thick_lrg` along a missile's path at 300 m/s, and in a second run set off one-shot puffs every 12 m. Film both from the side at 400 m. Pass: an unbroken trail that stays at least 2 s.
- [x] **Step 3: Missile.** Ask `IS_MODEL_VALID` for the model that the LAZER's own missile has in the game's weapon data (`0x750A50D2`). Pass: an object with it can be made and moved.
- [x] **Step 4: Sound.** Fly the LAZER past the player at 150 m and record with audio. Pass: an engine can be heard in the recording.
- [x] **Step 5: Stars.** Have a Destroyer's beam destroy a Valkyrie 60 m from the player. Read `GET_PLAYER_WANTED_LEVEL` for 30 s. Pass: 0.
- [x] **Step 6:** Close the game, restore the saves and settings, compare them with the backup, and fill in the table.

### Task 2: One place for aircraft the mod flies

**Files:**
- Create: `src/craft.rs`
- Modify: `src/news.rs` (loses `Late`, `Wreck`, `take`, `find`, `make`, `still_coming`, `lands`, `crash`), `src/flight.rs` (`Fall`), `src/clear.rs` (the warning names all aircraft), `src/lib.rs`

**Interfaces:**
- Produces:
```rust
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lies { pub at: V3, pub vel: V3, pub pitch: f32, pub roll: f32, pub yaw: f32 }   // flight.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Heli, Jet }                                                               // flight.rs
impl Fall { pub fn from(l: &Lies, kind: Kind, left: bool) -> Fall; pub fn lies(&self) -> Lies }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now { Coming, Flies, Falls, Gone(Why) }                                          // craft.rs
pub enum Why { NotMade, NotWanted, ShotDown, TakenByTheGame }
impl Craft {
    pub fn new(who: String, model: u64, kind: Kind) -> Craft;
    pub fn handle(&self) -> Entity;                     // [0, 0] while it is being made
    pub fn tick(&mut self, host: HostPtr, dt: f32, lies: &Lies, wanted: bool, player: V3) -> Now;
    pub fn shoot_down(&mut self, host: HostPtr);        // a beam met it: next tick it falls
    pub fn away(&mut self, host: HostPtr);              // at once, or as soon as the game has made it
}
pub fn tidy(host: HostPtr, dt: f32, player: V3);        // once a frame: late ones and wrecks
pub fn clear_wrecks(host: HostPtr);
```

- [x] **Step 1: Failing test** in `flight.rs`: `a_jet_falls_on_ahead`: `Fall::from` a jet at 170 m/s, 400 m up, reaches the ground in 6 to 14 s, more than 500 m ahead, nose down (`pitch < -0.4`), and `lies().at` never jumps more than 8 m in a step of 1/30 s. Keep `one_shot_down_comes_down_spinning` for `Kind::Heli` with its numbers unchanged.
- [x] **Step 2:** `cargo test --release --offline fall` fails to compile.
- [x] **Step 3:** Add `Lies`, `Kind` and the new `Fall`. A helicopter falls exactly as before.
- [x] **Step 4:** Move the shared parts into `craft.rs` with the constants they have now (`PATIENCE_S`, `ASK_S`, `SEEN_M`, `WRECK_S`, `WRECK_M`, `BLAST`). `news.rs` keeps who comes, when and what it films. Its log lines stay as they are, but for the one when the game has none to give.
- [x] **Step 5:** All tests pass, 0 warnings. `grep -c "news: helicopter" src/news.rs src/craft.rs` still covers: sets off, in the air, leaves, goes on to, shot down, hits the ground, gone.

### Task 3: Where a missile may hit

**Files:** Modify `src/shape.rs` (and its tests).

**Interfaces:**
- Produces:
```rust
#[derive(Clone, Copy, Debug)]
pub struct Mark { pub id: usize, /* the pose bone and the point in its frame */ }
/// A spot on Reaper `id` that can be seen from `from`, `clear` of these balls. `None` if 40 tries find none.
pub fn mark(id: usize, from: V3, clear: &[(V3, f32)], rand: &mut dyn FnMut() -> f32) -> Option<Mark>;
/// Where that spot is now. `None` once the Reaper is gone.
pub fn whereis(m: &Mark) -> Option<V3>;
```

- [x] **Step 1: Failing tests** on a placed test shape (a box as in the tests there now): `a_mark_is_on_the_side_that_is_seen` (100 marks from one side: each within 0.1 m of the surface, each in sight from `from`), `a_mark_keeps_clear` (none inside the given balls), `a_mark_moves_with_it` (place it 50 m on and turned by 1 rad: the mark is still on it), `no_mark_on_one_that_is_gone` (`remove`, then both give `None`).
- [x] **Step 2:** They fail. **Step 3:** Implement: a random triangle, its middle, turned to the world; keep it if it is clear and nothing of the Reaper is in between up to 2 m before it. **Step 4:** They pass.

### Task 4: The sums: jets, missiles, damage

**Files:**
- Create: `src/jet.rs`, `src/missile.rs`
- Modify: `src/fight.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `flight::{Lies, Subject}`, `shape::Mark`.
- Produces:
```rust
pub struct Jet { pub lies: Lies, /* the leg it is on */ }                                  // jet.rs
pub enum Leg { In, Away, Back }
impl Jet {
    pub fn towards(at: V3, sub: &Subject) -> Jet;
    /// True in the moment it fires. `leave`: it flies straight on and out.
    pub fn fly(&mut self, dt: f32, sub: &Subject, all: &[Subject], leave: bool, top: &mut dyn FnMut(f32, f32) -> f32) -> bool;
}
pub struct Flown { pub at: V3, pub vel: V3, t: f32 }                                       // missile.rs
impl Flown {
    pub fn from(l: &Lies, side: f32) -> Flown;                 // from under a wing: -1 left, 1 right
    pub fn step(&mut self, dt: f32, to: V3) -> bool;           // true: it is there
}
impl Health { pub fn take_help(&mut self, force: f32) -> Blow }                            // fight.rs
```
- Values: jets 170 m/s, bank at most 1.25 rad, at least 60 m over what stands below. They fire 1,500 m from the big two and 700 m from a Destroyer, break away at 1.25 times `Subject::clear_m()` (at least 300 m), and turn back 2,300 m out. Missiles start at the jet's speed, reach 340 m/s in 1 s, and give up after 12 s.

- [x] **Step 1: Failing tests.**
  - `jet.rs`: `it_comes_back_and_fires_again` (four minutes against each size: a run every 20 to 45 s), `it_keeps_clear` (never nearer than `clear_m()` to any of two Reapers, nor lower than 40 m over the test town in `flight.rs`), `it_flies_like_a_jet` (speed within 10% of 170 m/s, bank never over 1.25, no turn of nose, bank or heading faster than 1.6 rad/s), `it_leaves` (over 3,000 m away within 25 s).
  - `missile.rs`: `it_gets_there` (from 1,500 m to a spot that moves at 6 m/s: within 8 s, last step ends on it), `it_never_jumps` (no more than 12 m in 1/30 s), `it_gives_up` (a spot that runs away at 400 m/s: over at 12 s without having hit).
  - `fight.rs`: `help_stops_at_a_third` (200 times `take_help(20.0)` on 500: `share() > DOWN_AT`, exactly one `Stagger`, never `Down` or `Dead`; then `take(1.0, Spot::Open, false)` gives `Down`), and `help_after_that_does_nothing` (at a quarter, `take_help` leaves `share()` as it is).
- [x] **Step 2:** They fail. **Step 3:** Implement. A jet steers by turning its velocity towards where it wants to go, no faster than the bank allows (`g * tan(bank) / speed`), and leans in proportion. **Step 4:** They pass.

### Task 4b: What the setup makes (added after Task 1)

**Files:**
- Create: `tools/build_military.py` (props, textures, sounds; needs nothing from Mass Effect), `src/trail.rs`
- Modify: `tools/build_reaper_props.py` (`--class military`), `setup_reaper.py` (builds, counts and installs them), `scripts/reaper_vi_audio.luau` (named sounds that move), `src/model.rs` (`all_models`)

**Interfaces:**
- Produces: models `reaper_mil_missile` and `reaper_mil_smoke` (60 m along +Y, centred), textures `mil_missile` and `mil_smoke`, sounds `mil_jet.wav` and `mil_launch.wav`; audio commands `{"cmd":"play",...,"key":"<name>"}`, `{"cmd":"move","key":"<name>","x":..,"y":..,"z":..}` and `{"cmd":"stop","key":"<name>"}`.
```rust
// trail.rs
pub struct Trails { /* a pool of 8 missiles and 48 pieces of smoke */ }
impl Trails {
    pub fn ready(&mut self, host: HostPtr, dt: f32);               // makes them, one a frame, as long as there is room
    pub fn missile(&mut self, host: HostPtr, id: u32, at: V3, vel: V3);
    pub fn over(&mut self, id: u32);
    pub fn tick(&mut self, host: HostPtr, dt: f32);                 // the smoke fades
    pub fn clear(&mut self, host: HostPtr);
}
```

- [x] **Step 1: Failing tests:** `trail.rs` `the_smoke_reaches_the_missile` (at 340 m/s and 30 frames a second there is never a gap of more than 1 m along the path from 60 m behind the launch to the missile) and `it_fades` (a piece is gone 4 s after it was laid; opacity only falls). `lib.rs`: the new files are in the list that is checked for fixed folders.
- [x] **Step 2:** Implement, build the props and sounds, and send the sounds to the user, who judges them by ear.
- [x] **Step 3:** All tests pass, 0 warnings; `python setup_reaper.py --dry-run` counts them.

### Task 5: The military

**Files:**
- Create: `src/military.rs`
- Modify: `src/config.rs`, `src/pause_page.rs`, `src/reaper.rs` (`on_tick`, `shutdown`, `Shown`), `src/reaper/hurt.rs`, `src/ui.rs`, `src/lib.rs`, `src/flight.rs` (`attack_from`)

**Interfaces:**
- Consumes: everything above.
- Produces:
```rust
pub const MOST: usize = 6;
pub struct Foe { pub id: usize, pub tag: &'static str, pub sub: Subject, pub fought: bool, pub invader: bool, pub force: f32, pub ports: Vec<V3>, pub weak_r: f32 }
pub struct Hit { pub id: usize, pub at: V3, pub force: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Support { #[default] Nobody, Coming, Here, SentAway }
pub fn tick(host: HostPtr, dt: f32, foes: &[Foe], player: V3, most: usize, away: bool) -> Vec<Hit>;
pub fn ask(bring: bool);
pub fn in_the_air() -> Vec<(Entity, Lies)>;
pub fn struck(e: Entity);
pub fn shutdown(host: HostPtr);
pub fn attack_from(sub: &Subject, side: [f32; 2], nth: usize, t: f32) -> V3;                // flight.rs, for helicopters
// reaper/hurt.rs
pub(super) fn take_help(&mut self, at: V3, force: f32, ped_pos: V3, cfg: &Config);
```
- Values: they set off 20 s after a fight or an invasion began, one every 4 s. Another comes 60 s after one was lost, 30 s after one couldn't be made. A lone Destroyer gets half of `most`, rounded up. Places 0, 1, 3, 4 are jets, places 2 and 5 helicopters; for a lone Destroyer place 1 is the helicopter. Models: LAZER `0x6C0088BE0B1440A1`, Valkyrie `0x8BE72B3190F3264E`. A helicopter fires two missiles every 20 s.
- `force` of one missile: 0.45% of the class's health for the big two, 0.8% for a Destroyer (18 and 10 missiles a minute from a full flight, so 8% a minute).
- Setting: `military_aircraft`, 0 to 6, 4 by default.

- [x] **Step 1: Failing tests** for the muster, a plain struct without the game: `they_come_by_themselves` (fight begins: 0 wanted for 20 s, then 2 for a Destroyer and 4 for Sovereign), `nobody_comes_for_one_left_alone`, `sent_away_until_the_next_fight` (sent away: 0 for the rest of it, also when a second Reaper of the same invasion is fought; the next fight brings them), `brought_in_unasked` (`bring` with a Reaper nobody fights: they come without the 20 s; it ends when that Reaper leaves), `none_means_none` (`most` 0 while they are here: 0 at once).
- [x] **Step 2: Failing tests** elsewhere: `config.rs` reads, clamps and writes `military_aircraft`; `pause_page.rs` `the_page_fits_and_the_mouse_finds_its_lines` with 22 lines (`ROW_H` 30, `HEAD_H` 28); a press on "Military support" gives `Ask::Military(false)` while they are here, `Ask::Military(true)` when they were sent away, and nothing without a Reaper; `flight.rs`: `the_military_keeps_clear_of_the_news` (`attack_from` never within 60 m of any `film_from`, over 200 s, for both sizes).
- [x] **Step 3:** Implement. Missiles end through `natives::add_explosion` (kind 38), which already marks the blast as the plugin's own and keeps it from the player, and report a `Hit`. `Controller::take_help` calls `Health::take_help`, logs, and lets it stagger with `feel`; it neither calls `engage` nor `hold_a_grudge`.
- [x] **Step 4: Menu text.** Section `MILITARY` between `INVASIONS` and `SETTINGS`. "Military support": value `Send away` / `Bring in` / `-`. Its text: "Aircraft attack the Reapers' armour. They come by themselves in a fight or an invasion." Without a Reaper: "There is no Reaper for them to attack." "Aircraft": "The most there are at once. With a Destroyer alone it is half of that. They can be shot down."
- [x] **Step 5:** A mark at one third of the health bar in `ui.rs` while `Support` is `Coming` or `Here`.
- [x] **Step 6:** All tests pass, 0 warnings.

### Task 6: Beams at aircraft

**Files:** Modify `src/sweep.rs`, `src/reaper.rs`, `src/natives.rs` if the end of a beam needs it.

**Interfaces:**
- Consumes: `military::{in_the_air, struck}`.
- Produces: `TargetKind::Aircraft`; `sweep::AirShot::new(hits: bool, turn: f32)` with `off(&self, t: f32) -> [f32; 2]` (metres across and up from the target); `Projector::open_end: bool` (the beam ends in the sky).
- Values: one shot in three; never a charged shot; never more than 50 degrees up; a big one only if no other port is on an aircraft and it has another port for the player. Half of them hit. A miss passes 18 to 28 m off. An aircraft is hit if the beam comes within 7 m of it.

- [x] **Step 1: Failing tests** in `sweep.rs`: `a_shot_that_hits_gets_there` (within 2 m of the target between 0.5 and 1.2 s after it began, and it stays there), `a_shot_that_misses_stays_off` (never nearer than 15 m), both starting 30 to 45 m off so it can be seen coming.
- [x] **Step 2: Failing test** in `reaper.rs`: `a_beam_into_the_sky_goes_on` (`beyond(from, aim, range)`: a point on the same line at `range`), and `beams_at_the_ground_end_where_they_did` (the old `past` for an aim within 15 m of the ground).
- [x] **Step 3:** Implement. In `pick_target`, aircraft come first when the shot is for one. Where nothing is met in the sky there is no blast, no light and no rip sound. An aircraft that is met: `natives::add_explosion` (kind 6, small) and `military::struck`.
- [x] **Step 4:** All tests pass, 0 warnings. The banner says "Hunting Aircraft" for such a target.

### Task 7: In game, documents, log

**Files:** Modify `README.md`, `CHANGELOG.md` (Unreleased), `MODLOG.md`; `src/*` as the test shows.

- [x] **Step 1:** Back up saves, settings and the installed `ReaperVI.asi`, install the build, and check each "done when" of stage 1 in the spec with scripted cameras and the log: arrival and leaving in a fight and in an invasion; the menu both ways; a Reaper left to them stops above a third and no line says `Open` or `Shut` for them; aircraft shot down, falling and replaced; a missed beam goes on; no wanted level; a mission or a black screen clears them.
- [x] **Step 2: Frame rate.** 60 s each with Sovereign and two news helicopters, with `military_aircraft` 0 and 4, same place, same hour. Pass: within 5%.
- [x] **Step 3:** Fix what shows, with a test first where a sum was wrong. Repeat the check that failed.
- [x] **Step 4:** Restore the saves and settings, leave the new build installed, update the documents, and write the MODLOG section with sizes and hashes.
- [x] **Step 5:** Pictures, a clip and a short report to the user, who plays it before stage 2 begins.

## Answers from Task 1

| Question | Answer |
|---|---|
| Smoke trail | None of the game's own: about 170 likely names tried; what starts either smears away at 300 m/s or needs seconds to build up. The mod's own prop: a lumpy grey piece 60 m long, laid piece by piece, fading out over 4 s by its opacity. |
| Missile model | `0x750A50D2` isn't valid as an object. The mod's own self-lit prop. **Corrected later that day:** that is the weapon's number. The model is `w_ammo_jet_rocket_01` (`0x1D6753F70709465E`). It can be made, but stays black, so the mod keeps a prop of its own, now without a glow and to the measured size. |
| Jet sound | None: held 80 m from the player, a LAZER can't be told from 3 km away. The mod's own, made by the setup and moved along with `vise.audio.move`. |
| Wanted stars away from the airfield | 0 for 24 s after a manned Valkyrie was blown up 49 m from the player. |

## Changed while building it

- **Jets pass beside a Reaper**, not over it: at 170 m/s one needs about 1 km to turn. They make a run every 36 to 40 s alone, and about every 50 s with another Reaper close by.
- **The first flight model was thrown out** after the user saw the film ("the jet flying doesn't really seem real"). It moved a point along a level path and tilted the aircraft to suit. In the new one only the wings and the weight bend the path: the jet rolls to point its top where it wants to go and then pulls. It rolls onto its back to get its nose down, dives, fires, pulls up, and gains and loses speed with height (`src/jet.rs`).
- **The wheels** were ordered up once, in the tick that seated the pilot, and the game forgets that order. It is now repeated until `GET_LANDING_GEAR_STATE` says 3 (`src/craft.rs`).
- **Missiles leave from what the aircraft carries:** the jet's from the missiles under its wings, the helicopter's from two rocket pods the mod hangs on it (`reaper_mil_pods`, made by the setup). Without the pods it doesn't fire. The missile shrank from 5 m to 3.3 m to match those on the wing. The helicopter fires a slimmer rocket (`reaper_mil_rocket`, 1.5 m long, as thick as a tube of the pod), as the missile was nearly as thick as the whole pod.
- **What a missile takes:** 0.54% of the health of one of the big two and 0.9% of a Destroyer's. With those runs that comes to the 8% a minute of the design.
- **Smoke** (replaced later that day by the game's own `proj_trail_missile`; the props described here are gone) comes in pieces of 90 m instead of 60 m, up to 64 of them, for up to 10 missiles at once. It has two textures, `mil_smoke_diff` and `mil_smoke_norm`. Each piece is 45 puffs, and each puff a cloud of small flakes round a lump: one lumpy tube looked like a rope from close by, and bare puffs like a string of pebbles. The game has no see-through material among the donors. It is thinner from the start and loses more than half of that in the first second.
- **Blasts:** nothing could be seen of the game's explosion 38 at a missile's end, neither from 230 m nor from a kilometre. The mod adds the sight of an aircraft blowing up (`takeoff::fireball`), twice its size on a Destroyer, six times on the big two, three times for an aircraft that is shot down or hits the ground. It has no force of its own.
- **A missile's whole way** keeps clear of the player and of the ports, not only its end (`shape::mark`): in the first run one met a leg on its way and went off 33 m from the player.
- **Falling aircraft burn:** they showed no fire of the game's. The fire of the Destroyer's wreck goes down with each and burns on for 25 s with the wreck (`craft.rs`, so the news helicopters have it too), and a military one leaves smoke behind it (`Trails::burns`).
- **Beams:** `beam_end` and `ends_at` in `reaper.rs` took the place of `beyond` and `Projector::open_end`. A beam that finds no ground loaded far off ends at what it was aimed at, as before. A shot that misses an aircraft passes 19 to 27 m off it.

# Rewrite, stage 0: three tests. Implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or
> superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Answer three questions that could change the rewrite's design, with measurements from the game.

**Architecture:** Throwaway code under `spikes/`, which git ignores. One small probe plugin runs in the game and serves
tests 2 and 3; test 1 gets its own, and only if its first checks pass. What stays is one results document and, if
needed, changes to the design.

**Tech stack:** Rust (`msvc`, edition 2024), Python 3.10+ with Pillow, VISE ABI 1.6+ (events 1.3, hooks 1.6), VISE's
`scripts/stream-ped/skinned_drawable.py`, OpenRAGE 0.9.0.

**Spec:** `docs/superpowers/specs/2026-12-31-modular-rewrite-design.md`

## Global constraints

- Game build `1.0.2.1` only. Check a function's bytes before hooking it, and accept another mod's jump.
- No base-game file overrides, nothing for online play, and no Rockstar or Mass Effect assets in git.
- No `VirtualQuery` on the game's memory. No file or log work on the game or render threads.
- Never pass the game a position or angle that isn't finite.
- Before each game session: tell the user, back up saves, `ReaperVI.ini` and `vise.ini`, and move `ReaperVI.asi` out if
  the task says so. Afterwards put everything back, compare hashes, and close the game.
- Find the game's folder by `vise_core.dll`. No fixed paths in anything committed.
- Every number in the results is measured. An estimate is called one.
- Test 1 stops at the first gate it fails. It isn't rescued with ever more work: pieces are a good answer too.

## Review focus

1. **A listener that fails.** An error in one must not stop the others or the sender. Task 2 makes both kinds happen.
2. **Another mod or VISE has already hooked the pose function.** The probe must say so and stay off. Task 5.
3. **The height table has no answer** (outside the map, not loaded yet). It must be stored as "unknown", never as height
   0, or routes would run across it. Task 3.
4. **A start or goal inside a tower.** The planner must answer "none", at once, not search the whole city. Task 4.
5. **A session cut short.** A half-written height file must be recognised and not used. Task 3.

---

### Task 1: The probe plugin

**Files:** create `spikes/probe/Cargo.toml`, `spikes/probe/src/lib.rs`, `spikes/probe/src/stats.rs`; add `spikes/` to
`.gitignore`.

**Interfaces:**
- Uses `src/vise_abi.rs` by `#[path]`. That file has `subscribe_event` as a bare pointer, so the probe declares its type
  as in `vise.h`: `fn(ctx, name: ViseStrView, cb: fn(user, name, payload), user, out: *mut ViseHandle) -> i32`.
- Produces `stats::Times::add(&mut self, us: f64)` and `stats::Times::line(&self) -> String` (count, mean, median, p99, max).

- [ ] Write test `times_report_mean_and_p99`: adding 1.0 to 100.0 gives mean 50.5, median 50.0 and p99 99.0.
- [ ] Run `cargo test --release --offline` in `spikes/probe`. It fails.
- [ ] Implement `Times`, and a plugin with `panic = "unwind"` whose callbacks are wrapped in `catch_unwind`. It takes
      its role from its own file name: `RewriteProbe.asi` sends, `RewriteProbe-L<n>.asi` listens.
- [ ] Tests pass, build with 0 warnings. Commit only the `.gitignore` line.

### Task 2: Are VISE's messages quick enough? (test 2)

**Files:** create `spikes/probe/src/bus.rs`.

**Interfaces:** `bus::frame_json(n: usize, t: f32) -> String` makes one message for `n` Reapers: for each its id, class,
state, position, heading, health, reach, and up to three beams with both ends. `bus::read(&str) -> Option<Vec<Pose>>`.
For comparison the sender exports `probe_link_v1() -> *const LinkV1`, a table with its size, version, and
`poses(out: *mut Pose, max: u32) -> u32`; listeners find it with `GetProcAddress`.

- [ ] Write tests: `five_reapers_survive_the_trip` (read(frame_json(5, t)) gives 5 poses, positions within 0.01 m);
      `message_fits` (5 Reapers under 32,768 bytes); `rubbish_is_refused` (cut-off JSON gives `None`).
- [ ] Implement. The sender times one whole send each frame, which includes all listeners, since delivery is immediate.
- [ ] In game, with six listeners, in free roam: 60 s each of (a) messages every frame, (b) the table every frame,
      (c) messages every tenth frame. Note mean, p99 and max of each, and the message's size.
- [ ] Then failures, one at a time: listener 3 panics once; listener 4 reads from address 0 once. Note whether the
      sender, the other listeners and the game carry on, and what `vise.log` says.

**Passes if** (a) costs under 0.1 ms a frame on average for all six together. Otherwise the table carries positions, and
messages the rest. The failure results go into the design's table either way.

### Task 3: Read the city's heights

**Files:** create `spikes/probe/src/heights.rs`.

**Interfaces:** writes `heights.bin`: magic `RVH1`, x0, y0 (i32, in cells), width, height (u32), then per cell highest
and lowest point as i16 in 0.1 m, `i16::MIN` for unknown, and a closing CRC-32. Cells are 8 m, as in
`natives::HEIGHT_CELL_M`. `heights::load(&[u8]) -> Result<Map, &str>`.

- [ ] Write tests: `round_trip`; `cut_short_is_refused`; `unknown_stays_unknown`.
- [ ] Implement in two passes: every 64 m within 16 km of the origin to find the map's edges, then every 8 m inside
      them. Spend at most 2 ms a frame on it. A worker thread writes `heights.bin.part` and renames it when complete.
- [ ] In game, same session as task 2. Note the map's edges, the number of cells and the time taken.
- [ ] Check 20 spots by hand against `natives::surface` where the map is loaded. Its street and roof offsets
      (`STREET_UP_M` 2.1, `ROOF_DOWN_M` 3.4) should hold.

### Task 4: Can routes be planned over the whole city? (test 3)

**Files:** create `spikes/routes/Cargo.toml`, `spikes/routes/src/main.rs`, `spikes/routes/src/plan.rs`.

**Interfaces:** `plan::Walker { step_on_m, half_width_m, cell_m }`; Destroyer 35 m step, 16 m cells; Sovereign and
Harbinger 112.5 m step, 64 m cells. `plan::grid(&Map, &Walker) -> Grid`; `plan::route(&Grid, from: [f32; 2], to: [f32; 2])
-> Option<Vec<[f32; 2]>>`.

- [ ] Write tests on made-up cities: `straight_when_open`; `round_a_tower`; `through_a_gap_only_if_wide_enough`;
      `over_a_roof_it_can_step_on`; `none_from_inside_a_tower`; `none_when_walled_in`; `unknown_ground_is_not_walked`.
- [ ] Implement A* on a grid in which a cell is closed if something taller than `step_on_m` over the street stands within
      `half_width_m`. Being near closed cells costs extra, so routes keep to the middle. Starts and goals in different
      connected areas are refused without a search.
- [ ] Run 500 random pairs, 1 to 6 km apart, for each class at three half-widths: 110, 70 and 40 m for a 320 m Reaper,
      times the class's scale. (`buildings.rs` scans at 110.) Print the share of the city that is open, the share of
      pairs with a route, and mean, p99 and max planning time.
- [ ] Draw each class's map with 20 routes as a PNG and look at it. Do they follow roads, water and open ground?

**Passes if** at a half-width that covers the class's real leg span at least 95% of pairs with both ends in the open get
a route, no route crosses a closed cell, and p99 is under 50 ms on one worker thread. If the big two find too little room,
the design changes to: plan where each *foot* may go and let the body pass over. Note which it is.

### Task 4b: Can whole legs walk those routes without touching anything? (test 3)

**Files:** create `spikes/routes/src/legs.rs`.

**Interfaces:** `legs::clear(&Map, caps: &[([f32; 3], [f32; 3], f32)]) -> Option<Hit>` tells whether any leg capsule, or one of a few
that stand for the hull, is inside something standing in the height map, and which. `legs::walk(&Map, class, route, mode) -> Report { steps, touched,
stuck, metres }`. It uses the real walk (`src/gait.rs` and `src/anim.rs` by `#[path]`) and the real leg capsules
(`LEG_CAPSULES` in `src/parts_*.rs`). `mode` is `Today`, which plans feet only, or `Whole`, which refuses a step unless the
whole leg is clear and otherwise tries shorter steps, 16 spots round it, turning, a step back, and then stands.

- [ ] Write tests on made-up streets: `foot_clear_but_shin_in_a_wall_is_a_hit`; `on_a_roof_is_not_a_hit`;
      `hull_in_a_tower_is_a_hit`;
      `a_leg_through_a_narrow_raised_rail_is_a_hit`; `steps_over_a_rail_or_goes_round`; `whole_never_touches`; `whole_stands_when_walled_in`;
      `from_inside_it_takes_the_shortest_way_out`; `whole_walks_on_when_there_is_room`.
- [ ] Implement. Walk 100 of task 4's routes with each class in both modes.
- [ ] Check that the simulation is honest: in `Today` mode, start the Destroyer where the log of 2026-12-31 has it hit
      buildings: near (-787, -440), (-1181, 82), and the tower at (-865, -555) that it stood inside. It should touch there too. If not, the height map is too coarse for
      this, and the check has to use the game's own shapes near the player. Say so.
- [ ] Do the same with three routes across bridges over water and three across the raised rail downtown, and
      with the highway over the river near (-1065, -690). A deck may be only
      one or two squares wide, so nothing may smooth it away.
- [ ] Report touches per 100 steps in both modes, how often `Whole` gets stuck, and the time for one step's check.

**Passes if** `Whole` never touches anything known, reaches the end of at least 95% of routes for each class, and
checks a step in under 2 ms on a worker thread. If only the big two fail, take that choice to the user.

### Task 5: Does an object's skeleton move at all? (test 1, gates 1 and 2)

The Destroyer's pose moves 81 points. VISE can set bones of people through a hook on the pose pass (`+0x04DA5740`,
`_tools/VISE/docs/re-deep/skeleton-pose-1.0.2.1.md`). For objects nothing is known.

**Files:** create `spikes/skel/scan.py`, `spikes/skel/src/lib.rs`, `spikes/skel/Cargo.toml`.

**Interfaces:** `scan.py` prints objects whose model has a skeleton: name, bones, file, archetype. `pose::seen()` gives,
per skeleton state that the pass handled, its bone count and how often.

- [ ] **Gate 1, offline.** List the game's `.#dr` objects with a skeleton of their own, using OpenRAGE by its exact path
      with the output in the scratch folder. Check three against OpenRAGE's `.glb` export: same bones, same parents.
      *Stop if* there is none with at least 8 bones, since then there is no donor.
- [ ] Hook the pose pass with VISE's hook interface, only reading and only counting, without locks (it runs on worker
      threads). If its first 16 bytes aren't those in `anim_pose.hpp` or VISE refuses a second hook, log that and stay
      off. Then repeat with VISE's own pose hook turned off, if its settings allow it.
- [ ] **Gate 2, in game.** Spawn the best two candidates 20 m from the player. Does the pass see a skeleton with their
      number of bones? If so, turn one bone by 30° through the frame channels and take pictures before and after.
      *Stop if* the bone doesn't move on screen.

### Task 6: One moving Destroyer (test 1, gates 3 and 4). Only if task 5 passed

**Files:** create `spikes/skel/build.py`; extend `spikes/skel/src/lib.rs`.

**Interfaces:** `build.py --bones N` writes one `.zdr`/`.ztyp` from the user's own ME3 files with
`skinned_drawable.transplant_skinned`, each vertex on one bone. It uses the bank's 81 slots as bones.

- [ ] Write tests: `every_vertex_has_one_bone`; `fits` (all vertices within 126 m of the model's middle, in every frame
      of the walk and of the flight pose); `no_dangling_pointers` (the current builder's `check_resource_pointers`).
- [ ] If the donor has fewer than 81 bones, find out what a longer skeleton takes, for at most one working session. If
      that isn't enough, build with the donor's number, legs first, to answer the remaining questions, and say so.
- [ ] **Gate 3, in game.** It stands there whole, textured and in one go, and is drawn from 2 km away. *Stop if* not.
- [ ] Drive it with the walk. Film 20 s and check frame by frame for jumps, tears and missing parts.
- [ ] **Gate 4: solid.** A model's collision is likely to stay rigid while its bones move (not known). Test by shooting
      at a raised leg and at where the leg was. If it doesn't follow, count what solid, unseen pieces it would still need.
- [ ] Measure beside today's Destroyer, same place, 60 s each: the plugin's time, the game's frame time, and slots used
      in the game's lists (`pools::free_slots`).

**Passes if** it looks right, is solid by some means, costs no more frame time than today's, and uses at most half the
slots. Anything less, and pieces stay.

### Task 7: Results

**Files:** create `docs/superpowers/specs/2026-12-31-rewrite-test-results.md`; change the design where results call for it.

- [ ] Write for each test: the question, what was done, the numbers, pass or fail, and what follows. Say what wasn't tested.
- [ ] Update "Three tests before the design is final" and "How the parts talk" in the design.
- [ ] Put the user's files back, and compare hashes. Scan both documents for personal details.
- [ ] Send the user the results in plain words, with the route maps and any film, and ask about whatever changed.

## Order and game time

Tasks 1 to 4b need one game session together, and tasks 4 and 4b are offline after that. Task 5 starts offline and needs a second
session. Task 6 needs a third. Tasks 5 and 6 don't depend on 2 to 4.

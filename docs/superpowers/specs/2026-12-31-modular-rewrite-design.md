# ReaperVI rewrite: a core and add-ons

Status: approved by the user on 2026-12-31, with the storm's fade-in added.
Branch: `rewrite`, from `main` at `3df84f3` (v0.14.0).

Points marked **(decided)** are the user's, or were put to them and accepted. Points marked **(proposed)** are
the author's and open to change.

## Why

ReaperVI grew one feature at a time into one plugin. It works and is fun, but:

- One file holds most of a Reaper's behaviour: `src/reaper.rs`, 4,246 lines, with walking, aiming, beams, damage,
  sound and spawning together. A change to one can break another.
- A fault in one feature isn't contained. On 2026-12-31 another mod had hooked two game functions. The aircraft
  stayed away, and the menu still offered to bring them in.
- What comes next is bigger than what is there: Mass Effect 3's ground troops, laser strikes, and links to other mods.

The aim is a mod that players can put together as they like, that can be added to and cut back cleanly, and in
which one broken part doesn't take the rest with it. **(decided)**

## Goals

1. The new mod does everything in "What must not be lost" at least as well as v0.14.0.
2. Players choose what they install, and can add or remove it later. **(decided)**
3. A part that fails switches itself off, says so in the menu, and leaves the rest running. **(decided)**
4. A new add-on needs no change in the core, unless it needs a kind of message that doesn't exist yet.
5. Reapers plan their way through the city instead of getting stuck between buildings, and they don't walk through
   things. **(decided)** See "No walking through things".
6. It costs no more frame time than v0.14.0 in the same scene, measured in game.

## Non-goals

- New features before the old ones are back. Strikes, endings and troops come after the switch.
- A battle with territory, sides and scores. The troops design leaves room for one later. **(decided)**
- Online play, base-game file overrides, or shipping any game's assets.

## Anti-goals

It would be a failure, even if it technically worked, if:

- it was tidier but looked, sounded or fought worse than v0.14.0;
- players had to understand modules to install it: the default choice must just work;
- it was split so finely that the pieces' versions became a problem of their own.

## Constraints

- GTA VI `1.0.2.1`, VISE ABI 1.x, any launcher. Find folders by `vise_core.dll` or the module's own path.
- Everything runs inside the game's process. A part that corrupts the game's memory can still crash it. Modules make
  faults rarer and easier to place; they can't rule crashes out.
- No Rockstar or Mass Effect assets in the repository or in releases. The player's PC builds them.
- The rules in `CLAUDE.md` and the lessons in `MODLOG.md` still hold.

## Approaches

| | What | For | Against |
|---|---|---|---|
| A | Rebuild in place, one piece at a time | Always playable; a fault is easy to trace | Old and new code side by side for a long time |
| **B** | **A new mod on its own branch, switched over when it can do all the old one does** | Cleanest result, nothing bent to fit old code | Nothing new to play for a long while; small fixes can get lost |
| C | A small core, with the add-ons as VISE scripts | Can be changed while the game runs | Slower, and awkward for what jets and missiles need |

**B was chosen (decided).** The user can play the game or the current mod meanwhile. Lost fixes are B's real risk, so
"What must not be lost" is a checklist that the new mod has to pass before it replaces the old one.

"New mod" doesn't mean retyping what is proven. Files that are only sums and already have tests (`flight.rs`, `jet.rs`,
`sweep.rs`, `glide.rs`, most of `gait.rs`, `invasion.rs`) are reviewed and moved across. Files that mix concerns are
written anew. **(proposed)**

## The parts

```
ReaperVI (core)      the three Reapers, invasions, the menu, the health report
 ├─ Aircraft         news helicopters and military, a switch for each
 ├─ Ground troops    later
 └─ Superhuman link  later, a separate download
```

- **Core.** Building, moving and showing the Reapers; walking and route planning; beams; what they do to the world and
  the player; health and fights; landing and leaving; storm; sound; HUD and menu. Invasions stay here as a switch, since
  they only decide when Reapers come and how many. **(decided)**
- **Aircraft.** One add-on with two switches, because news and military share the code that makes, flies and removes
  aircraft. Laser strikes from the air belong here too. **(decided)**
- **Ground troops.** Husks, marauders and more come out round a landed Reaper and attack people, police and the player,
  who fights through them for a shot at the Reaper. When it is destroyed or driven off, the rest collapse.
  **(decided)** It gets its own design. The core only has to offer what that needs (below).
- **Superhuman link.** Its own design, once we have agreed what the powers should do to a Reaper. It would hold only our
  code. That mod's one message (`control_powers.limb`) only asks for a limb to be taken off a person, so it says nothing
  about hitting a Reaper. The link would have to work that out by watching the game. Whether it can is open.

A thing becomes an add-on only if it is risky, large or tied to another mod. Everything else is a switch in the core.
**(decided)**

## How the parts talk

- The core never names an add-on. Add-ons know the core's messages and nothing of its insides.
- **The core announces:** a Reaper coming, landed, leaving, destroyed or gone; a fight begun or over; where each Reaper
  is and how far out it reaches; a beam's path; who killed what.
- **Add-ons ask:** "this is something you may shoot at", "you were hit here, this hard, and never below this much
  health", "this blast is mine", "these are my menu entries and my state".
- Damage carries its source. The military may only wear a Reaper down to a third, and an add-on's blast must not be
  counted twice, once by the message and once by the core's search for explosions.
- Everything an add-on registers runs out by itself if it isn't renewed. An add-on that dies leaves no ghost targets.
- Messages carry a version. The core and an add-on that don't match say so in the menu, and the add-on stays off.
- **Carrier (proposed):** VISE's event bus, which delivers at once on the script thread, takes JSON of up to 32 KB and
  shields callbacks from each other's faults. If positions every frame prove too slow that way (test 2), they go
  through a small versioned function table instead, and the bus keeps the rest.

## When something goes wrong

| What happens | What the player sees |
|---|---|
| An add-on isn't installed | Its menu entries aren't there |
| The game's code isn't as expected at start | That feature is off: "Military: not working", with the reason |
| Another mod has hooked a function we use | Accepted if the rest of the function matches, and logged |
| An error while playing | That add-on tidies up what it made and stays off for the session |
| Core and add-on versions differ | The add-on is off, with "update ReaperVI" or "update Aircraft" |
| The core fails | Add-ons notice that it is silent, send their aircraft or troops away, and stop |

- All checks of the game's code go through one shared place, which knows each function, who needs it, and what stops
  working without it.
- Each change to the game's memory has one owner. Nothing is patched by two parts. The game's fixed lists have to be
  enlarged while it starts, so the core does that for all add-ons.
- Release builds use `panic = "abort"` today, so an error in our own code ends the whole game. The new plugins unwind,
  and stop the error where VISE calls them.

## No walking through things

The user asked for this on 2026-12-31: much is better than it was, but Reapers still walk through buildings and clip
through other things. In that evening's session a Destroyer's legs were
found inside buildings 48 times in the three minutes after it landed. For about one of them its whole hull stood in a
tower near (-865, -555), with a few plates sticking out, and it fired its charged beam from in there (user's picture).

**Why it still happens:**

- When every way is blocked, a Reaper slows to about a third of its speed, but never stops. So it walks on, through
  whatever is there.
- A step is planned for the foot alone: where it lands and what it swings over. The shin, the thigh and most of the hull
  aren't considered.
- A leg that goes into a building is noticed afterwards. That sets off a blast and a sound, and changes nothing.
- Steering only sees what is too tall to step on (35 m for the Destroyer). A lower building beside a leg isn't avoided.
- A Reaper may land in a spot that it can't walk out of.
- Bridges are only known where there is water on both sides, and only as something for a foot to stand on. Raised roads and
  rails over land aren't known at all. Where the game hasn't loaded the map, one that is narrow is taken for the street
  under it, so feet and legs go through. (Read from the code. The user's second picture: a
  Destroyer walking across the raised highway over the river, near (-1065, -690), its legs down through it.)

**The rule: nothing moves until the whole move is known to be clear.** **(proposed)**

- Before a foot lifts, the whole leg and the hull are checked through the whole step and the stance after it: against
  buildings, bridges, its own other legs, and other Reapers.
- Without a clear step it tries a shorter one, another spot, turning where it stands, and a step back. If none is clear, it
  stands still and asks for a new route. It never walks on regardless.
- It only lands where a route leads out again.
- Bridges and raised roads and rails count as solid from the ground up, however narrow. A leg steps over one, stands on it
  if there is room for the whole foot, or goes round.
- Should it end up inside something all the same, getting out comes first: the shortest clear way, without hunting. It
  doesn't fire while its projector is inside a building.
- The check for legs inside buildings stays, but as an alarm: each case is logged with what is needed to replay it as a
  test. It has to use the height table too. Today's only sees what the game has loaded near the player, and it said
  nothing at the highway, so the 48 above are the least there were.
- The same check covers turning, the Destroyer's lunge and glide, take-off, and standing up again.

**What can't be promised:**

- Away from the player the game doesn't keep the shape of its buildings, only heights in 8 m squares. There Reapers keep
  a square's distance, and a corner or an overhang can still be missed.
- Small things such as signs, trees, lamps and wires aren't avoided, only knocked over where the game allows it.
- Nothing we know of lets a mod bring down the city's buildings. A dying Destroyer may still fall into one.
- The big two are 2 km tall. Whether they find clean footholds everywhere is what test 3 has to show. If they don't, the
  choice between keeping them to open areas and accepting some contact goes to the user.

**Measured by:** no planned step that crosses anything known, in thousands of simulated walks; and in game, 30 minutes of
a Destroyer walking near the player without the alarm going off.

## Layout **(proposed)**

One repository and one Cargo workspace, so shared code exists once and all parts are tested together:

```
crates/game      natives, game-code checks, patches, safe reads, ground heights
crates/link      the messages and their versions
crates/sums      gait, routes, flight, beam paths: no game calls, fully tested
plugins/core     ReaperVI.asi
plugins/aircraft ReaperVI-Aircraft.asi
tools/           asset builders, one per add-on, sharing one library
app/             the setup program
```

No file should hold more than one concern. As a guide, one past about 600 lines gets a second look.

Plugins are plain `.asi` files, as today, so they work with every launcher that has VISE.

## Setup

The setup program lists the add-ons with a line on each. The Reapers are always installed, and Aircraft is ticked by
default. It builds only the assets that the chosen parts need. Running it again adds or removes parts. Removing one
removes its files and nothing else.

## Three tests before the design is final

These are throwaway builds. They answer questions that could change the design.

1. **Can a Reaper be one moving model with a skeleton, instead of 83 to 120 separate body pieces?** It would mean fewer slots
   in the game's lists, no gaps between pieces and no piece-by-piece appearing.
   - Known limit: the game's model format stores positions within 128 m of a model's middle. The 160 m Destroyer may fit
     in one model. The 2 km Reapers can't, as far as we know, and would at best become fewer, larger-jointed groups.
   - Try the Destroyer first. It passes if it moves with ME3's clips, is solid, is drawn as far off as now and costs no
     more frame time.
   - If it fails, pieces stay, and the core hides them behind the same interface.
2. **Is VISE's event bus quick enough for positions every frame?** Measure five Reapers and six listeners. It passes at
   under 0.1 ms a frame in all.
3. **Can routes be planned over the whole city?** The game's height table covers it in 8 m squares, even where the map
   isn't loaded. Read it once, off the busy path, and plan offline for each class from many starts. It passes if every
   route found stays clear of what that class can't step on, a walk along it finds clear steps for the whole leg, and
   planning never holds up a frame.

## Order of work

Each stage gets its own plan and is checked in game before the next one starts.

0. The three tests. Update this document with the results, and have the user confirm it if anything changed.
1. The foundation: workspace, game-code checks, messages, health report in the menu, and a dummy add-on that is
   installed, removed and made to fail on purpose. One Reaper stands in the world.
2. Movement: landing, walking and route planning, several at once, all three classes, by the rule "nothing moves until
   the whole move is known to be clear".
3. Everything else the core does, down the checklist.
4. The Aircraft add-on.
5. The setup program, a run from scratch with this PC's own tools moved away, the whole checklist in game, and the
   user's own play test. Then `rewrite` replaces `main` as v1.0.

After that, each with its own design: laser strikes, an ending of their own for Sovereign and Harbinger, the Superhuman
link, ground troops.

Until the switch, `main` only gets fixes. Each one is also added to the checklist.

## What must not be lost

**Reapers**
- [ ] Sovereign and Harbinger at 2,000 m and the Destroyer at 160 m, with ME3's textures at full size.
- [ ] They appear whole, not piece by piece, and aren't white or black at any distance.
- [ ] Sovereign and Harbinger come straight down and unfold. The Destroyer glides in, hind feet first, with no hover.
- [ ] Take-off as in ME3, with ME1's dust, lightning and vapour. The Destroyer leaves nose-up.
- [ ] All parts are solid. Collision fits the mesh closely.

**Walking**
- [ ] A standing foot never slides, on turns too. Claws close when lifted and spread before landing.
- [ ] Feet stand on roofs and bridges they can reach, on water's bed, and not in the air where the map isn't loaded.
- [ ] They walk round tall buildings and round each other, and no leg or hull passes through either.
- [ ] Feet and legs crush vehicles and people, and only where the real shape is.

**Beams**
- [ ] They come from the right places: Sovereign's two underside arms, Harbinger's front plate, the Destroyer's
      projector behind its opening plates.
- [ ] Solid self-lit rods that keep their colour in any weather, with no missing parts, hidden behind what stands in front.
- [ ] ME3's width and speed over the ground. They miss by a fair margin and can be dodged.
- [ ] A hit kills and a near miss hurts. In a vehicle the blasts are as dangerous as any.
- [ ] They don't fire through other Reapers.
- [ ] The Destroyer fires ordinary shots on the move and a charged one standing still, with its lunge.

**Fights**
- [ ] Explosives hurt the hull a little and open ports a lot. Rockets fly long enough to reach.
- [ ] The Destroyer flinches, staggers, goes down, gets up and dies as on Rannoch. The big two lose their shot, and leave.
- [ ] A Reaper attacked from nearby stays, faces the player and lets go when they leave. Only the player triggers that.

**Aircraft**
- [ ] News helicopters film, keep clear, and can be shot down.
- [ ] The military comes by itself, aims at hull and legs, stops at a third of the Reaper's health, spares the area round
      the player and never gives them a wanted level. The menu sends it away and brings it in.
- [ ] Jets fly on their wings with their gear up and fire the game's own missiles from their pylons. Helicopters fire from
      their pods. All have crews.
- [ ] Reapers shoot at them, and hit aircraft fall and burn.
- [ ] Searchlights from dusk to dawn, at the toned-down strength, without shadows (they crashed the game).

**Around it**
- [ ] Invasions only in free roam, never in missions, ending at once if one starts.
- [ ] If the storm is on, it fades in shortly before any Reaper comes, also one called by hand. It may be quick, but never
      a sudden change. **(decided; new: v0.14.0 only does this for invasions)**
- [ ] The storm clears at a natural pace, lets go if another mod changes the weather, and never hides the Reapers.
- [ ] Horns, voices, steps, servos, lasers, jets and blasts, each heard as far as its source is big.
- [ ] All settings in the pause menu and the ini, hotkeys by key name or `None`. An existing `ReaperVI.ini` carries over.

**Lessons that cost crashes or days** (details in `MODLOG.md`)
- [ ] Enlarge the game's fixed lists while it starts, and check for room before each spawn.
- [ ] Script fires share a list that ran out: reuse them or don't start them.
- [ ] Never send the game a position or angle that isn't a finite number.
- [ ] Our props count as map to the game's probes. Look through our own parts.
- [ ] Don't use `VirtualQuery` on the game's memory, and keep file and log work off the game and render threads.
- [ ] Clear a script-made pilot's firing pattern before any order.
- [ ] Ask again for an aircraft that is still there 10 s after it was sent away.
- [ ] Textures' small sizes have to be requested by us, or distant Reapers are black.
- [ ] Load our own files by a path the game doesn't take for its Xbox drive.
- [ ] No fixed folders, tools or drive letters anywhere in the setup.

## Left out on purpose **(proposed)**

- Building the Reapers smaller than their canon size. It is rarely used and complicates walking, collision and sound.
- The ini switches `attach_parts` and `solid_body`, which were there for testing.

## Left to the builder

Names and exact layout of messages, how the core is divided inside, the route planner's method, how menu pages are
arranged, and how the asset builders share code, as long as the goals, the failure table and the checklist hold.

# Military support and laser strikes

Design, 2026-12-29. Status: approved by the user on 2026-12-29, who asked for stage 1 (the military) to be built.

## Why

Today the only real way to fight a Reaper is to fire explosives into an open beam port and wait for the next one to open. It is the same whether you face a Destroyer or Harbinger, and nobody else in the city fights back, even in an invasion. This adds two things:

1. **The military.** Aircraft that come by themselves, wear a Reaper down and draw its fire.
2. **Laser strikes.** You hold a targeting laser on an open port, and an orbital strike or a jet's missiles hit the spot you marked.

The military makes it a battle. The player still wins it.

## What the user decided

- The military attacks only the hull and legs, never the ports. The player is the one who defeats a Reaper.
- The military comes by itself, in invasions and in any other fight. No phone and no hotkey.
- The pause menu has entries to send it away and to bring it back.
- Aircraft only for now.
- The orbital strike is for Destroyers only, because the ports of Sovereign and Harbinger are on their undersides. Those two get a jet that comes in low and puts missiles into the marked port.

Everything else below was either proposed to the user without objection or is my own call. The calls the user hasn't seen yet are listed at the end.

## Goals

- A fight feels like a battle: aircraft attack, get shot at, and are sometimes shot down.
- Each shot at an aircraft is an opening for the player, because the port is open while it charges and fires.
- The player has a second way to do serious damage that takes nerve instead of ammunition.
- A quick fight with a Destroyer stays quick.
- The frame rate stays where it is today.

## Not part of this

- Ground troops, tanks and transport helicopters. They may come later.
- Knocking out ports for the rest of a fight. Agreed for later, for Sovereign and Harbinger.
- The player flying armed aircraft against a Reaper.
- Changes to how fast or how accurately the beams follow the player. The user finds them fair.

## What would make it a failure

- You can stand back and watch the military win.
- You are killed by your own side.
- The aircraft look like props on a string: hanging still, sliding sideways, flying through legs or towers.
- It costs you a wanted level you did nothing for.

## How it plays

### The military

**When they come.** About 20 seconds after a fight starts, or after the first Reaper of an invasion has landed. They leave when the fight or the invasion is over, when a mission starts, or when they are sent away. A Reaper that nobody has fired at, outside an invasion, is left alone.

**Who comes.** LAZER jets and Valkyrie helicopters, both in US Air Force grey. One in every three or four is a helicopter.

| Against | With the setting at 4 |
|---|---|
| One Destroyer | 2: a jet and a helicopter |
| Sovereign or Harbinger | 4: three jets and a helicopter |
| An invasion | 4, shared between the Reapers |

The setting is the most there are at once. A lone Destroyer gets half of it, rounded up.

**What they do.** A jet comes in high from about two kilometres out, rolls onto its back, pulls into a dive at the Reaper, fires two missiles from under its wings, pulls up beside it and is back about 40 seconds after its last run. Its wheels are up. A helicopter carries two rocket pods, keeps its distance, moves around the Reaper and fires two missiles from the pods about every 20 seconds. Without its pods it doesn't fire. Both keep clear of Reapers, tall buildings, the news helicopters and each other.

**What it does to a Reaper.** Together they take about 8% of its health a minute at the normal toughness. They can make it stagger at two thirds and bring it down to a third, but no further. From there only the player's hits count, so the knock-down at a third and the end are always the player's. They go on attacking and drawing fire. While they are there, the health bar has a small mark at one third.

**Drawing fire.** While the military is attacking a Reaper, about one shot in three is aimed at an aircraft that the port can reach. In a fight, Sovereign and Harbinger always keep at least one port for the player. About every second shot at an aircraft brings it down. It burns, falls and crashes, as the news helicopters do. Another arrives about a minute later.

**The player.** They never attack the player, and no missile is aimed at a spot within 60 m of them. The mod never gives a wanted level for any of this. If the player shoots at the aircraft, the game's own police may still react.

### The pause menu

In VISE Plugins > ReaperVI, between INVASIONS and SETTINGS:

```
MILITARY
Military support        Send away          (or: Bring in)
Aircraft                <  4  >            (None = never come)
```

- **Send away** lasts until they are brought back or the next fight starts. It isn't saved. A whole invasion counts as one fight.
- **Bring in** also works against a Reaper nobody has fired at yet.
- With no Reaper about, the first line is grey and says so.
- **Aircraft** goes from None to 6 and is saved in `ReaperVI.ini` as `military_aircraft`.
- With "They can be hurt" off they don't come, and there are no strikes.

### Laser strikes

1. A port opens. The player aims any gun at it, on foot or from a vehicle, on mouse or controller. A thin blue-white laser shows, clearly different from the red beams.
2. They hold it there for 3 seconds. The banner counts, and a tone rises.
3. It locks. The strike lands a few seconds later, even if the port has shut by then.

Looking away, being knocked down, losing sight of the port or letting it shut before the lock means starting again. A slip of less than half a second is forgiven. A port stays open for 6 to 11 seconds in a normal shot (Destroyer 6.4 s, its charged shot 11 s, the big two 7.6 s) and for 5 to 14 seconds after a hard hit, so 3 seconds is possible but needs a quick start.

| | Destroyer | Sovereign, Harbinger |
|---|---|---|
| What comes | A blue-white shaft from the sky, slanting in from ahead | One jet, low over the ground, four missiles up into the port |
| Lands after the lock | About 5 s | Up to 10 s |
| Reach of the laser | 400 m (its fighting zone) | 1,500 m (their fighting zone) |
| Damage | A third of its health | A third of its health |
| What it does | Knocks it down with ME3's own orbital-hit animation | Breaks off its shots; its ports hang open for a while |

- Three strikes end a fight on their own. The next is ready 90 seconds after the last one landed, so rockets still matter.
- The wait is shared: with several Reapers out there is still one strike every 90 seconds.
- The Toughness setting counts here too. A strike takes a third at the normal 100%, so at 200% it takes six.
- A strike is the player's own hit: it counts below a third and can finish a Reaper.
- Strikes need the military to be there, from when the first aircraft has arrived. If the aircraft were only shot down, strikes still work, and a new jet flies the missile run. If they were sent away or are set to None, there are none.
- The banner says when a strike is on its way and when the next one is ready. The first time the military arrives, a short message explains the laser.

## Approaches

| | For | Against |
|---|---|---|
| **1. The mod flies them, and they fire the game's own rockets** (picked) | Works at any distance; they keep clear of the legs; real rockets | Jets must be made to fly convincingly |
| 2. The game's own pilots | Natural flying near the player, less work | They don't see a Reaper as an enemy, don't avoid it, and stop responding beyond about 900 m |
| 3. The mod flies them, and the attacks are only effects | Cheap | Blasts with nothing flying towards them look fake up close |

**The test changed one part of number 1.** The game stops its own rockets about 125 m from the player, where they hang in the air and vanish. So the mod flies the missiles too, and sets off a real explosion where each one arrives. That also removes the risk of stray rockets hitting the city: a missile follows a point on the Reaper's hull. (Changed again later on 2026-12-29 for the jets, whose missiles do reach a Reaper when their own pilot fires them: see "The game's own pilots" below. The helicopter's rockets stay the mod's.)

## What the test showed (2026-12-29, throwaway script)

- **Jets look right.** Flying, banking and breaking away in front of the Destroyer and Sovereign.
- **There is no Hydra** in this version of the game. The LAZER is the only armed jet. The Buzzard is there without weapons, so the Valkyrie is the helicopter to use.
- **The mod's own missiles hurt a Reaper.** On the Destroyer they counted as hits of about 2% each. One flew into its open port and took about 10%, so aiming at the hull isn't enough: military hits must never count as port hits.
- **Every missile at Sovereign missed**, because the script aimed at fixed points around its body and not at the hull itself. The mod has to aim at points on the real shape.
- **Beams reach aircraft.** The Destroyer fired at the player, who was held in the air behind a helicopter 100 m up, and its first shot destroyed the helicopter. The wreck stayed there because the script held it. A beam that misses stops at its aim point in mid-air, with a blast that throws rocks about. In the mod, wrecks must fall and beams must carry on.
- **No measurable cost:** 30 to 34 game ticks a second with a jet and missiles in the air, 32 without. Only one aircraft was attacking at a time, so a full flight still has to be measured.
- **Four wanted stars appeared** shortly after a helicopter was destroyed near the player. The user's explanation: the test was on the airfield, which is a restricted area. So it was most likely not the aircraft.

## For the builder

### What is there to build on

- `news.rs` and `flight.rs`: aircraft made through VISE, placed every frame, avoiding Reapers and roofs, shot down (`Fall`), replaced and removed (`clear.rs`). The military needs its own flying for jets, but the same way of making, losing and removing them. Move what both need to one place instead of copying it.
- `fight.rs`: `Health::take` gets a kind of hit that stops just above `DOWN_AT`. The mod knows when its own missile arrives, so it reports the hit itself and registers the blast with `fight::ours`. That way it can't count as a port hit, start a fight with the player or set off `hold_a_grudge`.
- `shape.rs`: points on the real hull and legs to aim at. Keep them more than one port radius (`weak_r_320`) from any port.
- `reaper.rs`: `pick_target` needs aircraft as targets, `in_cone` has no limit on height, and the end of a shot that misses in the air must be carried on to the ground or the end of its range. No blast with rocks and dust in mid-air.
- `reaper/hurt.rs`: `Engaged` says when a fight starts and ends. `CB_OrbitalHit` is the knock-down already used at a third.
- `pause_page.rs`: 20 lines now end at 868 of 886. Two more lines and a heading fit with rows of 30 and headings of 28. Check on screen that it still reads well.
- `harm.rs`: the military's blasts aren't a Reaper's, so they must not set off the near-miss harm.

### Limits that hold

- GTA VI 1.0.2.1, offline story mode, with any VISE launcher. No fixed folders.
- Nothing from Mass Effect or Rockstar in the repository. New models (missile, trail, laser, orbital shaft) are the mod's own simple shapes, made by the setup like the beams. New ME3 sounds are extracted by the setup, and the user judges them by ear.
- If VISE can't take vehicles away again (`clear::works`), no aircraft come, as with the news helicopters.
- No disk or log work on the game thread, no `VirtualQuery` on game memory, 0 warnings.
- `README.md`, `CHANGELOG.md`, `ReaperVI.ini` and the setup are kept in step.

### Left to the builder

Flight paths and formations, the look of the trail, laser and shaft, exact timings within the figures above, how the work is split into files, and what is logged (at least: arrivals, attacks, hits, losses, locks and strikes).

### Found out before stage 1 was built (2026-12-29)

1. **Stars:** none away from the airfield. A beam destroyed a helicopter near the player and the wanted level stayed at 0. The four in the first test came from the airfield, a restricted area.
2. **Smoke and missiles:** flame and smoke are the game's own. The flame is `proj_trail_missile` in `weap_core`, at the tail only. The smoke is `ped_parachute_smoke_trail` in `core`, started in three places at once so that it keeps up: the missile effect's own smoke breaks up under a charged shot's blasts. The game's missile model can be made as an object (`w_ammo_jet_rocket_01`), but it stays black: it has no colour picture of its own. So the setup builds a missile and a rocket of the mod's own, to the sizes measured on the game's. (Corrected later on 2026-12-29. This first said that neither could be used, which was wrong: the effect names tried then don't exist, and the number taken for the model's was the weapon's.)
3. **Engine sound:** a jet flown by the mod can't be heard, and the game's rotor not beyond some 150 m. The mod plays the game's own recordings of both (`jet_lazer.awc` and `valkyrie.awc`, taken from the user's game by the setup) and moves them along with the aircraft.
4. **The game's own pilots:** one ordered to attack flies at a vehicle hidden in the Reaper by itself, but was hardly seen firing. Told to fire at a point it does, while the mod moves the jet. The game's missile then leaves at 55 to 75 m/s, so the jet outruns it, and gets some 640 m far. The flight stays the mod's own. **The jets' missiles are the game's** since later that day: the pilot is told to fire at the Reaper's body, a prop, which works as a target without any hidden vehicle. One order lets go one missile. It lasts 5 seconds, so the mod speeds it up and steers it by setting its velocity in every frame, which takes it more than 1,100 m. The helicopter's rockets stay the mod's, and so do a jet's if its pilot doesn't fire within a second.

### To find out before stage 2

1. Whether the game says reliably that the player is aiming, and where, on mouse and controller.
2. The low missile run under Sovereign, seen from where the player stands.

## Stages

Each stage is playable, and the user plays it before the next begins.

**Stage 1: the military.** Aircraft, missiles, trails, drawing fire, losses and the menu. Done when:
- they come and leave on their own in a fight and in an invasion, and the menu sends them away and brings them back at once;
- a Reaper left to them stops at a third, and none of their hits is logged as a port hit;
- beams bring aircraft down, wrecks fall, and beams that miss reach the ground;
- there is no wanted level from an undisturbed fight;
- the frame rate with 4 aircraft, Sovereign and the news helicopters is within 5% of the same scene without the military.

**Stage 2: the strikes.** Laser, orbital strike, missile run and banner. Done when:
- a strike can be locked on foot with mouse and with controller, on each of the three Reapers;
- each way of losing the lock works, and a strike lands after the port has shut;
- three strikes end a Destroyer with its death animation and make the big two leave;
- strikes stop when the military is sent away.

The sums (flight, health limit, lock) get unit tests, as `flight.rs` and `fight.rs` have now. Everything else is checked in game with scripted cameras.

## My calls, not yet seen by the user

1. LAZER jets and Valkyrie helicopters, since there is no Hydra.
2. 8% of a Reaper's health a minute for the military together, so about 8 minutes from full to a third.
3. One shot in three goes at an aircraft, and about half of those bring it down.
4. The Aircraft setting goes up to 6 and starts at 4. A lone Destroyer gets half.
5. No missile within 60 m of the player.
6. The mark at one third on the health bar.
7. The laser is blue-white, needs a clear line of sight, and also works from a vehicle.
8. An orbital strike always knocks a Destroyer down.
9. With "They can be hurt" off, neither the military nor strikes come.

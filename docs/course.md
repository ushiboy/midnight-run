# Stages

The game is a run of stages, each short enough to clear in under a minute once learned, and each harder than the one before. Their pictures and order live in `wasm/course/` (see [Writing a stage](#writing-a-stage)), and they are assembled in `wasm/src/course.rs`. Tests check that a bot that plays automatically can run every stage to the goal without going down.

## Goal

Each stage ends at its goal gate (24px = 1m); passing through it clears the stage. The time stops, and after about 1 second Start counts down into the next stage, with the lives left. Clearing the last stage is ALL CLEAR, and Start goes back to the title screen ([Screens and game flow](screens.md#game-over-stage-clear-and-all-clear)).

Going down restarts at the start of the stage you are on, not the first stage.

## How safety is built

- There are pits here and there in the floor; falling in is instant death (in every mode). Pits are not placed in the pipe sections or the wall-kick shaft sections
  - The first pit (48px) is right after the start, where it is visible on screen, so you learn that falling in is bad. It is narrow enough to clear even with a jump from walking
  - The others are under the gaps between rooftops and in the middle of long straights (64–80px)
  - Every pit can be cleared by running and jumping from the edge, even without keeping speed through breakfalls. Where rooftop gaps follow one another, the run-up on the rooftop between them is enough to clear the next gap. After a pit there is enough straight to build up a run-up again before the next obstacle (a step, a vault) (checked by tests)
- Under the pipes there is a low roof, at a height where a breakfall saves you wherever you let go. The far rooftop is set at a height you can't reach from that low roof (96px up), so it can only be crossed by the pipes. If you fall, climb back onto the near roof (48px up) and try again
- The wall-kick shaft also never gets high enough that failing and falling partway kills you instantly
- Only the towers that are too tall (over 3 times) knock you down if you just jump off, so you hang from the edge and then drop

## Danger-edge markers

- At edges where jumping off knocks you down, the line along the rooftop's rim turns, toward the edge, into a pale blue-white solid line like moonlight (a little brighter than the dotted line), hinting at it subtly
- Edges that are fine to walk off but too high to jump off with a run-up (height + the highest jump of about 44px is over 3 times) are shown with a slightly darker blue-white dotted line, a little shorter
- Pit edges are shown with the same solid line. The inside of a pit is dark and you can't see the bottom
- The markers appear in EASY and NORMAL. They don't appear in HARD

## Layout

Each stage brings in a few new things and then mixes them with what came before. Every stage ends with a 300px (12.5m) straight to the goal.

1. **The basics (about 180m)**
   - The first pit, steps and low walls: jump, jump with a run-up
   - Climbing walls: grab the edge and ↑, breakfall when dropping off an 80px wall, climb up the steps and breakfall from a high place
   - Tall tower: hang from the edge with ↓, then drop
   - Rooftop gaps: jump from rooftop to rooftop (pits under the gaps)
2. **Moves that keep momentum (about 210m)**
   - A tall tower, then four rooftop gaps in a row
   - Pipes: swing across two of them to a high rooftop (this can only be crossed by the pipes)
   - Wall-kick shaft: duck under an overpass, kick off the left and right walls to the top of a tower
   - Long straight: get your speed back (a pit along the way)
   - Run of vaults: low steps lined up at regular intervals, which you clear in rhythm: vault → drop (keep speed with a perfect breakfall) → a few steps → the next vault
   - Roofs stepping down: keep speed with a perfect breakfall each time you drop
3. **Everything mixed, without stopping (about 270m)**
   - A long straight and a run of vaults
   - Split path: the fast upper route, jumping from a low step onto a 64px-high roof (you can pass under it) and leaping the breaks in the roof at top speed; and the slow lower route, going along the floor under the roof and climbing a wall at each break. If you miss a jump up top, the height is one a breakfall saves you from
   - Rooftop gaps, 3 pipes in a row, roofs stepping down, another run of vaults, a tall tower, a wall-kick shaft
4. **The harder versions, then the run home (about 350m)**
   - A long straight, vaults, a longer split path, rooftop gaps, 4 pipes in a row, roofs stepping down, a tall tower
   - The run home: a run of vaults, rooftop gaps, roofs stepping down, a wall. Finally clear a straight pit and two low steps

## Writing a stage

Stages are designed in text in `wasm/course/`. They are embedded at build time; check each one in the pictures from `pnpm coursemap` (one per stage; you can point at places by section number), and check with `pnpm test` that the bot can run every stage to the end.

- `stages/N.txt` one stage, in play order by number (`1.txt`, `2.txt`, …). Adding a file adds a stage. It is the order from left to right: `run 300` is 300px of empty floor; every other line is a section name (`sections/NAME.txt`). The same section may be used any number of times, in any stage. The goal is where the last line ends, so end with the straight to the goal (`run 300`). Lines starting with `//` are notes
- `sections/*.txt` a picture of a section. One character is 8px square
  - The bottom row of `=` is the floor, and its length is the section's width. Spaces in the floor row are pits (falling in is instant death). For a section that is only a pit, enclose both ends with `=`, like `=      =`
  - `#` is a platform, `P` is the mouth of a pipe (you grab the center of the character), and a space or `.` is nothing
  - A vertical run of `#` is one platform. If the neighboring column covers the same vertical range it is the same platform; if not, it is a separate one (where the step height changes). A `#` floating off the floor is a floating platform (an overpass, the roof of a split path)
  - Up to 26 rows above the floor (the top of the screen). Lines starting with `//` are notes

```
// Tall tower: hang from the edge, then drop
             ######
    ###############
###################
===================
```

Mistakes make the tests fail with the file name and line number. A section that nothing uses also fails.

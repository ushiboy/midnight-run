# Screens and game flow

Implemented in `wasm/src/game.rs` and `wasm/src/hud.rs`.

## Title

- At startup, and after GAME OVER or ALL CLEAR, you are on the title screen (MIDNIGHT RUN / PUSH START). ↑↓ picks the mode (below), and Start or A begins the countdown into stage 1. The chosen mode carries over to the next game

## Modes

Choose EASY, NORMAL, or HARD on the title (NORMAL at first). What differs is what happens when you land from more than 3 times your height, and that the danger-edge markers don't appear in HARD.

- EASY: you never go down. With a breakfall you roll and keep running; without one you only freeze
- NORMAL: the breakfall always works. With a breakfall you don't go down (without one you do)
- HARD: by the rules. You go down even with a breakfall. The danger-edge markers ([Stages](course.md#danger-edge-markers)) don't appear either

## Countdown

- Before you start running (when you press Start or A on the title, when you go on to the next stage, when you restart after going down), it shows the stage (STAGE 2) and counts 3, 2, 1, about 1 second each, and then GO! lets you run. While it counts you can't move and the time doesn't advance

## Pause

- During the game (including during the count), Start pauses. Everything stops (even the twinkling of the stars), and Start again resumes
- Pause doesn't work on the GAME OVER, STAGE CLEAR and ALL CLEAR screens

## Display at the top of the screen

- TIME: the time since the start of the stage (minutes'seconds"hundredths). Counts again from 0 on each stage and when you restart after going down. Stops at GAME OVER
- DIST: the farthest distance reached to the right of the stage's start point (24px = 1m). Counts again from 0 on each stage and when you restart after going down
- Hooded-face icons at the right end: lives (including the one you are playing now)
- FLOW ×N at the top left ([FLOW and feedback](flow.md))

## Ghost

- For each stage and mode, the run that cleared it in the best time is kept as a ghost (from GO, or from the restart after going down, to the goal). A clear in a better time replaces it; a slower one doesn't. EASY, NORMAL and HARD each have their own
- On the next run of that stage in that mode, the ghost runs behind the runner, half see-through and tinted blue, frame for frame as it ran: it stands where it started through the countdown, sets off at GO, and starts over from the beginning on a restart after going down. It makes no sound and has no FLOW effects
- It shows only during the countdown and the run, not on the title, GAME OVER, STAGE CLEAR or ALL CLEAR. Once it has passed the goal it is gone
- The browser keeps the ghosts. A ghost run on an earlier layout of the stage is not shown (changes to the movement keep it)

## GAME OVER, STAGE CLEAR and ALL CLEAR

- When lives reach 0 it is GAME OVER. After about 1 second Start goes to the title screen
- GAME OVER shows the stage, that stage's record (the farthest distance reached on any life and the time you got there; for equal distances, the faster one), MAX FLOW, and the mode
- Passing through a stage's goal gate is STAGE CLEAR. The time stops, and it shows the stage, its length and the time, MAX FLOW, and the mode. After about 1 second Start counts down into the next stage ([Stages](course.md#goal))
- Clearing the last stage is ALL CLEAR. It shows the time of each stage's clearing run, their TOTAL, MAX FLOW, and the mode. After about 1 second Start goes to the title screen
- Once Start is accepted (after that second), PUSH START blinks under the panel, as on the title screen
- MAX FLOW is the highest over the whole game, across stages

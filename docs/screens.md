# Screens and game flow

Implemented in `wasm/src/game.rs` and `wasm/src/hud.rs`.

## Title

- At startup, and after GAME OVER or STAGE CLEAR, you are on the title screen (MIDNIGHT RUN / PUSH START). ↑↓ picks the mode (below), and Start or A begins the countdown. The chosen mode carries over to the next game

## Modes

Choose EASY, NORMAL, or HARD on the title (NORMAL at first). What differs is what happens when you land from more than 3 times your height, and that the danger-edge markers don't appear in HARD.

- EASY: you never go down. With a breakfall you roll and keep running; without one you only freeze
- NORMAL: the breakfall always works. With a breakfall you don't go down (without one you do)
- HARD: by the rules. You go down even with a breakfall. The danger-edge markers ([Stage](course.md#danger-edge-markers)) don't appear either

## Countdown

- Before you start running (when you press Start or A on the title, when you restart after going down), it counts 3, 2, 1, about 1 second each, and then GO! lets you run. While it counts you can't move and the time doesn't advance

## Pause

- During the game (including during the count), Start pauses. Everything stops (even the twinkling of the stars), and Start again resumes
- Pause doesn't work on the GAME OVER and STAGE CLEAR screens

## Display at the top of the screen

- TIME: the time since the start (minutes'seconds"hundredths). Counts again from 0 when you restart after going down. Stops at GAME OVER
- DIST: the farthest distance reached to the right of the start point (24px = 1m). Counts again from 0 when you restart after going down
- Hooded-face icons at the right end: lives (including the one you are playing now)
- FLOW ×N at the top left ([FLOW and feedback](flow.md))

## GAME OVER and STAGE CLEAR

- When lives reach 0 it is GAME OVER. After about 1 second Start goes to the title screen
- GAME OVER shows that game's RECORD (the farthest distance reached on any life and the time you got there; for equal distances, the faster one), MAX FLOW, and the mode
- Passing through the goal gate is STAGE CLEAR. The time stops, and it shows 1000m and the time, MAX FLOW, and the mode. After about 1 second Start goes to the title screen

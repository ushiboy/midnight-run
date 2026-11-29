# FLOW and feedback

The heart of this game is "how long you can keep running without losing speed," and running well should feel good. This document collects the feedback mechanisms for that. Implemented in `wasm/src/game.rs`.

## How FLOW is counted

- Each time you do a move that keeps momentum (vault, perfect breakfall, fast climb, push-over, jumping from a pipe across to the far rooftop), FLOW goes up by 1, and FLOW ×N is shown at the top left (from 2). Each move is described in [Movement and fall rules](rules.md#advanced-moves-that-keep-momentum)
- A pipe counts when, after letting go with A, you end up at or above the height your feet were at when you let go (the far rooftop, etc.). Moving from pipe to pipe, or falling to the roof or floor below, doesn't count
- FLOW goes back to 0 when you are on the ground at a speed under 2.0 for more than 12 frames, or when you go down
- GAME OVER and STAGE CLEAR show that game's MAX FLOW

## Effects

- Each time FLOW goes up, a short two-note chime (B5→E6) plays, and the longer FLOW continues, the higher it climbs one note at a time up a major scale, do-re-mi… (up to the 13th note)
- Each time FLOW goes up (each time you do a move that keeps momentum), the body's outline glows like moonlight (about 0.5 seconds; a crisp line at first, breaking into dots as it fades)
- While your speed is 2.85 or more, or while you hold a speed of 2.0 or more with FLOW at 3 or more (including in the air), blue lines trail behind your back (below the shoulders) (fading in and out over about 8 frames)
- The faster you go, the more the camera shows ahead (24px toward where you face, 64px at top speed)
- Footsteps get a little higher the faster you go

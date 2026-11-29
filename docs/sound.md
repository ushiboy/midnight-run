# Sound effects

There is no BGM yet. The sounds imagine sneakers running on asphalt; each has 6 variations, and a different one plays each time (the pitch also shifts a little, so the same sound doesn't repeat). The sounds are synthesized from noise and the like, with no recorded material (`src/game/sfx.ts`). The game itself reports what happened and how strongly (`wasm/src/sound.rs`), and the page plays it (`src/game/sound.ts`).

| Sound | When it plays |
|---|---|
| Footstep | Each time a foot lands while walking or running. Stronger and a little higher the faster you go. Also when your feet land after finishing a climb or a vault |
| Takeoff | Jump, wall kick |
| Landing | Strength according to the height fallen |
| Heavy landing | When you crouch to absorb with a breakfall, and on a hard landing without a breakfall |
| Roll | When you roll with a breakfall |
| Skid | When you suddenly turn around while running |
| Going down | When you fall from too high. Also, quieter, when you fall into a pit in the floor |
| Grabbing an edge | The sound of a palm slapping concrete. When you grab an edge, when you start hanging from an edge, when you put your hands on a low step, when you cling to a wall, when you put a hand down in a vault |
| Grabbing a pipe | The sound of a palm striking an iron pipe. The gripping hand cuts the ring short. Its strength changes with the momentum you leapt on with |
| Sliding down | The whole time you are clinging to a wall and sliding down. Its strength changes with speed, and it doesn't play when you are still |
| Whoosh | When you are swinging on a pipe and your body passes quickly through the bottom of the swing. Stronger the faster |
| Count | A short 880Hz beep for 3, 2, 1 before the start, and a high, long 1760Hz beep for GO! (also the same sound as GO! when you reach the goal). The beeps play without changing pitch |
| Start / pause | A short beep rising twice when you press Start on the title, and when you pause or resume |
| Mode select | The same beep as the count, quieter, when you change the mode with ↑↓ on the title |
| FLOW | The two-note chime when FLOW goes up ([FLOW and feedback](flow.md)) |

Sounds are panned a little left or right to match their position on screen. They can be muted with the sound button at the top right of the screen on PC, or with the ♪ button at the upper left of the D-pad on smartphones (the browser remembers it).

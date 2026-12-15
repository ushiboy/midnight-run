# Movement and fall rules

The numbers are in `wasm/src/player.rs`.

## Falls and breakfalls

- The player is 40px tall. Fall height is measured from the highest point of the jump
- Up to 60px (1.5 times) you can land without doing anything. But on landings over 16px, unless it is a perfect breakfall, your knees sink for a moment and your speed drops to 85%
- 60–120px needs a breakfall. If you are running you roll forward; if you are slow you crouch to absorb it. Without a breakfall you freeze from the hard landing
- Over 120px (3 times) you go down even with a breakfall (for what happens after, see [When you go down](#when-you-go-down); it differs by mode: [Modes](screens.md#modes))

## Running and jumping

- The faster the run-up, the higher you can jump (up to about 44px)
- After stepping off an edge, you can still jump for 6 frames

## Grabbing and climbing

- A low step 24–44px high is too low to hang from, so you put your hands on the edge with your feet still on the ground (automatically when you slide down a wall, or with ↑ in front of the step). ↑ climbs straight up; ↓ or the opposite direction lets go
- From a platform too high to jump off, press ↓ at the edge to hang, then let go; this cuts the fall height by 44px

## Pipes

- A pipe is a tube coming down from above that bends toward you, and you grab its mouth, which faces the front. When your hands pass the mouth's height you grab it automatically (even on the way up in a jump). You reach it within 20px left or right of the mouth, and then you start already swung at an angle by how far off you were (your hands are always behind the mouth, and the mouth is drawn in front of the body). The momentum you ran in with becomes the swing
- On a pipe you sway like a pendulum; pushing ←→ toward the direction you are swinging makes the swing bigger (it doesn't work while you are swinging wide)
- Letting go of a pipe with A sends you flying forward and up in the direction you are swinging. The bigger the swing, the farther; letting go while your body is still behind the pipe sends you closer

## Walls

- Hitting a wall sideways in the air makes you cling to it automatically. You slide down slowly, and while sliding the fall height is measured afresh. Your hands come off after about 0.6 seconds. Pressing ↓, or holding the direction away from the wall for about 10 frames, also lets go
- While clinging, the opposite direction + A kicks off the wall, turning you around and jumping diagonally up (pressing A first is also accepted within 6 frames; without a direction you don't jump). In a narrow gap you can climb by kicking off the left and right walls in turn

## Advanced moves that keep momentum

A successful perfect breakfall, vault, fast climb, or push-over raises [FLOW](flow.md) by 1. For pipes, FLOW goes up when, after letting go with A, you land or grab an edge at or above the height your feet were at when you let go (this is what happens when you cross to the far rooftop; moving from pipe to pipe or falling down doesn't count).

- Perfect breakfall: press B within 3 frames of landing and you roll without losing speed (if you crouch, you get up sooner). On 16–60px landings too, your knees don't sink and you keep your speed. If you mash B (within 20 frames of the previous press) you still breakfall, but it isn't perfect
- Vault: while running at a speed of 2.4 or more, press A no later than 24px before a step 16–56px high to put a hand down and spring onto the step, keeping 95% of your speed
- Fast climb: grab an edge with the momentum of a jump at a speed of 2.0 or more, or of running off an edge (without clinging to a wall), and press ↑ within 8 frames to climb at twice the speed and start running at a speed of 2.0
- Push-over: press A in the second half of a climb (after 60%) to push up over the top at once and start running at a speed of 2.2
- While hanging, letting go with the direction away from the wall pushes you off the wall (speed 1.4). Breakfall on landing and you roll and keep running
- When you jump off a pipe and land, the momentum of the jump carries over as running speed

## Pits

- Falling into a pit in the floor is instant death in every mode (you lose a life, the same as going down). You disappear off the bottom of the screen and restart after about 1 second

## When you go down

- Going down costs one life, and you restart from the start of the stage you are on. You start with 3 lives, and at 0 it is GAME OVER (`wasm/src/game.rs`)
- Restarts also begin with the 3, 2, 1 countdown ([Screens and game flow](screens.md))
- Going down exactly by the rules is HARD mode. In NORMAL you don't go down if you breakfall, and in EASY you only freeze even without a breakfall and don't go down ([Screens and game flow](screens.md#modes))

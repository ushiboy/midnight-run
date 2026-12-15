# Concept

## Overview

A side-scrolling action game about free-running through a city at night. Through actions such as running, jumping, dropping down, grabbing, and climbing, the player aims to reach farther distances in faster times.

## Heart of the game

How long you can keep running without losing speed. Make running well feel good.

- For movements and obstacles, offer a "hard but fast" way next to the "safe but slow" one ([Movement and fall rules](rules.md#advanced-moves-that-keep-momentum))
- Make it visible and audible that you are keeping your speed ([FLOW and feedback](flow.md))
- Lay out the course so that running well lets you clear it in rhythm without stopping ([Stage](course.md))

## Basic play

- The longer the run-up, the higher you can jump
- When you drop down, you can soften the impact with a breakfall or by absorbing it with your legs
- Falling from more than 3 times the player's height can't be softened and costs a life
- When you lose a life, you restart from the start of the stage, not from where you were
- You have 3 lives; using them all up is game over

## Controls

- Keep it simple: the D-pad, the A button to jump, and the B button to breakfall
- Grabbing happens automatically depending on the situation, and climbing is also done with the D-pad

## Look and presentation

- Controls and look are modeled on the SNES (Super Famicom)
- The game is a run of short stages that get harder one after another
- Each stage is a side-scroller going left to right, but you can also go back to areas on the left
- The player character's movement should be realistic and human

## Technical direction

- The game itself is written in Rust and runs as WebAssembly
- Screen elements outside the game are made with TypeScript and React, handled by Vite
- Make it a PWA so it can be played offline
- On mobile, show a virtual gamepad so it can be played without a keyboard or gamepad
- For structure and such, refer to [ushiboy/survival](https://github.com/ushiboy/survival), an implementation of a SNES-style action RPG

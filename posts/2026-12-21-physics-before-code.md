---
title: The physics comes before the code
summary: The space game starts with a design, a physics reference and a plan. It has no game code yet.
project: Untitled space game
written: 2026-12-28
---

The repository started on 2026-12-13. The design work started on 2026-12-21.

## A reference for the physics

The game must use real physics, so the formulas come first. One document gives the formulas for orbits, burns, launch from a rotating Earth, rendezvous and transfer to the Moon.

One result is a rule for the simulation. A craft that coasts follows the exact orbit formula. A craft under thrust moves in fixed steps. Coasting is therefore exact at any speed of time, and the steps are necessary only during a burn.

## One language

The first scaffold used the script language of Godot. The design replaced it with Rust for all game code. Godot supplies the picture, the sound and the input. The simulation does not depend on the engine and can run in tests without a window.

## Next

The first work is not the game. It is the build, the checks and the rules that all later code must obey.

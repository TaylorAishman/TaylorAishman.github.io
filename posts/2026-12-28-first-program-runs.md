---
title: The first program runs in the simulation
summary: A typed program now runs in an empty world, and the world saves and loads. There is nothing to play yet.
project: Untitled space game
---

In this game, the player acts only through programs. The first complete path through the code is therefore a program, not a spacecraft.

That path now works in the tests:

1. The game loads its rules, Earth and the Moon from data files.
2. A typed program runs in the simulation, with a limit on its work.
3. The game saves the state and loads it again.

The game itself opens a window that shows only its title.

## Same inputs, same result

The simulation advances in ticks of 1/64 s. The design rule is that the same start, seed and inputs give the same state on every computer. Saves, replays and tests all depend on this rule.

## Progress

The plan for the first three milestones has 863 steps. On 2026-12-27, 263 were complete. Of these, 145 set up the build, the checks and the design rules.

| Milestone | Steps | Complete |
| --- | --- | --- |
| Foundations | 524 | 263 |
| First flight | 211 | 0 |
| Vertical slice | 128 | 0 |

## Next

The work in progress is the program language, protection against damaged save files, checks of the game data and the interface theme. Physics, craft design, sound and the 3D view are designed, but that work has not started.

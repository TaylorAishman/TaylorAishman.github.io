---
title: The build enforces the design
summary: Automatic checks now protect the design rules of the space game, before the first feature.
project: Untitled space game
written: 2026-12-28
---

The first complete part of the game is the set of checks. It has no feature that a player can see.

A design rule that exists only in a document is easy to break. Each of these rules is now a test that reads the source code:

- The simulation cannot use the engine, the clock or the file system.
- Each crate can depend only on the crates in an approved list.
- Unsafe code can exist only in approved files.
- Physical constants are defined in one place.
- Interface colors come from the design system, not from the code.

Most of these tests have examples that break the rule on purpose. They prove that the test can fail.

The same commands run on the development computer and in CI. Another set of scripts makes the export packages and checks their contents.

## Next

The next part is a thin path through the full program: start the game, run one program, save and load.

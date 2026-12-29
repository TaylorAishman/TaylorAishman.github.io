---
title: A watchdog for long runs
summary: Version 0.9.0 finds agents that stop responding, slows down near a usage limit and shares build files.
project: agent-devkit
version: 0.9.0
written: 2026-12-28
---

Long runs showed problems that short runs do not: an agent that stops responding, a usage limit in the middle of a step and a full disk.

## Changes

- **Watchdog.** The pipeline records when each agent was last active. It stops an agent that stalls and starts the action again, one time. After a second stall, it sets that chain aside and continues with the others.
- **Pacing.** Near the usage limit, fewer chains start. At the limit, the run pauses until the limit resets.
- **Disk.** Builds share a compiler cache. The pipeline removes a worktree when its chain merges, and holds new chains when the disk is almost full.
- **Plan check.** The plan check can reject a long chain with independent steps, because those steps could run in parallel.

Version 0.8.0, on the same day, added an optional memory. Decisions from one project can become evidence for the next design. A person must accept each entry.

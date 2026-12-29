---
title: Plans become chains of small commits
summary: Version 0.5.0 replaces tickets and pull requests with short chains of commits that can each be reverted.
project: agent-devkit
version: 0.5.0
written: 2026-12-28
---

The first version of agent-devkit, one day earlier, used GitHub issues and pull requests. Version 0.5.0 replaces them.

## Chains

A plan is a set of chains. A chain is a short line of steps with its own branch and its own git worktree. Each step is one commit that passes its checks alone, so each step can be reverted alone. Chains that can run at the same time do not share files.

Git holds the progress. A step is complete when its commit exists. No other record can disagree with it.

## Tests from the specification

One agent writes the acceptance tests of a step from the requirements, before the code exists. A different agent writes the code and cannot change those tests. A third agent reviews the finished chain and has not seen the earlier conversation.

## Undo, not approval

Work that passes each gate merges automatically. A summary then gives the exact command to revert each step. The pipeline stops only for a decision that it cannot make.

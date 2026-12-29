---
title: A reference model before the kernel
summary: Omnia is in the design stage. A small model of its core rules exists and passes 109 tests.
project: Omnia
---

Omnia is a planned kit for AI agents. The design runs each agent in a virtual machine. A small program outside it, the kernel, controls each effect that an agent can have: a model call, a use of budget or a change to the main branch.

The kernel does not exist yet. The first milestone has a draft specification and a reference model in Rust.

## What the model is for

The model has no input or output, no clock and no dependencies. It applies one command at a time to a state in memory. Later, the kernel must give the same state as the model after each step. A difference shows an error in one of them.

## What it checks

- An action is in the log before it occurs, so a crash cannot hide it.
- Each action reserves its budget before it starts. At the limit, the kernel refuses the action.
- Two agents cannot hold a claim on the same files at the same time.
- Code lands only with evidence for that exact version.

The tests include random sequences of commands with crashes and restarts. After each step, a replay of the log must give the same state. All 109 tests pass.

## Next

The specification is a draft and has open questions. The answers come before the kernel code. The model and the design documents are not in the public repository yet.

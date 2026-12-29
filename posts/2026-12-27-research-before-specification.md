---
title: Research before the specification
summary: Omnia starts with 14 studies, 18 recorded decisions and a draft specification.
project: Omnia
written: 2026-12-28
---

Omnia is a planned kit for AI agents. The project started on 2026-12-27 with a question: which parts must be written new, and which parts can be used as they are?

## The studies

Fourteen studies cover the layers of such a system. They include virtual machines, storage, version control, builds, recovery, security and proofs of correctness. Six more examine the open points in the source code of existing projects.

## Results

- The first milestone uses existing virtual machine monitors. A new one comes later.
- Agents have no direct network access. Each request goes through one controlled path.
- One log records each event in order. The state of the system must follow from that log alone.
- Tests run in a separate virtual machine from the agent that wrote the code.

Each of the 18 decisions has a short record with its reason.

## Next

The next step is a draft specification of the first milestone and a small model that tests it.

---
title: Version 1.0.0 adds a factory engine
summary: A program can now run the full pipeline without a chat session. Acceptance tests must fail before the code exists.
project: agent-devkit
version: 1.0.0
---

agent-devkit turns a goal and reference documents into tested, reviewed and merged code. Until this release, a Claude Code session controlled the work. Version 1.0.0, released on 2026-12-21, adds a second controller: a Python program that uses only the standard library.

## Why a program

A session is a language model, and a long run gives it many opportunities to miss a rule. The engine makes the same decisions each time. Agents still write and review the code. The engine decides what runs next, which checks apply and what can merge.

The engine can use a different agent for each role. For example, a model from one company can review the code from another.

## Stricter gates

- The acceptance test of a step must fail before the code exists. If it passes too early, it proves nothing, and the step is rejected.
- With the CI gate on, only the exact commit that CI tested can land.
- A merge queue tests a group of changes together. If the group fails, the queue finds the change that caused it.

## Next

Version 1.0.1 is in development and is about runs that nobody watches. A usage limit, a network failure or a full disk must pause or stop the run cleanly, and must not lose work.

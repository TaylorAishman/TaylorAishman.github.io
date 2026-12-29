---
title: One command runs the pipeline
summary: Version 0.7.0 joins design, build, review and merge, and makes agents cite their sources.
project: agent-devkit
version: 0.7.0
written: 2026-12-28
---

Until this version, each stage had its own command. Now one command runs them all, from the goal to merged code. A script reads the state from git and prints the next action. The session does that action and keeps no state of its own.

## Reference digest

A project can have long reference documents: papers, standards and data sheets. An agent that reads all of them for each step uses much of its context and can miss details.

A new stage reduces each document to short items. Each item has an ID and its location in the source. A second agent compares the items with the original. Later agents read only the items that their step cites.

## Standards and guardrails

The design now also contains coding standards. Each rule states how it is enforced: by the compiler, a linter, a test or a review. The first chain of a project builds these checks, before any product code.

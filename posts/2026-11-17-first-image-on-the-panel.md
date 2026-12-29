---
title: The panel shows its first image
summary: The plan has 103 tasks. The first full frame takes 4.7 seconds to appear.
project: ESP32-DesktopTerminal
written: 2026-12-28
---

The brief is now a set of requirements, an architecture and a plan of 103 small tasks. The plan states which tasks depend on others, so independent parts can continue in parallel.

## On the bench

The driver sent a test pattern to the panel: a border, blocks in three corners and a checkerboard. The orientation and the polarity were correct. A full refresh takes approximately 4.7 seconds.

The firmware then started on the board. It draws its own splash screen and has 222 KB of free memory after that.

Over Wi-Fi, the board got an answer from all three web services through HTTPS. During these requests, free memory decreased to 84 KB. The requirement is a minimum of 40 KB.

## On a PC

The four pages render in a simulator. CI compares each one with a stored image. This finds a layout error without a flash of the device.

## A limit that sets the design

The free plan of the news service permits 100 requests in a day. The scheduler calculates its intervals from such limits: one news request each 16 minutes, and each of the four topics each 64 minutes.

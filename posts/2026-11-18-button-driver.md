---
title: The button driver is ready
summary: The driver filters contact bounce and separates short presses from long ones.
project: ESP32-DesktopTerminal
written: 2026-12-28
---

The driver reads the four buttons each 10 ms. A level must stay the same for 30 ms before it counts, which removes contact bounce. A press shorter than one second is a short press. At one second, the driver reports a long press immediately.

The events go into a queue. A separate thread moves them to the main loop of the firmware.

## Test status

The test on the board used no buttons, because they were not connected. The pins stayed at the correct level, and no false events occurred in 3 seconds. A test with real presses remains.

## Next

The main loop must use these events to change the page.

---
title: All four pages render on a PC
summary: 82 of 103 planned tasks are done. The pages, the drivers and the data code exist. The work that connects them on the device remains.
project: ESP32-DesktopTerminal
---

![The home page of the terminal: weather, headlines and four market prices, in black and white](/media/desk-terminal-home.png)

This is the home page as the PC simulator draws it. The weather, headlines and prices are sample data.

## What works

- **Pages.** Home, weather, news and finance each have a layout, with loading, stale and error states. CI compares each page with a stored image, pixel by pixel.
- **Drivers.** The C layer controls the panel, buttons, Wi-Fi, HTTPS, clock and storage. Safe Rust wrappers cover these functions.
- **Data.** The code that reads the weather, news and price services is written. It spaces the calls to stay below the limit of each service.
- **Tests.** 187 tests pass on a PC.

On the device, the firmware starts and shows a splash screen. The code that reads the buttons is written, but its last recorded test was before the buttons were connected.

## What remains

The next task is the loop that changes the page when a button is pushed. After it come the refresh rules for the panel, the network supervisor and live data.

Memory is an open question. The ESP32 has approximately 520 KB of SRAM, and one full frame of the panel uses 48,000 bytes. One planned task measures the memory with the network active.

The plan ends with a long test on the device, a wiring guide and version 1.0.

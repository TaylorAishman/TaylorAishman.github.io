---
title: A desk terminal with four buttons
summary: The project starts with a one-page brief: an e-ink panel, an ESP32 and four pages.
project: ESP32-DesktopTerminal
written: 2026-12-28
---

The first files in the repository describe a small terminal for a desk. It has a 7.5-inch e-ink panel, an ESP32 driver board and four buttons. Each button opens one page.

| Button | Page | Content |
| --- | --- | --- |
| 1 | Home | Highlights from the other pages |
| 2 | Weather | Daily and hourly forecast |
| 3 | News | US and world news, finance, technology |
| 4 | Finance | Prices of a few index funds |

## Rules from the brief

- The application is in Rust. A thin layer in C controls the hardware, to keep unsafe Rust to a minimum.
- One scheduler makes all calls to the web services. A config file sets the limit of each service.
- The pages read from a data model. They never call a service.
- An error must not lock the device, and its message must help to correct the problem.
- Keys and Wi-Fi passwords stay in a file that git ignores.

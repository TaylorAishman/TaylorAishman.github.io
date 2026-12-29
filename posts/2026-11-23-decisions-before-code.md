---
title: Decisions before code
summary: The trading platform starts with a source brief, a list of fixed decisions and a plan.
project: AlgoTradingPlatform
written: 2026-12-28
---

The project started on 2026-11-21 with no code. The first two days produced a brief, a literature review and a design.

## Fixed decisions

| Topic | Decision |
| --- | --- |
| Language | Rust |
| Engine | Written for this project |
| Broker | Alpaca, paper account only |
| Database | SQLite |
| First strategy | Time-series momentum |
| Real money | Out of scope |

Time-series momentum compares an instrument with its own past. If it did better than cash in the last 12 months, the strategy holds it. If it did worse, the strategy sells it short. The method comes from Moskowitz, Ooi and Pedersen (2012).

## Facts with a confidence label

The brief separates facts that were read in the primary source from facts that were not. A fact without that label must be checked before the code depends on it.

## Next

The plan divides the work into small steps. The first code is the workspace, the money types and the trading calendar.

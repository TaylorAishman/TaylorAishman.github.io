---
title: The first complete run, on a mock broker
summary: A paper session runs from end to end against a local imitation of the broker, with 1,446 tests.
project: AlgoTradingPlatform
written: 2026-12-28
---

Two days after the first code, one command runs the full daily cycle. It loads data, settles fills, compares the account with the ledger, makes a decision and sends orders. All of this runs against a local server that imitates Alpaca. The tests send no order to the real service.

## Order safety

- An order needs a permit, and only one part of the code can issue it. The permit is valid for that order only.
- The program writes each order to the database before it sends it. If a run stops in the middle, the next run finds the order at the broker and does not send it again.
- A difference between the ledger and the broker stops all trading.
- The owner sets the operating stage in a file outside the repository. The program can read this file but cannot change it.

## Two calculations

The backtest engine processes events one at a time. A second, simpler program calculates the same result in a different way. With no costs, the two must agree exactly. With costs, they must agree to one cent.

## Next

A review found gaps in the specification. Those corrections come before the first real paper order.

---
title: Paper trading starts
summary: The platform starts on a paper account after an audit and tests against real broker responses.
project: AlgoTradingPlatform
written: 2026-12-28
---

Paper trading started on 2026-12-03 with the time-series momentum strategy and 50 stocks. The account holds no real money.

## The audit

Before the start, an audit examined each source file. Two examples of what it found:

- The code ignored the request limit in the config file and used a fixed number.
- The check for missing prices looked only at raw prices. A symbol with no adjusted price could get a target of zero, and the program would close its position with no warning.

Each finding became a requirement with a test.

## Real responses

Until this point, the tests used responses that were written by hand. A new read-only command records real responses from the paper account and removes keys and account numbers. The parsers and the mock broker are now tested against those records.

## What comes next

The strategy makes a new decision once a month. A sign-off needs a minimum of 63 sessions, 3 rebalances and 30 fills. It judges if paper trading matches the backtest engine. It does not judge profit.

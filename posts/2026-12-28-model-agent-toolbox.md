---
title: A local model that uses strategies as tools
summary: The platform now ingests news and filings, holds 16 strategies and records the proposals of a local model.
project: AlgoTradingPlatform
---

The first version of the platform traded one strategy, time-series momentum. In December, the code grew in three areas: data, strategies and a model agent. The ingestion and the agent are off by default.

## Data

The platform can now poll sources for headlines, filings, fundamentals and economic series. The config file describes each source, so a new source needs no new code. Each record keeps the time at which it arrived. A backtest or a model can therefore read only what was known at that moment.

## Strategies

The registry has 16 strategies. They include trend, cross-sectional momentum, equal risk contribution, pairs, gross profitability, changes in filing text and news sentiment. Most come from published papers. A backtest can run each of them. If a strategy trades single stocks, its results have a survivorship-bias label.

## Agent

The agent is a language model on the local computer. The platform refuses an endpoint that is not on that computer.

1. The platform collects the prices, documents and features that are known at one moment. This set is a bundle.
2. The model reads the bundle and can call the strategies as tools.
3. The model proposes an allocation. The platform checks the proposal and stores it.

The score of the agent uses only sessions after its proposals, and compares them with baselines. A model can remember the past from its training data, so a normal backtest of a model proves little.

A proposal does not trade by itself. The owner must select the agent as the strategy and put it on the allowlist. The normal risk checks then apply to its orders.

## Open items

- The daily mutation tests reach the 6-hour limit of GitHub Actions and stop before they finish. They must be divided into smaller jobs.
- Intraday strategies are a later phase.
- This post gives no trading results. Paper trading started on 2026-12-03, and a few weeks of data cannot show an edge.

# Jane Street — trading (agent draft)

[DRAFT — public-knowledge synthesis, cutoff 2025. Strategy specifics
are proprietary; this page covers only what is public.]

## Markets

US equities, ETFs (the flagship), options, futures, fixed income,
currencies, crypto (via Jane Street Digital Assets). Global sessions:
NYC, London, Hong Kong, Amsterdam, Singapore.

## Strategy classes

- **Market making**: the core — continuous two-sided quoting, the
  largest US ETF liquidity provider. Edge: inventory management,
  modeling of adverse selection, speed + consistency.
- **Arbitrage**: ETF vs constituent baskets, cross-venue, cross-asset
  relative value.
- **Statistical/quantitative strategies**: shorter-horizon signals
  alongside the market-making core.
- **Longer-horizon positions**: balance-sheet trades, structural
  positions held at the firm level.

## Infrastructure edge

- Colocation + FPGA feed handlers at major venues (standard for top
  HFT).
- The differentiator per their own material: *reliability and risk
  consistency* — being there in dislocated markets (they famously
  traded through 2008, the flash crash, and COVID volatility while
  others pulled quotes).
- Compensation data (public reporting): 2024 net trading income
  reportedly ~$50B+ (press figure, medium confidence — private firm).

## Risk systems

- Independent risk layer: hard position/exposure limits enforced
  outside strategy code.
- Real-time cross-desk aggregation; automatic de-risking on limit
  breach.
- Kill switches at venue gateways — a strategy can be halted without
  touching the firm's other desks.

## What to benchmark

1. Their ETF market-making playbook (if we build any liquidity/
   execution tooling).
2. Simulation-before-capital as a deployment model (mirrored in our
   gate policy).
3. Risk enforcement independent of strategy code (mirrored in our
   ResourceGovernor placement).

## Sources

- Press coverage: Bloomberg/FT profiles (accessed via agent knowledge,
  cutoff 2025; figures medium confidence)
- SEC/FORM ATS-P filings (market-making registrations, public)
- Firm statements on markets (janestreet.com, public)

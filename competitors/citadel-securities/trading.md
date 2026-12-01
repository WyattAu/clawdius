# Citadel Securities — trading profile (agent draft)

[DRAFT — agent-generated from public sources, accessed 2026-12-01.
Unverified claims marked.]

## Markets

US equities, ETFs, listed options (dominant), US Treasuries and repo,
interest-rate swaps, FX, corporate credit, plus European equities
operation. ~1,800 people running this across US/Europe/Asia.

## Strategy classes

- **Wholesale market making / internalization.** The core economic
  engine: buy retail order flow from broker-dealers (payment for
  order flow), internalize against the NBBO, capture spread + PFOF
  with adverse-selection advantages (retail flow is historically less
  informed than institutional flow). This is the position Gensler's
  SEC was scrutinizing when citing 40–50% retail concentration at one
  firm (Mar 2021).
- **Exchange market making.** NYSE DMM obligations — quote
  maintenance and auction management for the largest DMM footprint,
  a hybrid human+machine floor business.
- **Electronic institutional market making.** Low-touch, algorithmic
  two-way pricing across the product lines — the "Amazon of finance"
  flow business.
- **High-touch / risk pricing.** New since 2024-25: voice execution
  and block risk pricing in equities, options, and credit — hiring
  bank veterans to do it.

## Infrastructure edge

- **Custom silicon.** Own-manufactured microchips in the options
  quoting path, stated as a response to 45B quotes/day (company via
  IFR, 2025). This is the headline edge claim; chip type and latency
  gains unpublished.
- **Feed duality.** SIP vs direct depth-of-book feed comparison is
  in their documented order handling (SEC 2017 order describes it as
  the trigger condition for two strategies) — reading consolidated
  and proprietary feeds simultaneously and acting on inter-feed
  spreads. Standard for the tier, but here evidenced in a legal
  document rather than marketing.
- **Capacity.** 3× previous-record headroom doctrine (COO Culek,
  2025); ~$1.4T single-day Treasury volume absorbed Apr 2025.
- **Latency.** Never quantified publicly. Market share at this level
  implies top-tier feed handling. [DRAFT — unverified]
- **24/5 overnight session** (2025) — global-hours infrastructure as
  a product differentiator against banks.

## Risk systems

- Broker-dealer regulatory floor: pre-trade risk controls and market
  access rules (SEC 15c3-5), position/reporting books-and-records.
  [industry-standard inference]
- Independent operation from Citadel LLC enforced by information
  barriers; the firm states it executes no hedge-fund trades.
  Barriers untested by independent investigation [critics, medium
  confidence].
- No public disclosure of internal VaR/limits architecture. [known
  unknown]

## Conduct record (material to any comparison)

- $22.6M (SEC 2017, retail order pricing disclosure), $3.5M (SEC
  2018, trade reporting, admitted), $7M (SEC 2023, short-sale
  mismarks via coding error), ~$1M FINRA 2020 cluster, $700K FINRA
  2020, $97M China CSRC 2020. 76 FINRA BrokerCheck regulatory
  disclosures 2006–2026 (counted by Known Quantity LLC analysis,
  Nov 2026). No conviction of individuals; all resolved as entity
  settlements.
- During GameStop (Jan 2021): Robinhood's primary market maker while
  affiliated-name hedge funds held GME shorts — the episode that made
  the two-firms distinction a national news item (see README.md).

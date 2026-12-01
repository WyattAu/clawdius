# Citadel Securities — HFT wholesale market making (agent draft)

[DRAFT — agent-generated from public sources, accessed 2026-12-01.
Unverified claims marked. Verify against citadelsecurities.com, SEC
orders, and IFR/Bloomberg reporting before relying on specifics.]

## Identity

**Verdict first**: the largest equities and options market maker in the
US, and arguably the world's most commercially successful pure
technology-driven market maker — a ~1,800-person firm out-trading
European banking giants. One in four US stock trades touches their
platform (company-reported ~23%+ of US equity volume, ~35% of US-listed
retail volume). Engineering is the product: they state they
manufacture their own custom microchips to sustain 45 billion options
quotes/day.

**Why a benchmark**: proof that a financial firm can run like a
hardware-adjacent infrastructure company — extreme scale, tiny
headcount, capacity engineering as an explicit discipline (systems
sized to 3× the previous volume record). The anti-Jane-Street model:
no OSS, no publishing of the engineering system, opaque by design —
but the market-facing reliability record is public and excellent.

## Citadel LLC vs Citadel Securities — the distinction

The single most common confusion in this space. Two separate and
distinct firms sharing a founder, a brand, and a Miami HQ:

| | Citadel LLC | Citadel Securities |
|---|---|---|
| What | Multi-strategy hedge fund / alternative investment manager | Market maker & broker-dealer |
| Founded | 1990 (as Wellington Financial Group) | 2002 (options-market-making offshoot) |
| Regulator | SEC as investment adviser | SEC as broker-dealer + FINRA |
| Scale | ~$77B AUM (Jan 2026), 3,100+ staff | ~1,800 staff, $12.2B trading revenue (2025) |
| Model | Investor capital, net returns | Own capital, spread + payment for order flow |
| CEO | Ken Griffin (founder, CEO, Co-CIO) | Peng Zhao (since Jan 2017) |

- Griffin owns ~85% of Citadel LLC and majority-owns Citadel
  Securities; both HQ in Miami (Citadel Securities moved from Chicago
  in 2022).
- Company statements (repeated under regulatory pressure, e.g. during
  the GameStop episode): the two operate independently and Citadel
  Securities executes no trades on behalf of the hedge fund. The
  Chinese walls are regulatory information barriers, untested by
  independent investigation [critics' view — medium confidence].
- Citadel Securities took its first outside money in Jan 2022:
  $1.15B from Sequoia and Paradigm at a $22B valuation.
- This directory benchmarks **Citadel Securities** (the market maker).
  Citadel LLC's hedge-fund engineering is a separate analysis.

## Scale (sourced)

- $12.2B trading revenue 2025 (record, +25%); $9.7B 2024; ~$4.3B Q1
  2026 alone (Bloomberg).
- ~1,800 employees; ~1 in 6 holds a PhD, including the CEO.
- ~23%+ of US equity volume, ~35% of US-listed retail volume, >30% of
  US listed options volume, 45B option quotes/day (all
  company-reported).
- Largest NYSE designated market maker; ~$23T US Treasuries traded in
  2025 (~$92B/day); absorbed ~$1.4T gross Treasury volume in a single
  day (Apr 2025).

## Code quality system

See [code-quality.md](code-quality.md). Short form: regulatory-driven
controls, capacity engineering as doctrine, near-zero public evidence
of the internal SDLC. GRADE: B.

## Architecture and trading

[architecture.md](architecture.md), [trading.md](trading.md).

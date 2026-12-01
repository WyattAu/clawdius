# Citadel Securities — architecture (agent draft)

[DRAFT — agent-generated from public sources, accessed 2026-12-01.
The firm publishes almost nothing about its stack; most of this file
is inference from company statements, SEC orders, and industry
norms. Unverified claims marked.]

## Systems architecture

**Verdict first**: a globally distributed electronic market-making
platform whose load profile is dominated by quote generation (45
billion options quotes/day) and retail order internalization. The one
publicly confirmed exotic choice is custom silicon — they state they
manufactured their own microchips because off-the-shelf hardware could
not keep pace with their options quoting volume (IFR, 2025). That
places them in the rare tier of trading firms doing their own ASIC/FPGA
hardware design.

## What is publicly known

- **Custom silicon in the hot path.** "A feat that forced it to
  manufacture its own bespoke microchips to keep pace" — 45B options
  quotes/day (company via IFR, 2025). Type of chip (FPGA vs full ASIC)
  not specified publicly.
- **Capacity engineering doctrine.** COO Matt Culek: systems are built
  to handle three times the previous record volume as a minimum
  standard (IFR, 2025). Evidence of doctrine in action: record
  Treasury volumes handled through Covid 2020, SVB collapse 2023, and
  "liberation day" Apr 2025 with no reported platform outages.
- **Global 24/5.** Launched round-the-clock (5 days/week) equities
  trading in 2025; operations across US, Europe, Asia.
- **Feed-handling architecture (from SEC order, 2017).** The FastFill
  order shows their engine comparing the consolidated SIP feed against
  direct exchange depth-of-book feeds and acting on inter-feed
  discrepancies — i.e., multi-feed, latency-aware order handling was
  in production at least a decade ago.
- **Exchange floor presence.** Largest NYSE designated market maker
  (DMM seat business acquired with the 2016 Knight Capital deal).

## Inference (industry norms — unverified)

- Colocation in exchange datacenters (NYSE/ICE, Nasdaq, CME) and
  microwave/laser links on latency-sensitive routes — universal among
  top-tier market makers, never confirmed by the firm. [DRAFT —
  unverified]
- Risk/limits layer enforcing pre-trade position and exposure limits
  at the platform level (broker-dealer market-access rules, e.g. SEC
  Rule 15c3-5, require it by law). [industry-standard inference]
- Internalization engine: retail order flow from broker-dealer
  clients (~35% of US-listed retail volume) priced against the NBBO
  with price improvement; the payment-for-order-flow economic model.

## Stack (agent knowledge — all unverified)

- Low-latency systems in C++, supporting infra in Java/Python, FPGA
  development in-house — consistent with their job postings.
  [DRAFT — unverified]
- Research/quoting-model toolchain in Python adjacent to the C++
  execution core; quantitative researchers (~1 in 6 of the firm holds
  a PhD) own pricing models separate from infrastructure engineering.
  [DRAFT — unverified]
- No public OSS footprint, no published engineering blog. Zero
  external visibility into frameworks, VCS, CI. [confirmed absence]

## Latency/perf budgets

- No public figures. What is public: quote *volume* (45B/day) and
  *capacity headroom* (3× record) are the stated engineering budgets —
  this firm optimizes for throughput and reliability more visibly than
  for headline microseconds. Latency remains a competitive input
  (see the 2017 SIP-vs-direct-feed finding) but is never quantified.
  [medium confidence on framing]

## Data flow (inferred from order-handling evidence)

```
exchange feeds (SIP + direct depth-of-book) ─┐
retail order flow (broker-dealer clients)  ──┼─► feed/order handlers
                                             │     (custom silicon)
institutional flow (e-trading, voice)      ──┘          │
                                                    decision engines
                                                          │
                              quoting (45B options quotes/day)
                              internalization vs NBBO
                              execution / routing
                                                          │
                                 risk limits, position, P&L layer
```

[diagram is inferred — order of components and the risk layer are
industry-standard; only feed duality and quoting scale are sourced]

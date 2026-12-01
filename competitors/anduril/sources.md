# Anduril — sources (accessed 2026-12-01)

All sources below were retrieved live on 2026-12-01 via web search
during this draft (not model-memory). Confidence per the house policy:
high = primary/company-official; medium = independent analysis or
press; low = excluded.

| # | Source | Used for | Confidence | Access date |
|---|---|---|---|---|
| 1 | anduril.com/lattice/mission-autonomy | Mission Autonomy features (intent-to-task, fusion, resource mgmt, dynamic planning), open architecture | High | 2026-12-01 |
| 2 | developer.anduril.com (concepts overview + 2026-10-30 changelog) | Entities/Tasks/Objects APIs, REST+gRPC split, Protobuf internals + bandwidth claim, manual control frames (sessionEpochMicros, sequence) | High | 2026-12-01 |
| 3 | anduril.com — NGC2 announcement (2026-06-22) | Army common data baseline selection; Ivy Sting 1–5 + Ivy Mass exercise details (65+ edge nodes, 160+ TECs, 2,500+ devices, 40 apps, AXS sensor-to-shooter <1 min, cross-service kill chain) | High | 2026-12-01 |
| 4 | anduril.com — Series H announcement (2026-05-13, Brian Schimpf) + investor letter (Jan 2026) | $5B at $61B; $2.2B 2025 revenue; workforce ~doubled; RAN first international program of record; autonomous flight on USAF unmanned combat aircraft program; tenure <2yrs | High | 2026-12-01 |
| 5 | anduril.com — Project Crucible (2024-03-21) | Crucible framework: 6-week release trains, Design Reference Missions, Integrated Test Exercises, Closing Bell origin, "done = validated in integrated system", 4 parallel programs 2023 | High | 2026-12-01 |
| 6 | Greenhouse job postings — LatticeOS ProtoKV SWE (2026-10-23); Sentry Tower SITL/HITL test-infra; TRS Core Infrastructure | ProtoKV distributed KV, schema evolution, conflict resolution, low-bandwidth/intermittent links; Jetson towers, SITL/HITL CI, Nix/NixOS, flaky-test policy, Python+Rust/C++; Altius/Ghost/Bolt/Anvil product family | High (as primary evidence of practices) | 2026-12-01 |
| 7 | hermeus.com — Lattice × Quarterhorse partnership (2026-09-26) | First third-party large-scale aircraft integration outside Fury; high-Mach; first flight 2027 | High | 2026-12-01 |
| 8 | Software Engineering Daily transcripts — SED 1123 (2020), SED 1794 (2025) | CI/CD stack (CircleCI+GHE, static analysis, SITL), Nix kernel-to-app deployment; simulation layers (VM SIE, game engine running real code), network degradation on demand, 80/20 fidelity stance | High | 2026-12-01 |
| 9 | Reuters (2026-05-13, 2025-06-05) + TechCrunch (both rounds) | Round details, Founders Fund $1B check, revenue trajectory, IVAS headset contract context | Medium | 2026-12-01 |
| 10 | Dealroom profile + stockanalysis.com/private/anduril | Headcount 8,822 (Jun 2026), $90B Oct 2026 tender at $94.80/share, funding history, revenue estimates | Medium | 2026-12-01 |
| 11 | PitchBook profile | Alternative headcount ~7,000 (2026) — kept as the disagreeing source | Medium | 2026-12-01 |
| 12 | Zenodo position paper "Anduril LatticeOS" (Bilar, v4.1, Aug 2026) | Independent characterization: ontology-enforcement layer + tasking bus, task lifecycle SENT→DONE_OK/DONE_NOT_OK, hub-and-spoke mesh vs zero-centralization claim, ML-as-tenant, SDK v4.24.0 (Jul 2026) | Medium (independent analysis, not Anduril) | 2026-12-01 |

## Explicitly unverified (marked in body, listed here for review)

- Fury's YFQ-42A designation (widely reported; not confirmed in
  retrieved sources).
- Headcount precision: 7,000 (PitchBook) vs 8,822 (Dealroom) — used
  as a range.
- $90B valuation is from secondary-market tender reporting, not a
  primary company statement.
- IVAS Next program specifics (ceiling value, Microsoft transition
  terms).
- Any formal-methods, unit-coverage-threshold, or certification
  artifact practice — no public evidence found; absence of evidence
  noted, not assumed.
- Exact language split (Rust vs C++) in the autonomy core.

## Confidence policy

- **High**: anduril.com, developer.anduril.com, Anduril job
  postings, partner announcements, verbatim transcripts.
- **Medium**: press, market-data aggregators, independent analysis.
- **Low** (excluded): forum speculation, single-anonymous-source
  reporting.

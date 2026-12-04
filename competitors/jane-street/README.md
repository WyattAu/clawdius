# Jane Street — HFT prop trading (agent draft)

[DRAFT — agent-generated from public knowledge, cutoff 2025. Unverified
claims marked. Verify against janestreet.com, their blog, and OSS repos
before relying on specifics.]

## Identity

Proprietary trading firm: no external investors, no clients — own
capital across equities, ETFs, options, futures, bonds, currencies,
crypto. ~3,000 people (2025 est.), offices NYC (HQ), London, Hong Kong,
Amsterdam, Singapore. Consistently the largest ETF liquidity provider in
the US.

**Why a benchmark**: proof that rigorous functional programming and
academic-style engineering review coexist with extreme commercial
performance — and that a trading firm can sustain a world-class OSS
ecosystem.

**Execution tier (v2)**: T3 edge (FPGA feed handlers) + T3 software
decisions (OCaml, colocated) + T2 risk layer. **Constraint space**:
microsecond-class tick-to-trade with predictability over raw latency;
GC-managed OCaml core with the non-GC boundary at the hardware edge;
FP type system as the primary overflow/invariant control.

## Scale

- ~$50B+ net trading income 2024 (reportedly), ETF volume in the
  trillions annually.
- Engineering is a first-class department: traders and engineers
  rotate; OCaml is the house language.

## What makes them the OCaml/FP reference

- House OCaml compiler team (multi-core OCaml contributions upstream),
  ~10M+ lines in-house.
- OSS footprint: `janestreet` GitHub org — core, async, js_of_ocaml,
  ppx ecosystem (ppxlib), dream, incr_dom — the backbone of the
  industrial OCaml ecosystem.
- "Camls" internal tooling conference talks; the pattern-match-the-
  domain style (strong types as risk control) is their stated edge.

## Code quality system

- Type-driven development: make invalid states unrepresentable; the
  type system carries invariants that other shops put in tests.
- Heavy code review culture; junior engineers' first-year work is
  mostly reading and extending existing systems under review.
- Property testing and simulation: strategies are validated against
  historical and simulated data before live capital; "fake exchange"
  simulation environments.
- Quantitative verification: some components carry formal
  specifications; math-heavy desk logic reviewed like proofs.
- RELEASE discipline: staged rollouts, kill switches, position limits
  enforced at the risk-system layer (not by developer discipline).

GRADE: A− — exceptional rigor and verification culture, but private
markets mean no external audit trail; grade capped by unverifiability.

## Architecture notes (public knowledge)

- Colocated at exchanges; FPGA in the hot path for feed handling
  (like all top HFT), with the *decisioning* layer in OCaml on general
  compute.
- Async OCaml runtime for the event-driven trading systems.
- Research stack in Python/Julia adjacent to the OCaml core.
- Risk: real-time position/risk aggregation across desks; hard limits.

## Sources

- janestreet.com (accessed via agent knowledge, cutoff 2025)
- github.com/janestreet (org, verified public)
- "How we test" / OCaml workshop talks (public)
- 2024 ETF volume reports (press, medium confidence)

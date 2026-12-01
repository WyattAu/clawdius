# Jane Street — code quality (agent draft)

[DRAFT — public-knowledge synthesis, cutoff 2025. Their internal
standards are private; this page reconstructs from public talks, OSS
practices, and hiring material.]

## The system

- **Types carry the invariants**: domain modeling in OCaml variants and
  phantom types; the compiler rejects whole classes of bugs other shops
  catch in review. The philosophy is stated in their talks: "make
  illegal states unrepresentable."
- **Review as apprenticeship**: new engineers spend months in review
  threads before owning systems. Review comments are pedagogical, not
  gatekeeping — the diff is the teaching artifact.
- **Property testing + simulation**: strategies and infrastructure are
  validated against property tests and full historical simulations; the
  "fake exchange" simulates fills, latency, and failures before live
  capital moves.
- **OSS as a quality engine**: their core libraries are open-sourced
  and maintained to public standard (janestreet org) — external users
  are free QA.
- **Verification where math lives**: desk logic with provable
  properties gets mathematical review; some formal-methods work
  (Coq/OCaml proximity).

## Testing rigor

- Unit + property + simulation, staged: sim → staging capital → live.
- Automatic kill switches at the risk layer; bad deploys lose pennies,
  not the firm.
- Coverage is high but *not the metric* — the metric is that live
  behavior matches simulation (their feedback loop is capital, not
  coverage %).

## Review culture

- Comments cite invariants, not style (style is automated).
- Traders review strategy correctness; engineers review systems
  correctness — the desk owns the outcome.
- Post-mortems: public culture of incident write-ups (e.g., their
  "what a year of SRE taught us" style posts).

## Release discipline

- Staged rollouts with automatic halt on anomaly.
- Kill switches enforced independently of strategy code.
- Config-as-risk-boundary: limits are risk-system config, not code.

## Comparison to defence-grade (see palantir)

Similar outcome (A-grade), different philosophy: Jane Street buys
safety with types + simulation + capital staging; defence buys it with
process + provenance + certification. Both enforce independent
verification of the money-path.

## Sources

- Jane Street tech blog + industry talks (accessed via agent knowledge,
  cutoff 2025)
- github.com/janestreet OSS practices (verified public)
- Hiring/engineering culture material (public)

GRADE: A− — verification culture is exemplary; internal specifics are
private so the grade rests on public evidence only.

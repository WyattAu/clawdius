# Competitor analysis

Structured competitive analysis of engineering organizations we benchmark
against: FAANG-grade code quality, HFT/MFT/LFT trading firms, defence-grade
software, and the services layer around them.

| Directory | Domain | Grade | Status |
|---|---|---|---|
| [`jane-street/`](jane-street/) | HFT (prop trading) | A− | agent draft, unverified claims marked |
| [`palantir/`](palantir/) | Defence software | A | agent draft, unverified claims marked |

## Master comparison table

| Competitor | Domain | Code quality grade | Testing rigor | Latency focus | Security posture | OSS footprint |
|---|---|---|---|---|---|---|
| Jane Street | HFT | A− | Heavy (property tests, simulated live) | Extreme (µs budgets, OCaml/FP-first) | Strong, pragmatic | Significant (OCaml ecosystem) |
| Palantir | Defence | A | DO-178C-adjacent rigor on governed lines | Low (correctness > speed) | Extreme (accreditation-driven) | Moderate (build tooling) |

## Session contract

`AGENTS.md` in this directory is the agent contract: dispatch pattern,
provenance rules, schema enforcement, and the estate.data index. The
schema is [`_SCHEMA.md`](_SCHEMA.md).

## Roadmap targets (not yet dispatched)

- HFT: Citadel Securities, Hudson River Trading, Jump Trading, Optiver,
  SIG, Tower Research, Virtu
- MFT/LFT: Two Sigma, D. E. Shaw, Renaissance (public-facing), AQR,
  Cubist (Point72)
- FAANG engineering quality: Google (SWE book, TAP), Meta (testing
  culture), Amazon (API-mandate, 2-pizza), Netflix (chaos engineering)
- Defence software: Anduril, Raytheon (CNF), BAE (DSP/MISRA), Leidos,
  Lockheed (SWE standards)
- Services/consulting: Two Sigma's Venn, Palantir Foundry/AIP, Google
  Cloud quantum/ai

Dispatch order recommendation: Citadel Securities (direct HFT
competitor energy), then Anduril (defence code quality at startup
speed), then Google (the FAANG quality reference).

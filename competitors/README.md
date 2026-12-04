# Competitor analysis

Structured competitive analysis of engineering organizations we benchmark
against: FAANG-grade code quality, HFT/MFT/LFT trading firms, defence-grade
software, and the services layer around them.

| Directory | Domain | Tier | Grade | Status |
|---|---|---|---|---|
| [`jane-street/`](jane-street/) | HFT (prop trading) | T3 edge + T2 risk | A− | agent draft, unverified claims marked |
| [`palantir/`](palantir/) | Defence software | T2 governed | A | agent draft, unverified claims marked |
| [`anduril/`](anduril/) | Defence software & autonomous systems | T3 autonomy | B | agent draft, unverified claims marked |
| [`citadel-securities/`](citadel-securities/) | HFT (market making) | T3 execution | B | agent draft, unverified claims marked |

## Master comparison table

| Competitor | Domain | Tier | Code quality grade | Testing rigor | Constraint space | Latency focus | Security posture | OSS footprint |
|---|---|---|---|---|---|---|---|---|
| Jane Street | HFT | T3 edge + T2 risk | A− | Heavy (property tests, simulated live) | µs budgets; GC core + non-GC edge; FP types as risk control | Extreme (predictability over raw µs) | Strong, pragmatic | Significant (OCaml ecosystem) |
| Palantir | Defence | T2 governed | A | Accreditation-driven governance (ATO cycles) | Provenance-complete dataflow; accreditation boundaries | Low (correctness > speed) | Extreme (IL5/IL6, FedRAMP) | Moderate (build tooling) |
| Anduril | Defence | T3 autonomy | B | SITL/HITL simulation-first, hardware-in-loop | Edge compute constraints; real-time autonomy budgets | Medium (autonomy software) | Extreme (classified programs) | Moderate (LLM tooling) |
| Citadel Securities | HFT (market making) | T3 execution | B | Elite operational/capacity engineering | µs-class wholesale; low-latency feeds; risk-limit enforcement | Extreme (µs-class wholesale market making) | Strong (regulatory pressure post-GameStop) | Low (proprietary) |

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

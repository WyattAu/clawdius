# Anduril — code quality: defence rigor at startup speed (agent draft, accessed 2026-12-01)

[DRAFT — reconstructed from Anduril's own published engineering
material (Crucible write-up, conference transcripts, job postings).
Internal standards documents are not public; specifics below are
public-evidence only.]

## The system

- **Crucible: the cadence IS the quality system.** A six-week release
  train across the company (their write-up calls it "an operational
  heartbeat"). Each program runs against a Design Reference Mission —
  an unclassified, repeatable concept-of-operations — validated in
  Integrated Test Exercises (live ranges or full-simulation
  environments). Four programs ran in parallel in 2023.
- **"Done" is defined by integration**: Crucible shifted culture so
  developers define done "as the point at which their software and
  hardware has been validated in one of our integrated systems" —
  merged ≠ shipped; integrated-validated = shipped.
- **Whole-system testing as a daily ritual** (the origin): the
  Counter-UAS program ran a daily "Closing Bell" — fly a surrogate
  enemy drone at the base, everyone's job is to stop it. Any engineer
  could land a change and the next Closing Bell would show whether
  the system got better or worse. Hundreds of employees watched; fix
  suggestions sometimes implemented within hours.
- **Simulation stack, multiple layers** (engineering interview, Jan
  2025): a VM-based software integration environment (spin up
  battleships/aircraft/ground nodes, degrade network links on
  demand) plus a game-engine synthetic environment that runs *the
  real autonomy and C2 code* — operators train in sim with
  production binaries. Their stated fidelity model: "if something
  goes wrong in sim, it will go wrong in the real world; the reverse
  is not guaranteed" — capture the 80% in sim, reserve range time
  for the tail.
- **Hardware-in-the-loop CI** (Sentry Tower test-infra posting,
  2025–26): declaratively defined multi-node *virtual* towers run
  whole-system scenarios in CI with no hardware; a HITL bench
  provisions, flashes, and drives real Jetson towers nightly and on
  weekends through the CI pipeline. Flaky-test policy stated in the
  posting: "fix or delete a flaky test rather than tolerate it."
- **Reproducible builds all the way down**: Nix/NixOS as the
  deployment substrate since at least 2020 — builds control the
  stack from kernel drivers up to applications, flashed onto drones
  as immutable artifacts (engineering interview, 2020; still Nix in
  the 2026 postings).
- **Static analysis + review in CI** (2020 interview): checked-in
  code is automatically statically checked (own tooling + standard
  tooling), then software-in-the-loop regression, then a flashable
  binary. Job postings across 2025–26 require code review and design
  review as delivery norms ("clear interfaces … code reviews, design
  reviews"; "maintaining code quality across multiple sprint teams").
- **Languages**: Python for test authoring/tooling; Rust and C++ for
  the services under test (multiple 2025–26 job postings). Exact
  split of the autonomy core is not public [DRAFT — unverified].

## Contrast with traditional primes

| Dimension | Traditional primes (Lockheed, Raytheon, BAE) | Anduril |
|---|---|---|
| Assurance model | Document-phase gates (V-model, requirements traceability, DO-178C/MIL-STD artifacts) | Continuous integrated testing (SITL/HITL in CI, Crucible exercises) |
| Release unit | Major program milestones, years apart | Six-week release trains, all programs aligned |
| "Done" | Certified documentation package | Validated in an integrated system (hardware or high-fidelity sim) |
| Testing position | Phase at the end of the cycle | Continuous activity from day one, incl. real hardware nightly |
| Feedback loop | Formal reviews between phases | Daily whole-system exercises (Closing Bell lineage) |
| Build provenance | Configuration-managed deliverables | Nix reproducible builds, kernel-to-app, flashed artifacts |

The honest boundary: Anduril still sells into DoD acquisition, so
programs of record carry certification/airworthiness obligations —
none of that artifact trail is public, and nothing here claims they
skip it [DRAFT — unverified]. The contrast is *how assurance evidence
is produced*: by continuously exercising the real system end-to-end
rather than by document-phase gates alone. The NGC2 decision
(June 2026) is the market validation: ten months of operational
evaluation with soldiers substituted for a conventional requirements
cycle.

## Testing rigor summary

- Layers: unit → static analysis → SITL (VM + game-engine sim,
  degraded links) → HITL (real towers/airframes in CI benches) →
  Crucible Integrated Test Exercises (range or division-scale
  operational) → soldier-led evaluation (Ivy Sting series).
- Coverage is enforced at the *system* level: a regression that
  escapes "surfaces on a tower at a site someone has to fly to" —
  their own framing of why whole-system CI exists.
- Public evidence for formal methods or measured unit-coverage
  thresholds: none found [DRAFT — unverified/unknown].

## Sources

See [sources.md](sources.md).

GRADE: A- — defence-grade whole-system verification (SITL/HITL
hardware CI, six-week release trains, mandatory review, reproducible
Nix builds, flaky-test intolerance) demonstrated in operational
evaluation; falls short of an A because no formal-methods or measured
coverage program is public and the internal standards are closed.

# Palantir Technologies — defence software (agent draft)

[DRAFT — agent-generated from public knowledge, cutoff 2025. Unverified
claims marked. Verify against palantir.com, their dev docs, and
filings.]

## Identity

Software company for institutions: government/intelligence (Gotham) and
commercial (Foundry, AIP). ~3,900 people (2025 est.), Denver HQ, publicly
traded (PLTR). The defence-relevant benchmark: software engineering at
national-security accreditation standards, at commercial scale and speed.

**Why a benchmark**: they ship accreditation-grade software into
classified environments on commercial release cadences — the exact
tension (rigor vs speed) this analysis benchmarks.

**Execution tier (v2)**: T2 governed (control plane, risk, provenance
systems) — correctness over latency; the constraint space is the
accreditation boundary itself (IL5/IL6 enclaves, provenance-complete
dataflow) rather than tick-to-trade budgets.

## Scale

- Revenue ~$2.9B (2024), government segment ~55%.
- Deployments across US + allied defence/intelligence agencies;
  NATO and Five Eyes workloads.
- AIP (Artificial Intelligence Platform) layered on Foundry since 2023.

## Code quality system

- **Ontology-first data modeling**: Foundry's ontology forces
  data→object→action modeling with provenance at the platform level —
  lineage and provenance are platform features, not review artifacts.
- **Governed pipelines**: data transformations are checked-in,
  reviewed, versioned "code" — data engineering under the same review
  discipline as software.
- **Accreditation-driven releases**: government deployments go through
  ATO (Authority To Operate) cycles; the platform maintains
  accreditation boundaries (IL5/IL6 environments) as first-class
  deployment targets.
- **Forward-deployed engineering (FDE)**: engineers embed with
  customers (defence units, agencies) — production code is written
  against real operational feedback loops.
- Static analysis + review + testing comparable to FAANG-grade for the
  platform itself; the defence differentiation is the accreditation
  and provenance layers.

GRADE: A — accreditation-grade rigor (IL5/IL6, ATO cycles, provenance
enforcement) at commercial speed; capped only by closed-source opacity.

## Architecture notes (public knowledge)

- **Foundry**: data integration + ontology + operational apps.
- **Gotham**: government/intelligence analysis platform.
- **AIP**: LLM orchestration over the ontology with
  guardrails/audit for defence use.
- **Apollo**: continuous delivery into hostile/air-gapped environments
  (their own CD system, ships to classified networks).
- Security: customer-controlled keys, air-gapped deploy options,
  FedRAMP/IL5/IL6 authorizations.

## Services

- Foundry (commercial data/ops platform)
- Gotham (defence/intel)
- AIP (AI orchestration)
- Apollo (edge/continuous delivery)
- Forward-deployed engineering as a service model

## What we benchmark

1. **Provenance as a platform feature** — every datum carries lineage;
   our estate.data envelope is a micro-version of the same idea.
2. **Apollo-style delivery into constrained environments** — their
   pattern for shipping into air-gapped/controlled networks maps to
   our hosting01/gateway deployment patterns.
3. **Ontology-first modeling** — the competitor index/standard files
   follow the same discipline: schema first, instances second.

## Sources

- palantir.com + developers.palantir.com (accessed via agent knowledge,
  cutoff 2025)
- SEC filings 10-K (revenue, segments)
- DoD ATO / FedRAMP marketplace listings (public)
- Press: AIP/defence contracts reporting (medium confidence)

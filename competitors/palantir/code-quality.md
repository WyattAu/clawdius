# Palantir — code quality (agent draft)

[DRAFT — public-knowledge synthesis, cutoff 2025. Internal standards are
private; reconstructed from public engineering material, developer docs,
accreditation listings, and hiring content.]

## The system

- **Ontology-driven development**: the schema IS the product. Quality
  control concentrates on ontology correctness (models, actions,
  permissions) — application code consumes governed objects.
- **Pipeline governance**: Foundry data transforms are code — versioned,
  reviewed, health-checked before promotion. "Data quality" is a build
  gate, not a dashboard.
- **FDE (forward-deployed engineering)**: production code is written on
  site with customers against live operational constraints — the review
  loop includes the customer's domain experts and, in defence, the
  accreditation authority.
- **Security by deployment boundary**: IL5/IL6 enclaves, air-gapped
  options, customer-held keys — much of the security posture is
  architectural (deployment boundaries), not code-level.

## Testing rigor

- Platform: standard FAANG-grade (unit/integration/e2e, canary).
- Customer pipelines: health checks + governance gates per promotion.
- AIP/defence: evaluation harnesses for LLM outputs with audit
  logging — agent actions are traceable actions on the ontology.

## What is public vs private

- Public: developer docs, API references, accreditation listings,
  10-K/10-Q engineering headcount, AIPCon demos.
- Private: internal review standards, test coverage numbers, incident
  history. The grade rests on the accreditation outcomes (these
  products pass national-security accreditation) — external evidence
  of the outcome, not the process.

## Comparison to Jane Street (see ../jane-street)

| Axis | Palantir | Jane Street |
|---|---|---|
| Safety mechanism | Process + provenance + accreditation | Types + simulation + capital staging |
| Verification locus | Authority reviews (ATO) | Compiler + simulation + capital |
| Feedback loop | Customer ops | P&L |
| OSS leverage | Moderate | Massive |

GRADE: A — the accreditation outcomes (IL6, DoD programs of record)
are external proof of quality at a level few organizations reach.

## Sources

- developers.palantir.com (accessed via agent knowledge, cutoff 2025)
- FedRAMP/DoD IL authorization listings (public)
- 10-K/10-Q filings
- AIPCon + engineering blog posts

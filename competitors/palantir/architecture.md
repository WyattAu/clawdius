# Palantir — architecture (agent draft)

[DRAFT — public-knowledge synthesis, cutoff 2025. Internal implementation
is proprietary; this is the public architecture picture.]

## Platforms

| Platform | Audience | Core function |
|---|---|---|
| Foundry | Commercial + government ops | Data integration → ontology → operational applications |
| Gotham | Defence/intelligence | Analysis, targeting, case management |
| AIP | Both | LLM agents over the ontology with audit/guardrails |
| Apollo | Delivery | Continuous CD into air-gapped/classified/edge environments |

## The ontology (the core idea)

Everything is modeled as **objects with properties, linked by
relationships, acted on by actions** — and the ontology is *executable*:
operational applications are built directly on it, not on extract
files. Consequences:

- Data lineage/provenance enforced at the platform layer.
- Writes are actions with audit trails by construction.
- Access control binds to ontology objects (classification-aware).

## Apollo (delivery into hostile environments)

Their CD system ships builds into **air-gapped, classified, and
edge** environments — incremental updates, rollback, and
configuration management where no internet exists. This is the piece
most relevant to any fleet deploying into constrained networks: the
pattern is "build once, deliver everywhere, with attestation."

## Security posture

- FedRAMP High, IL5, IL6 authorizations (public listings).
- Customer-held keys; air-gapped deployment options.
- Accreditation boundaries (IL enclaves) as deployment targets.
- Audit trail as a first-class product surface.

## What we steal for clawdius

1. **Provenance on every persisted datum** — our estate.data envelope
   is the micro version (kind/ver/updated_at); Palantir does it at
   platform scale with lineage graphs.
2. **Ontology-before-apps** — our competitors/index.json +
   _SCHEMA.md follow the same order: model first, instances second.
3. **Accreditation boundaries as deployment targets** — the
   hosting01/gateway split already separates environments; formalizing
   them (like IL enclaves) is the grown-up version.

## Sources

- palantir.com product pages (accessed via agent knowledge, cutoff 2025)
- developers.palantir.com API/ontology docs
- SEC 10-K filings (segments, revenue)
- FedRAMP marketplace + DoD IL authorization listings (public)

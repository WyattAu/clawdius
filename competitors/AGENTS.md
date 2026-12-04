# AGENTS.md — competitor analysis sessions

Any opencode session working in this directory (human-directed or
fleet-dispatched) follows this contract.

## What this directory is

Structured competitive analysis: one directory per competitor, fixed
schema (`_SCHEMA.md`), master comparison table (`README.md`),
machine-readable index (`index.json`, estate.data v1 envelope).

## How agents produce entries

1. Dispatch: `clawdius fleet work . <competitor-slug> -- 'Read
   competitors/_SCHEMA.md and AGENTS.md. Create competitors/<slug>/
   per the schema: README.md, architecture.md, code-quality.md,
   services.md, sources.md (trading.md if trading-relevant). Apply the
   v2 quant-engineering dimensions: classify the execution tier
   (T1 research / T2 control-plane / T3 hot-path), analyze the
   constraint space (latency/determinism budget, memory & lifecycle,
   numeric representation), split verification evidence by environment
   (ideal / dirty-machine / hardware-realistic), and look for
   zero-cost verification (do they audit compiler/synthesis output?).
   Cite sources with access dates. Mark unverified claims. End
   code-quality.md with a GRADE line. Update README.md comparison
   table and index.json.'`
2. Review gate: the dispatcher reads the diff. Unverified claims
   without the draft marker → reject.
3. Commit → PR → CI → merge (standard flow).

## Rules

- **Provenance over vibes**: every non-obvious claim needs a source in
  `sources.md` or an explicit `[DRAFT — unverified]` marker.
- **No invented numbers**: latency figures, headcounts, AUM only with
  a source. "Reported/estimated" beats precise-but-invented.
- **Schema is fixed**: new competitor directories missing a required
  file are rejected. Schema changes go through a PR that updates
  `_SCHEMA.md`, `README.md` table, `index.json`, and ALL existing
  competitor dirs.
- **Estate data standard**: `index.json` uses the estate.data v1
  envelope (`{"fmt":"estate.data","ver":1,"kind":"competitors.index",…}`).
  Bare JSON blobs are review blockers.
- **Knowledge-cutoff honesty**: model-generated drafts state the
  cutoff and mark post-cutoff unknowns.

## Maintenance

Re-runs are cheap: re-dispatch the same prompt with
`fleet log <slug>` review after. The comparison table is regenerated
from the per-competitor GRADE lines + index.json on each merge.

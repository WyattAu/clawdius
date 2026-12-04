# Competitor directory schema (v2 — quant-engineering grade)

Every competitor is ONE directory named `<slug>/` (lowercase-hyphen),
containing these files. Nothing else lives at the top level of a
competitor directory.

v2 additions (quant-engineering dimensions, adapted from formal
ultra-low-latency engineering methodology): execution tiering,
constraint-space analysis, zero-cost verification evidence, and the
testing-environment split (dirty-machine vs hardware-realistic). These
apply with full force to trading/infrastructure targets; for
governance/ops targets (e.g. defence platforms) analyze the analogous
dimensions: delivery constraints, data-provenance guarantees,
accreditation-boundary testing.

## Required files

| File | Content |
|---|---|
| `README.md` | Identity: what they do, scale, org model, why they are a benchmark. Verdict first. |
| `architecture.md` | Systems architecture + the v2 dimensions below. |
| `code-quality.md` | Code quality system: standards, review culture, testing rigor, static analysis, release discipline, verification evidence. |
| `services.md` | Products/services offered (what they sell or run internally at scale). |
| `sources.md` | Every source used: links, date accessed, confidence level (high/medium/low). Agent drafts MUST mark unverified claims. |

Trading-relevant targets ADD:

| File | Content |
|---|---|
| `trading.md` | Markets, strategy classes, infra edge (colocation, FPGA, feeds), risk systems. |

## v2 quant-engineering dimensions (required in architecture.md)

### Execution tier

Classify their primary systems by blast radius:

| Tier | Class | Examples of evidence to look for |
|---|---|---|
| **T1** | Research / offline tooling | Python/Jupyter research stacks, backtesting frameworks |
| **T2** | Control plane / risk / infrastructure | Risk aggregation, order management, deployment systems |
| **T3** | Hot path / execution / market making | Kernel bypass (DPDK/ef_vi/onload), FPGA feed handlers, arena allocators, zero-copy wire parsing |

State the dominant tier plus any mixed-tier systems (e.g. "FPGA edge
+ Tier-3 software decisions in OCaml, Tier-2 risk layer").

### Constraint space

The discrete arithmetic and resource space they engineer within:

- **Latency & determinism budget**: tick-to-trade targets (µs vs ns),
  tail-latency discipline (p99.9/max jitter vs mean), determinism
  guarantees.
- **Memory & lifecycle**: arena sizing, cache-line alignment,
  zero-allocation hot-path rules, GC boundary placement (e.g. GC
  core + non-GC edge).
- **Numeric representation**: fixed-point lattices vs floats, scaled
  integer arithmetic (i64/i128), rounding/truncation rules, overflow
  policy (checked/wrapping/panic).

### Verification environment split

| Environment | What it proves | Evidence to look for |
|---|---|---|
| **Ideal** | Functional correctness in a clean VM | Unit/property/sanitizer suites (ASan/UBSan/miri) |
| **Dirty machine** | Resilience under memory pressure, CPU starvation, disk/network faults | Chaos testing, fault injection, OOM drills |
| **Hardware-realistic** | Behavior at line rate on real NICs/Silicon | PCAP microburst replay, perf/tail profiling, RTL co-simulation, HIL |

A top-tier shop verifies in ALL THREE and can say what each proves.

### Zero-cost verification

Evidence that abstractions compile down to the intended machine code:
assembly/synthesis inspection, allocation audits, no hidden dynamic
dispatch or software division on hot paths. This separates teams that
*trust* their abstractions from teams that *verify* them.

## GRADE rubric (v2)

Each `code-quality.md` ends with one line:

```
GRADE: <A|B|C|D> — <one-sentence justification>
```

- **A** = defence/aerospace or equivalent: formal methods or
  algebraic formalization, mandatory review, measured coverage,
  provenance, PLUS zero-cost verification evidence (they audit
  compiler/synthesis output) on at least the money-path.
- **B** = FAANG/elite-HFT grade: mandatory review, heavy static
  analysis, simulation-first or canary deploys, constraint-space
  engineering documented — but verification of abstractions is
  informal.
- **C** = competent commercial: review culture exists, testing uneven,
  constraint space implicit.
- **D** = cowboy/unknown.

The A− band exists for A-grade systems whose strongest evidence is
private (prop firms, classified programs): the outcome is proven
(capital earned, accreditations passed) but the verification evidence
is unverifiable externally.

## Comparison table

`../README.md` holds the master table. One row per competitor, columns
fixed by the schema (v2 adds Execution tier). When you add a
competitor, add its row.

## Index (machine-readable)

`../index.json` is the estate.data v1 envelope (see AGENTS.md) with
`kind: "competitors.index"` and `data.competitors` = map of slug →
`{ domain, grade, tier, files, updated_at }`. Update it whenever you
add a directory.

# Competitor directory schema (v1)

Every competitor is ONE directory named `<slug>/` (lowercase-hyphen),
containing these files. Nothing else lives at the top level of a
competitor directory.

## Required files

| File | Content |
|---|---|
| `README.md` | Identity: what they do, scale, org model, why they are a benchmark. Verdict first. |
| `architecture.md` | Systems architecture: infra, stack, latency/perf budgets, data flow, notable engineering choices. |
| `code-quality.md` | Code quality system: standards, review culture, testing rigor, static analysis, release discipline. Named standards (MISRA, DO-178C, SEI, internal linters) with evidence. |
| `services.md` | Products/services offered (what they sell or run internally at scale). |
| `sources.md` | Every source used: links, date accessed, confidence level (high/medium/low). Agent drafts MUST mark unverified claims. |

Trading-relevant targets ADD:

| File | Content |
|---|---|
| `trading.md` | Markets, strategy classes, infra edge (colocation, FPGA, feeds), risk systems. |

## Grading scale

Each `code-quality.md` ends with one line:

```
GRADE: <A|B|C|D> — <one-sentence justification>
```

- **A** = defence/aerospace or equivalent: formal methods, mandatory
  review, measured coverage, provenance.
- **B** = FAANG-grade: mandatory review, heavy static analysis, canary
  deploys, on-call discipline.
- **C** = competent commercial: review culture exists, testing uneven.
- **D** = cowboy/unknown.

## Comparison table

`../README.md` holds the master table. One row per competitor, columns
fixed by the schema. When you add a competitor, add its row.

## Index (machine-readable)

`../index.json` is the estate.data v1 envelope (see AGENTS.md) with
`kind: "competitors.index"` and `data.competitors` = map of slug →
`{ domain, grade, files, updated_at }`. Update it whenever you add a
directory. The envelope makes the index validatable and diff-stable.

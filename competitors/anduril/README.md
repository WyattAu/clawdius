# Anduril Industries — defence software & autonomous systems (agent draft)

[DRAFT — agent-generated 2026-12-01 from public sources accessed that
day (see sources.md). Unverified claims marked inline. Developments
after late November 2026 not captured.]

## Verdict

The strongest public evidence that defence-grade software ships at
startup speed: Lattice won the US Army's NGC2 common data baseline
(June 2026) after ten months of soldier-led operational evaluation, and
the company demonstrated autonomous flight on an Air Force combat
aircraft program — on venture-funded six-week release trains, not
prime-contractor decade cycles. The differentiator vs traditional
primes is where assurance comes from: continuous hardware-in-the-loop
CI and operational exercises instead of document-phase gates.

## Identity

- Founded 2017, Irvine, CA. Founders: Palmer Luckey, Trae Stephens,
  Matt Grimm, Joe Chen, Brian Schimpf (CEO).
- Model: one software platform (Lattice) + a family of autonomous
  hardware (air, ground, sea) sold as systems-of-systems. Venture
  funded, private — the structural opposite of a prime contractor's
  cost-plus program model.
- Lattice is the product spine: mission autonomy, command and control,
  sensor fusion, and third-party integrations all run on it (public
  SDK at developer.anduril.com).

## Scale

- Revenue: $2.2B in 2025, more than doubled YoY (company-stated in
  Series H announcement; ~$1B in 2024, company-stated at Series G).
- Funding: $5B Series H at $61B valuation (May 2026, Thrive + a16z);
  ~$11B+ total raised. Oct 2026 employee tender implied ~$90B
  (secondary-market reporting — mark precision unverified).
- Headcount: ~7,000–8,800 reported for 2026 (PitchBook ~7,000;
  Dealroom 8,822 as of June 2026) [DRAFT — unverified at precise
  level; sources disagree]. Average tenure under two years (company
  investor letter, Jan 2026).
- First international program of record: Royal Australian Navy (Ghost
  Shark autonomous submarine, company-stated).

**Why a benchmark**: defence code quality at startup speed — the exact
tension (rigor vs cadence) this analysis benchmarks. NGC2 went from
prototype to program-of-record decision in under a year, and the Ivy
Mass exercise (May 2026) ran a division-scale mesh: 160+ tactical edge
computers, 2,500+ end-user devices, 40 integrated applications under
representative cyber/EW attack conditions.

## What we benchmark

1. **Release trains with whole-system gates** — Crucible: every six
   weeks, cross-team validation against a Design Reference Mission;
   "done" = validated in an integrated system, not merged (their own
   stated definition).
2. **Lattice's ontology + tasking-bus architecture** — typed entities,
   an explicit task lifecycle, and mesh state distribution; the
   defence-sector version of platform-as-contract (mirrors our
   estate.data envelope + registry discipline).
3. **Edge-first autonomy** — fusion at the node, hub escalation only
   when the edge cannot decide; bandwidth- and connectivity-aware by
   construction (ProtoKV conflict resolution over intermittent links).

## Sources

See [sources.md](sources.md) — all claims traced; unverified claims
marked inline throughout.

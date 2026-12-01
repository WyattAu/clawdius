# Jane Street — architecture (agent draft)

[DRAFT — public-knowledge synthesis, cutoff 2025. Specific latency
figures and internal budgets are NOT public; anything precise here is
inferred and marked.]

## Shape

```
exchange feeds ──► FPGA feed handlers ──► normalized market data
                                              │
   ┌──────────────────────────────────────────┘
   ▼
OCaml strategy layer (async runtime, colocated)
   │        │           │
 quote    execution   risk aggregation
   │        │           │
   └────► exchange gateways ◄── order/risk limits
```

## Key choices

- **FPGA at the edge, software for the decisions**: feed parsing and
  order-entry framing in hardware; strategy logic stays in a typed,
  testable language. Hardware is kept thin so changes ship at software
  speed.
- **One language across research and trading**: OCaml from the desk to
  production — models move to production without translation risk
  (their stated reason for the FP-first bet).
- **Async OCaml**: a custom async runtime (open-sourced as `async`)
  for the event loop; multicore OCaml (effects) adopted early via
  upstream contributions.
- **Simulation-first**: every strategy runs against a simulated
  exchange with historical data; live capital is the last stage of a
  staged pipeline with automatic kill switches.
- **Risk as a separate system**: position limits, exposure
  aggregation, and kill switches live outside the strategy services —
  enforcement is independent of strategy correctness.

## Latency posture

- Reported posture: microsecond-class tick-to-trade for the hot path;
  the firm is on record that *predictability* beats raw latency —
  consistent behavior under tail load beats best-case microseconds.
- No public numbers; treat all specific figures as inferred.

## Reliability engineering

- Redundant sites, exchange-adjacent data centers.
- On-call with trader involvement: revenue-impacting incidents page
  both engineering and the desk.
- Post-mortems published internally; notable incidents sometimes
  discussed publicly (the famous "everything broke" blog post culture).

## What we steal for clawdius

1. Staged capital deployment = staged task rollout with automatic
   kill switches (mirrors our gate policy).
2. Independent risk enforcement — limits outside the strategy code
   (mirrors ResourceGovernor outside the strategy/worker path).
3. Simulation-first promotion — fake exchange before live (mirrors
   our fleet worktree-before-publish flow).

## Sources

- janestreet.com/technology (accessed via agent knowledge, cutoff 2025)
- Jane Street OSS: github.com/janestreet (async, core, js_of_ocaml)
- Public talks: "C'est la fiabilité", OCaml Workshop, Jane Street
  tech blog
- All latency figures: inferred, low confidence

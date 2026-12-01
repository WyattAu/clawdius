# Jane Street — services (agent draft)

[DRAFT — public knowledge, cutoff 2025.]

## What they sell

Nothing external — Jane Street is a proprietary trading firm: it trades
**its own capital**, keeps the profits, and takes no clients or
investors. The "services" benchmark here is internal: how a firm with
no customers still maintains service-grade engineering.

## Internal service surface (inferred from OSS + talks)

| Internal service | Public evidence |
|---|---|
| Async OCaml runtime (`async`) | Open-sourced — the event-loop backbone |
| Core libraries (`core`, `core_kernel`) | Open-sourced — every internal service builds on these |
| Frontend tooling (`js_of_ocaml`, `incr_dom`, `dream`) | Open-sourced — internal web apps run on them |
| Market-data + execution gateways | Private (FPGA + software) |
| Simulation environment ("fake exchange") | Discussed publicly, code private |
| Risk aggregation system | Discussed conceptually, private |

## The service pattern worth stealing

**Every internal system is built as if it were a product** — the OSS
releases ARE internal libraries released to the public. The discipline
loop: build internally to product standard → open-source what's
generically useful → external users harden it → internal quality rises.

That is the same shape as our estate: `clawdius-core` is the internal
platform, released publicly, hardened by use.

## Sources

- github.com/janestreet (verified public)
- Jane Street engineering blog + talks (public)
- Press reporting on the firm (medium confidence)

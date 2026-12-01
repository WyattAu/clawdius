# Anduril — architecture (agent draft, accessed 2026-12-01)

[DRAFT — synthesized from primary sources (anduril.com,
developer.anduril.com, Anduril job postings) plus one independent
position paper. Internal implementation details beyond the public SDK
are inferred and marked.]

## Shape

```
 sensors / platforms / third-party systems
        │  (integrations: Entities API in, tracks out)
        ▼
┌─────────────────────────────────────────────────┐
│ Lattice nodes (edge mesh, hub-and-spoke)        │
│  • entity normalization (shared ontology)       │
│  • onboard AI/ML fusion: detect/track/target    │
│  • ProtoKV: typed state sharing + conflict      │
│    resolution over low-bandwidth/intermittent   │
│    links                                        │
│  • local fusion + cueing at the node;           │
│    multi-step reasoning escalates to hub        │
└─────────────────────────────────────────────────┘
   │ Tasks API (tasking bus, lifecycle tracked)  │ Objects API (files)
   ▼                                             ▼
 autonomous effectors / platforms          apps, dashboards,
 (Fury, Ghost, Roadrunner, Anvil…)         data services (REST)
```

## Lattice: the platform layer

- **What it actually is**: an independent analysis (Zenodo position
  paper, Aug 2026) characterizes LatticeOS as "a data ontology
  enforcement layer with a tasking bus" — normalize sensor feeds into
  a shared entity model, route task commands, distribute objects.
  ML models are tenants of the platform, not the platform itself
  [DRAFT — third-party characterization, medium confidence, but
  consistent with Anduril's own docs].
- **Public API surface** (developer.anduril.com): `Entities` (typed
  things in the world), `Tasks` (commands with lifecycle), `Objects`
  (file/blob distribution). Apps consume; integrations and data
  services produce/enrich.
- **Transport**: REST + gRPC. Their docs state Lattice uses
  gRPC/Protobuf internally between nodes (binary encoding, claimed
  30–50% bandwidth reduction vs JSON — vendor claim); REST for web
  apps and admin tooling.
- **Task lifecycle**: tasks progress from SENT through progress
  updates to terminal DONE_OK / DONE_NOT_OK (per the position paper;
  matches the SDK docs' tasking model) [DRAFT — medium confidence].
- **State sharing**: ProtoKV — a distributed key-value layer under
 pinning mesh-wide state, with protobuf schema-evolution ownership,
  replication and conflict-resolution over "low-bandwidth links,
  intermittent connectivity" (LatticeOS ProtoKV job posting, Oct
  2026 — primary source).
- **Manual control** (Oct 2026 changelog): operator joystick frames
  stream to executing tasks with `sessionEpochMicros` + per-frame
  `sequence` for out-of-order detection — explicit session-level
  ordering guarantees at the edge.
- **Mission Autonomy features** (anduril.com): intent-to-task
  decomposition, onboard sensor fusion (detect/track/target),
  resource management of sensors/payloads, dynamic replanning in
  contested environments.

## Autonomous systems (the hardware tenants)

- Air: Fury (collaborative combat aircraft — autonomous flight
  demonstrated on an Air Force program, company investor letter;
  designation YFQ-42A widely reported [DRAFT — unverified]),
  Ghost/Ghost-X ISR drones, Roadrunner VTOL interceptor, Altius,
  Bolt, Anvil (loitering munitions — named together in Anduril's own
  TRS job posting).
- Sea: Ghost Shark XL-AUV, first international program of record
  (Royal Australian Navy, company-stated).
- Ground: Sentry Towers (perimeter sentry on NVIDIA Jetson — per
  Anduril's own test-infrastructure job posting), Anvil family.
- Third-party airframes run Lattice too: Hermeus Quarterhorse Mk 2
  integrates Lattice for Mission Autonomy (Sept 2026) — the first
  large third-party aircraft integration outside Fury, high-Mach
  environment, first flight planned 2027.
- Counter-UAS origin story: daily "Closing Bell" full-system tests
  against a surrogate enemy drone (see code-quality.md).

## Edge compute posture

- **Tactical edge nodes are the deployment unit**: NGC2 exercises
  scaled the mesh from initial fires threads to 65+ tactical edge
  nodes (Ivy Sting 5, March 2026) to 160+ Tactical Edge Computers +
  2,500+ end-user devices at division scale (Ivy Mass, May 2026).
- **Design constraint is connectivity, not compute**: the ProtoKV
  role exists specifically because "traditional distributed systems
  assumptions don't hold" on tactical links — replication and
  conflict resolution under intermittent connectivity is a
  first-class engineering domain.
- **Latency posture**: real-time at the edge (fusion, cueing, fire
  control — NGC2's AXS artillery suite compressed sensor-to-shooter
  to under one minute, a workflow metric not a µs budget). The press
  release language is "zero points of centralization"; the position
  paper describes hub-and-spoke with local edge autonomy for
  time-critical fusion. Read: decentralized data, orchestrated
  reasoning [DRAFT — the tension is unresolved in public material].
- **Sensor-to-effector kill chain across security domains**: Ivy
  Sting 5 executed a cross-service kill chain (special operations →
  Army command → Marine HIMARS) with no manual data re-entry.

## What we steal for clawdius

1. **Task lifecycle as an API contract** — SENT → progress →
   DONE_OK/DONE_NOT_OK with explicit ordering metadata (epoch +
   sequence) mirrors our plan-ledger status discipline; explicit
   terminal states beat implicit ones.
2. **Typed state under conflict resolution** — ProtoKV's schema
   evolution ownership = our estate.data `kind` + `ver` validation on
   load; both reject newer-than-known and loud-corrupt states.
3. **Edge-first budgeting** — assume degraded links; design the mesh
   so nodes decide locally and escalate only what must escalate
   (mirrors our fleet/hosting01 offloading boundary).

## Sources

See [sources.md](sources.md).

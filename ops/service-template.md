# Estate service template

Copy this directory to seed a new long-lived service. Every file here
exists because its absence caused a real incident.

```
my-service/
  my-service.service          # the service unit
  my-service-watchdog.service # health check (see below)
  my-service-watchdog.timer   # every 5 minutes
  README.md                   # what it is, health signal, restart story
```

## Rules encoded

1. **A service is never "just a unit"** - it ships with its watchdog.
   The clawdius gateway ran "active" for days with a dead adapter thread;
   the watchdog is what notices.
2. **The watchdog must distinguish waiting from dead.** Rate-limit
   backoff looks identical to a crash from the outside (36 useless
   restarts in one day before this rule). Read the journal before
   restarting; cap restarts (stamp file, 1/hour).
3. **Secrets come from `~/.config/opencode/keys/<service>.env`** (0600),
   never from the unit file or argv (argv is world-readable in /proc).
4. **Resource limits from birth**: MemoryMax, CPUWeight, OOMScoreAdjust
   set in the unit - a runaway service must not take the session down.
5. **The binary is built with every feature the deployment needs** and
   the README says which (the gateway went dark for days on a binary
   built without `--features telegram`).
6. **Install via chezmoi** (`private_dot_config/systemd/user/`), never by
   hand-writing into `~/.config`.

## The watchdog unit

```ini
[Service]
Type=oneshot
ExecStart=/bin/bash -c '<health check> || <recovery>'
```

Health check = the smallest true signal (a socket, an HTTP 200, a
heartbeat file mtime). Recovery = restart, but only if the check has
failed for a while AND the journal shows no "waiting" state.

//! Pressure-aware admission control: the load gate in front of dispatch.
//!
//! Agents submit work and stop thinking about system load; this gate is the
//! single decision point that decides when the work may start. It reads
//! Linux PSI (Pressure Stall Information) from `/proc/pressure/{cpu,memory,io}`:
//! PSI measures the *stall time* real work spent waiting on a resource, which
//! is exactly "is the system overloaded right now" — unlike load average,
//! which counts uninterruptible IO waits and misreads flapping storage as
//! CPU pressure.
//!
//! # Model
//!
//! Each [`LoadClass`] has a base slot count (env-tunable). The gate scales
//! that count by current pressure:
//!
//! | Resource pressure (avg10) | Effect |
//! |---|---|
//! | below half the high threshold | full slots |
//! | above half, below high | half slots (min 1) |
//! | at/above high | 0 slots (admission pauses) |
//!
//! [`LoadGate::wait_admit`] blocks (bounded by a deadline) until a slot is
//! free, returning an RAII [`SlotGuard`] that releases on drop. The wait
//! lives in the driver, never in the agent: a queued task is a handle, not
//! a poll loop.
//!
//! # Tunables (env)
//!
//! - `CLAWDIUS_LOAD_GATE=off` disables the gate entirely.
//! - `CLAWDIUS_PSI_MEM_HIGH` (default 20), `CLAWDIUS_PSI_CPU_HIGH`
//!   (default 60), `CLAWDIUS_PSI_IO_HIGH` (default 50) — avg10 percent
//!   thresholds.
//! - `CLAWDIUS_BUILD_SLOTS` (default 2), `CLAWDIUS_LLM_SLOTS` (default 4).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What kind of work is being admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadClass {
    /// Compilation, test suites, subprocess evaluation (CPU + memory + IO).
    Build,
    /// LLM/network-bound work (CPU + memory, IO tolerant).
    Llm,
}

impl LoadClass {
    fn base_slots(self, build: usize, llm: usize) -> usize {
        match self {
            Self::Build => build,
            Self::Llm => llm,
        }
    }

    /// Which pressure resources gate this class (cpu, memory, io).
    fn weighs_io(self) -> bool {
        matches!(self, Self::Build)
    }
}

/// The three PSI pressure readings, as avg10 percentages.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pressure {
    pub cpu: f64,
    pub memory: f64,
    pub io: f64,
}

/// Parse one PSI file: the `some avg10=X.XX avg60=... total=...` line.
///
/// Returns the avg10 percentage; 0.0 when the content is missing or
/// malformed (a kernel without PSI must not wedge the gate open OR shut).
#[must_use]
pub fn parse_psi(content: &str) -> f64 {
    content
        .lines()
        .find(|l| l.starts_with("some "))
        .and_then(|l| {
            l.split_whitespace()
                .find_map(|tok| tok.strip_prefix("avg10="))
        })
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// Thresholds for the gate.
#[derive(Debug, Clone, Copy)]
pub struct LoadThresholds {
    pub cpu_high: f64,
    pub memory_high: f64,
    pub io_high: f64,
}

impl Default for LoadThresholds {
    fn default() -> Self {
        Self {
            cpu_high: 60.0,
            memory_high: 20.0,
            io_high: 50.0,
        }
    }
}

impl LoadThresholds {
    /// From the env tunables (documented in the module docs).
    #[must_use]
    pub fn from_env() -> Self {
        fn read(name: &str, default: f64) -> f64 {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(default)
        }
        Self {
            cpu_high: read("CLAWDIUS_PSI_CPU_HIGH", 60.0),
            memory_high: read("CLAWDIUS_PSI_MEM_HIGH", 20.0),
            io_high: read("CLAWDIUS_PSI_IO_HIGH", 50.0),
        }
    }
}

/// Where the pressure readings come from (injectable for tests).
#[derive(Debug, Clone)]
struct PressureSource {
    cpu: PathBuf,
    memory: PathBuf,
    io: PathBuf,
}

impl PressureSource {
    fn system() -> Self {
        Self {
            cpu: "/proc/pressure/cpu".into(),
            memory: "/proc/pressure/memory".into(),
            io: "/proc/pressure/io".into(),
        }
    }

    fn read(&self) -> Pressure {
        let read_one = |p: &PathBuf| {
            std::fs::read_to_string(p)
                .map(|c| parse_psi(&c))
                .unwrap_or(0.0)
        };
        Pressure {
            cpu: read_one(&self.cpu),
            memory: read_one(&self.memory),
            io: read_one(&self.io),
        }
    }
}

#[derive(Debug)]
struct Slots {
    build_in_flight: AtomicUsize,
    llm_in_flight: AtomicUsize,
}

/// The admission gate. Cheap to construct, shared by reference.
#[derive(Debug, Clone)]
pub struct LoadGate {
    enabled: bool,
    source: PressureSource,
    thresholds: LoadThresholds,
    build_slots: usize,
    llm_slots: usize,
    slots: Arc<Slots>,
}

impl LoadGate {
    /// The production gate: system PSI, env thresholds.
    #[must_use]
    pub fn from_env() -> Self {
        let enabled = std::env::var("CLAWDIUS_LOAD_GATE")
            .map(|v| !v.eq_ignore_ascii_case("off"))
            .unwrap_or(true);
        let read_usize = |name: &str, default: usize| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(default)
        };
        Self {
            enabled,
            source: PressureSource::system(),
            thresholds: LoadThresholds::from_env(),
            build_slots: read_usize("CLAWDIUS_BUILD_SLOTS", 2),
            llm_slots: read_usize("CLAWDIUS_LLM_SLOTS", 4),
            slots: Arc::new(Slots {
                build_in_flight: AtomicUsize::new(0),
                llm_in_flight: AtomicUsize::new(0),
            }),
        }
    }

    /// An always-open gate: every admission succeeds immediately.
    /// Used by tests and by callers that opt out explicitly.
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            source: PressureSource::system(),
            thresholds: LoadThresholds::default(),
            build_slots: usize::MAX,
            llm_slots: usize::MAX,
            slots: Arc::new(Slots {
                build_in_flight: AtomicUsize::new(0),
                llm_in_flight: AtomicUsize::new(0),
            }),
        }
    }

    /// A gate reading fake PSI files (tests).
    #[must_use]
    pub fn with_paths(
        cpu: PathBuf,
        memory: PathBuf,
        io: PathBuf,
        thresholds: LoadThresholds,
    ) -> Self {
        Self {
            enabled: true,
            source: PressureSource { cpu, memory, io },
            thresholds,
            build_slots: 2,
            llm_slots: 4,
            slots: Arc::new(Slots {
                build_in_flight: AtomicUsize::new(0),
                llm_in_flight: AtomicUsize::new(0),
            }),
        }
    }

    /// Current system pressure (all zeros when disabled/unreadable).
    #[must_use]
    pub fn pressure(&self) -> Pressure {
        self.source.read()
    }

    fn in_flight(&self, class: LoadClass) -> &AtomicUsize {
        match class {
            LoadClass::Build => &self.slots.build_in_flight,
            LoadClass::Llm => &self.slots.llm_in_flight,
        }
    }

    /// How many new tasks of `class` may start right now.
    #[must_use]
    pub fn capacity(&self, class: LoadClass) -> usize {
        if !self.enabled {
            return usize::MAX;
        }
        let p = self.pressure();
        let t = self.thresholds;
        let mut resources = vec![(p.cpu, t.cpu_high), (p.memory, t.memory_high)];
        if class.weighs_io() {
            resources.push((p.io, t.io_high));
        }
        let base = class.base_slots(self.build_slots, self.llm_slots);
        let free = base.saturating_sub(self.in_flight(class).load(Ordering::SeqCst));

        let mut allowed = free;
        for (value, high) in resources {
            if value >= high {
                return 0; // hard pause
            }
            if value >= high / 2.0 {
                allowed = allowed.min(free.div_ceil(2)); // halve
            }
        }
        allowed
    }

    /// Try to take a slot without waiting.
    pub fn try_admit(&self, class: LoadClass) -> Option<SlotGuard> {
        if self.enabled && self.capacity(class) == 0 {
            return None;
        }
        let counter = match class {
            LoadClass::Build => &self.slots.build_in_flight,
            LoadClass::Llm => &self.slots.llm_in_flight,
        };
        counter.fetch_add(1, Ordering::SeqCst);
        Some(SlotGuard {
            slots: Arc::clone(&self.slots),
            class,
        })
    }

    /// Wait (bounded by `deadline`) for a slot; `None` when the deadline
    /// passes first. The wait lives here, in the driver layer, so the
    /// agent only ever holds a handle.
    pub fn wait_admit(&self, class: LoadClass, deadline: Duration) -> Option<SlotGuard> {
        let end = Instant::now() + deadline;
        loop {
            if let Some(guard) = self.try_admit(class) {
                return Some(guard);
            }
            if Instant::now() >= end {
                return None;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    /// One-line human summary for logs and Telegram replies.
    #[must_use]
    pub fn summary(&self) -> String {
        let p = self.pressure();
        format!(
            "load: cpu {:.1}% mem {:.1}% io {:.1}% | slots build {} llm {}",
            p.cpu,
            p.memory,
            p.io,
            self.capacity(LoadClass::Build),
            self.capacity(LoadClass::Llm),
        )
    }
}

/// RAII slot: releases the class counter on drop.
#[derive(Debug)]
pub struct SlotGuard {
    slots: Arc<Slots>,
    class: LoadClass,
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        let counter = match self.class {
            LoadClass::Build => &self.slots.build_in_flight,
            LoadClass::Llm => &self.slots.llm_in_flight,
        };
        counter.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn psi_file(dir: &std::path::Path, name: &str, avg10: f64) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(
            &p,
            format!("some avg10={avg10:.2} avg60=0.00 avg300=0.00 total=1000\nfull avg10={avg10:.2} avg60=0.00 avg300=0.00 total=500\n"),
        )
        .expect("write psi");
        p
    }

    fn gate_with(cpu: f64, mem: f64, io: f64) -> (LoadGate, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tmpdir");
        let gate = LoadGate::with_paths(
            psi_file(dir.path(), "cpu", cpu),
            psi_file(dir.path(), "memory", mem),
            psi_file(dir.path(), "io", io),
            LoadThresholds::default(),
        );
        (gate, dir)
    }

    #[test]
    fn psi_parsing() {
        assert_eq!(
            parse_psi("some avg10=12.34 avg60=5.00 avg300=1.00 total=9"),
            12.34
        );
        assert_eq!(parse_psi(""), 0.0);
        assert_eq!(parse_psi("garbage"), 0.0);
        // full-only content (no `some` line) reads as zero, not a panic
        assert_eq!(parse_psi("full avg10=99.00 total=1"), 0.0);
    }

    #[test]
    fn low_pressure_allows_full_slots() {
        let (gate, _dir) = gate_with(1.0, 1.0, 1.0);
        assert_eq!(gate.capacity(LoadClass::Build), 2);
        assert_eq!(gate.capacity(LoadClass::Llm), 4);
    }

    #[test]
    fn high_pressure_pauses_admission() {
        // memory over its high threshold: hard pause even at zero in-flight
        let (gate, _dir) = gate_with(1.0, 99.0, 1.0);
        assert_eq!(gate.capacity(LoadClass::Build), 0);
        assert!(gate.try_admit(LoadClass::Build).is_none());
        assert!(
            gate.wait_admit(LoadClass::Build, Duration::from_millis(50))
                .is_none(),
            "wait must respect the deadline"
        );
    }

    #[test]
    fn io_pressure_gates_build_only() {
        let (gate, _dir) = gate_with(1.0, 1.0, 99.0);
        assert_eq!(gate.capacity(LoadClass::Build), 0, "build weighs io");
        assert!(gate.capacity(LoadClass::Llm) > 0, "llm tolerates io");
    }

    #[test]
    fn half_pressure_halves_slots() {
        let (gate, _dir) = gate_with(1.0, 15.0, 1.0); // 15 > 20/2
        assert_eq!(gate.capacity(LoadClass::Build), 1);
    }

    #[test]
    fn in_flight_counts_against_capacity_and_releases_on_drop() {
        let (gate, _dir) = gate_with(0.0, 0.0, 0.0);
        let g1 = gate.try_admit(LoadClass::Build).expect("slot 1");
        let g2 = gate.try_admit(LoadClass::Build).expect("slot 2");
        assert_eq!(gate.capacity(LoadClass::Build), 0);
        assert!(gate.try_admit(LoadClass::Build).is_none());
        drop(g1);
        assert_eq!(gate.capacity(LoadClass::Build), 1);
        assert!(gate.try_admit(LoadClass::Build).is_some());
        drop(g2);
    }

    #[test]
    fn guard_release_is_class_scoped() {
        let (gate, _dir) = gate_with(0.0, 0.0, 0.0);
        let build = gate.try_admit(LoadClass::Build).expect("build slot");
        // Holding one build slot must not consume an llm slot.
        let llm1 = gate.try_admit(LoadClass::Llm).expect("llm slot 1");
        let llm2 = gate.try_admit(LoadClass::Llm).expect("llm slot 2");
        drop((build, llm1, llm2));
        assert_eq!(gate.capacity(LoadClass::Build), 2);
    }

    #[test]
    fn disabled_gate_never_blocks() {
        let gate = LoadGate::disabled();
        assert_eq!(gate.capacity(LoadClass::Build), usize::MAX);
        for _ in 0..100 {
            assert!(gate.try_admit(LoadClass::Build).is_some());
        }
    }

    #[test]
    fn unreadable_psi_means_zero_pressure() {
        // Missing files must not wedge the gate shut (kernel without PSI)
        // nor open: parse defaults to 0.0, capacity computes from that.
        let gate = LoadGate::with_paths(
            "/nonexistent/cpu".into(),
            "/nonexistent/memory".into(),
            "/nonexistent/io".into(),
            LoadThresholds::default(),
        );
        assert_eq!(gate.capacity(LoadClass::Build), 2);
        assert_eq!(gate.pressure(), Pressure::default());
    }

    #[test]
    fn summary_is_one_line() {
        let (gate, _dir) = gate_with(1.0, 2.0, 3.0);
        let s = gate.summary();
        assert!(s.starts_with("load: cpu 1.0%"));
        assert!(s.contains("slots build 2"));
    }
}

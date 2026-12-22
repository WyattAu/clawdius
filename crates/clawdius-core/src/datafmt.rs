//! The estate data envelope: one standard for persisted runtime state.
//!
//! Every file a clawdius component writes as durable runtime state uses
//! the same self-describing JSON envelope:
//!
//! ```json
//! {
//!   "fmt": "estate.data",
//!   "ver": 1,
//!   "kind": "gateway.chat-state",
//!   "updated_at": "2026-11-25T18:00:00Z",
//!   "data": { }
//! }
//! ```
//!
//! # The rules
//!
//! 1. **Envelope, always.** No bare payload blobs: every state file
//!    carries `fmt`, `ver`, `kind`, `updated_at`, and the payload under
//!    `data`. A file without the envelope is not estate data and loaders
//!    must reject it (corrupt files start empty — the existing
//!    convention).
//! 2. **`kind` is a namespaced identifier** (`<crate>.<purpose>`), and
//!    loaders validate it: a `gateway.chat-state` file is never loaded as
//!    `fleet.state`, no matter the path.
//! 3. **`ver` is the payload schema version.** Bump it on breaking
//!    payload changes. Loaders reject `ver` greater than they know
//!    (forward-compat: never guess at a newer schema) and accept older
//!    versions (migrate in the consumer).
//! 4. **Atomic writes.** tmp file + rename — a crash never leaves a torn
//!    file.
//! 5. **Deterministic bytes.** Payload maps use `BTreeMap` (sorted keys),
//!    so identical state serializes identically — diffs and checksums
//!    mean something.
//! 6. **One file per kind.** `<kind>.json` under the component's state
//!    directory (user-level: `~/.local/share/clawdius/`; repo-level:
//!    the repo's runtime dir). A restart never mixes kinds.
//!
//! Use [`save`] / [`load`] instead of hand-rolling serde_json calls.
//!
//! # Examples
//!
//! ```
//! use clawdius_core::datafmt;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize, PartialEq, Debug)]
//! struct MyState { lanes: u32 }
//!
//! let path = std::env::temp_dir().join("datafmt-doc-example.json");
//! datafmt::save(&path, "gateway.chat-state", &MyState { lanes: 2 }).unwrap();
//!
//! let restored: MyState = datafmt::load(&path, "gateway.chat-state").unwrap().unwrap();
//! assert_eq!(restored, MyState { lanes: 2 });
//! # std::fs::remove_file(path).unwrap();
//! ```

use serde::{Deserialize, Serialize};
use std::path::Path;

/// The envelope format identifier — fixed for the foreseeable future.
pub const FORMAT: &str = "estate.data";

/// The envelope as stored on disk. `data` holds the kind-specific
/// payload as raw JSON (see [`save`] / [`load`] for the typed helpers).
#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    fmt: String,
    ver: u32,
    kind: String,
    updated_at: String,
    data: serde_json::Value,
}

/// Errors from [`load`].
#[derive(Debug)]
pub enum DataFmtError {
    /// The file's `fmt` is not [`FORMAT`] — not estate data.
    NotEstateData,
    /// The file's `kind` differs from the requested one.
    KindMismatch { expected: String, found: String },
    /// The payload's schema version is newer than this binary knows.
    NewerVersion { found: u32, known: u32 },
    /// The file exists but is not valid JSON / not an envelope.
    Corrupt(String),
    /// I/O failure reading the file.
    Io(String),
}

impl std::fmt::Display for DataFmtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotEstateData => write!(f, "not estate data (fmt != {FORMAT})"),
            Self::KindMismatch { expected, found } => {
                write!(f, "kind mismatch: expected '{expected}', found '{found}'")
            },
            Self::NewerVersion { found, known } => {
                write!(
                    f,
                    "payload schema v{found} is newer than supported v{known}"
                )
            },
            Self::Corrupt(why) => write!(f, "corrupt state file: {why}"),
            Self::Io(why) => write!(f, "io: {why}"),
        }
    }
}

impl std::error::Error for DataFmtError {}

/// The payload schema version this module writes and understands.
pub const SCHEMA_VERSION: u32 = 1;

/// A persisted state type: knows its envelope `kind` and can save/load
/// itself through this module's rules. Implement with
/// `#[derive(EstateData)]` (`estate-data-derive`) or by hand:
///
/// ```
/// use clawdius_core::datafmt::EstateData;
///
/// struct MyState;
/// impl EstateData for MyState {
///     const KIND: &'static str = "crate.my-state";
/// }
/// ```
pub trait EstateData: serde::Serialize + for<'de> serde::Deserialize<'de> {
    /// The namespaced envelope kind (`<crate>.<purpose>`).
    const KIND: &'static str;

    /// Persist self at `path` (envelope, atomic).
    ///
    /// # Errors
    ///
    /// [`DataFmtError`] on serialization or write failures.
    fn save(&self, path: &std::path::Path) -> Result<(), DataFmtError> {
        save(path, Self::KIND, self)
    }

    /// Restore from `path` (None = file absent).
    ///
    /// # Errors
    ///
    /// [`DataFmtError`] for kind/version/corruption/IO problems.
    fn load(path: &std::path::Path) -> Result<Option<Self>, DataFmtError> {
        load(path, Self::KIND)
    }
}

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// Serialize `payload` into the estate envelope and write it atomically.
///
/// # Errors
///
/// [`DataFmtError`] on serialization or write failures (the write is
/// tmp+rename atomic; a failure leaves any previous file untouched).
pub fn save<T: Serialize>(path: &Path, kind: &str, payload: &T) -> Result<(), DataFmtError> {
    let envelope = Envelope {
        fmt: FORMAT.to_string(),
        ver: SCHEMA_VERSION,
        kind: kind.to_string(),
        updated_at: now_rfc3339(),
        data: serde_json::to_value(payload)
            .map_err(|e| DataFmtError::Corrupt(format!("payload serialize: {e}")))?,
    };
    let json = serde_json::to_vec_pretty(&envelope)
        .map_err(|e| DataFmtError::Corrupt(format!("envelope serialize: {e}")))?;
    // Estate-first: crash-safe persistence via atomic-write-kit (the
    // estate's one implementation of tmp+rename) instead of a local
    // reimplementation.
    atomic_write::write_atomic(path, &json).map_err(|e| DataFmtError::Io(e.to_string()))
}

/// Load and validate an estate envelope, returning the typed payload.
///
/// Returns `Ok(None)` when the file does not exist (fresh start). All
/// other failures are [`DataFmtError`] — corrupt files surface instead of
/// silently starting empty: state loss should be loud at the loader, the
/// caller decides the fallback.
///
/// # Errors
///
/// [`DataFmtError`] for wrong format/kind, newer schema, corrupt content,
/// or read failures.
pub fn load<T: for<'de> Deserialize<'de>>(
    path: &Path,
    kind: &str,
) -> Result<Option<T>, DataFmtError> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(DataFmtError::Io(e.to_string())),
    };
    let envelope: Envelope = serde_json::from_slice(&bytes)
        .map_err(|e| DataFmtError::Corrupt(format!("envelope parse: {e}")))?;
    if envelope.fmt != FORMAT {
        return Err(DataFmtError::NotEstateData);
    }
    if envelope.kind != kind {
        return Err(DataFmtError::KindMismatch {
            expected: kind.to_string(),
            found: envelope.kind,
        });
    }
    if envelope.ver > SCHEMA_VERSION {
        return Err(DataFmtError::NewerVersion {
            found: envelope.ver,
            known: SCHEMA_VERSION,
        });
    }
    serde_json::from_value(envelope.data)
        .map(Some)
        .map_err(|e| DataFmtError::Corrupt(format!("payload parse: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct Sample {
        name: String,
        count: u32,
    }

    fn tmp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "datafmt-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ))
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq, estate_data_derive::EstateData)]
    #[estate_data(kind = "test.derived-state")]
    struct DerivedSample {
        lanes: u32,
    }

    #[test]
    fn derive_estate_data_round_trip() {
        use crate::datafmt::EstateData as _;
        let path = tmp_path("derived");
        let sample = DerivedSample { lanes: 3 };
        sample.save(&path).expect("save via derive");
        assert_eq!(DerivedSample::KIND, "test.derived-state");
        let restored = DerivedSample::load(&path).expect("load").expect("exists");
        assert_eq!(restored, sample);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn save_load_round_trip() {
        let path = tmp_path("roundtrip");
        let sample = Sample {
            name: "alpha".into(),
            count: 7,
        };
        save(&path, "test.sample", &sample).expect("save");
        let restored: Sample = load(&path, "test.sample").expect("load").expect("exists");
        assert_eq!(restored, sample);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn envelope_shape_is_self_describing() {
        let path = tmp_path("shape");
        save(
            &path,
            "test.sample",
            &Sample {
                name: "x".into(),
                count: 1,
            },
        )
        .expect("save");
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).expect("read")).expect("json");
        assert_eq!(v["fmt"], FORMAT);
        assert_eq!(v["ver"], SCHEMA_VERSION);
        assert_eq!(v["kind"], "test.sample");
        assert!(v["updated_at"].as_str().expect("rfc3339").contains("T"));
        assert!(v["data"].is_object());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_file_is_none() {
        let path = tmp_path("missing");
        let result: Option<Sample> = load(&path, "test.sample").expect("ok");
        assert!(result.is_none());
    }

    #[test]
    fn kind_mismatch_is_rejected() {
        let path = tmp_path("kindmismatch");
        save(
            &path,
            "test.sample",
            &Sample {
                name: "x".into(),
                count: 1,
            },
        )
        .expect("save");
        let err = load::<Sample>(&path, "other.kind").expect_err("must mismatch");
        assert!(matches!(err, DataFmtError::KindMismatch { .. }), "{err}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn non_envelope_file_is_rejected() {
        let path = tmp_path("notenvelope");
        std::fs::write(&path, r#"{"some": "bare blob"}"#).expect("write");
        let err = load::<Sample>(&path, "test.sample").expect_err("must reject");
        assert!(matches!(err, DataFmtError::Corrupt(_)), "{err}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn newer_version_is_rejected() {
        let path = tmp_path("newerver");
        let envelope = format!(
            r#"{{"fmt":"{FORMAT}","ver":99,"kind":"test.sample","updated_at":"x","data":{{}}}}"#
        );
        std::fs::write(&path, envelope).expect("write");
        let err = load::<Sample>(&path, "test.sample").expect_err("must reject");
        assert!(
            matches!(
                err,
                DataFmtError::NewerVersion {
                    found: 99,
                    known: 1
                }
            ),
            "{err}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn atomic_write_leaves_no_tmp() {
        let path = tmp_path("atomic");
        save(
            &path,
            "test.sample",
            &Sample {
                name: "x".into(),
                count: 1,
            },
        )
        .expect("save");
        let tmp = path.with_extension("tmp");
        assert!(!tmp.exists(), "tmp file must be renamed away");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn deterministic_payload_for_equal_state() {
        // BTreeMap payload: equal state serializes to identical `data`
        // bytes (the envelope's updated_at is MEANT to differ — it marks
        // when each write happened).
        let mut a = BTreeMap::new();
        a.insert("b", 2u32);
        a.insert("a", 1u32);
        let mut b = BTreeMap::new();
        b.insert("a", 1u32);
        b.insert("b", 2u32);
        let pa = tmp_path("det-a");
        let pb = tmp_path("det-b");
        save(&pa, "test.map", &a).expect("save a");
        save(&pb, "test.map", &b).expect("save b");
        let va: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&pa).expect("read a")).expect("json a");
        let vb: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&pb).expect("read b")).expect("json b");
        assert_eq!(
            va["data"], vb["data"],
            "equal state must serialize identically"
        );
        assert_eq!(va["fmt"], vb["fmt"]);
        assert_eq!(va["ver"], vb["ver"]);
        let _ = std::fs::remove_file(&pa);
        let _ = std::fs::remove_file(&pb);
    }
}

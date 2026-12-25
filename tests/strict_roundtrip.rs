use rand_pcg::Lcg64Xsh32;
use rust_serialization_benchmark::datasets::log::{Log, Logs};
use rust_serialization_benchmark::datasets::mesh::{Mesh, Triangle};
use rust_serialization_benchmark::datasets::minecraft_savedata::{Player, Players};
use rust_serialization_benchmark::datasets::mk48::{Update, Updates};
use rust_serialization_benchmark::datasets::telemetry::{TelemetryBatch, TelemetryRecord};
use rust_serialization_benchmark::datasets::BorrowableData;
use rust_serialization_benchmark::generate_vec;

const STATE: u64 = 3141592653;
const STREAM: u64 = 5897932384;

#[test]
fn deterministic_generation_all_datasets() {
    let mut rng1 = Lcg64Xsh32::new(STATE, STREAM);
    let mut rng2 = Lcg64Xsh32::new(STATE, STREAM);

    let logs1 = Logs {
        logs: generate_vec::<_, Log>(&mut rng1, 10..11),
    };
    let logs2 = Logs {
        logs: generate_vec::<_, Log>(&mut rng2, 10..11),
    };
    assert!(logs1 == logs2);

    let mesh1 = Mesh {
        triangles: generate_vec::<_, Triangle>(&mut rng1, 10..11),
    };
    let mesh2 = Mesh {
        triangles: generate_vec::<_, Triangle>(&mut rng2, 10..11),
    };
    assert!(mesh1 == mesh2);

    let mc1 = Players {
        players: generate_vec::<_, Player>(&mut rng1, 4..5),
    };
    let mc2 = Players {
        players: generate_vec::<_, Player>(&mut rng2, 4..5),
    };
    assert!(mc1 == mc2);

    let mk1 = Updates {
        updates: generate_vec::<_, Update>(&mut rng1, 5..6),
    };
    let mk2 = Updates {
        updates: generate_vec::<_, Update>(&mut rng2, 5..6),
    };
    assert!(mk1 == mk2);

    let tel1 = TelemetryBatch {
        records: generate_vec::<_, TelemetryRecord>(&mut rng1, 16..17),
    };
    let tel2 = TelemetryBatch {
        records: generate_vec::<_, TelemetryRecord>(&mut rng2, 16..17),
    };
    assert_eq!(tel1, tel2);

    // Verify harsh telemetry characteristics are actually present
    assert!(tel1
        .records
        .iter()
        .any(|r| r.trace_id >= (1u64 << 56) && !r.payload.is_empty()));
}

#[cfg(feature = "bincode-next")]
fn check_bincode<
    C: bincode_next::config::Config<Mode = bincode_next::config::FingerprintDisabled>,
>(
    batch: &TelemetryBatch,
    cfg: C,
) {
    let bytes = bincode_next::encode_to_vec(batch, cfg).unwrap();
    let (decoded, _): (TelemetryBatch, usize) =
        bincode_next::decode_from_slice(&bytes, cfg).unwrap();
    assert_eq!(decoded, *batch);

    let borrowed = <TelemetryBatch as BorrowableData>::Borrowed::from(batch);
    let (decoded_borrowed, _): (<TelemetryBatch as BorrowableData>::Borrowed<'_>, usize) =
        bincode_next::borrow_decode_from_slice(&bytes, cfg).unwrap();
    assert!(decoded_borrowed == borrowed);
    assert_eq!(TelemetryBatch::from(decoded_borrowed), *batch);
}

#[cfg(feature = "bincode-next")]
#[test]
fn strict_bincode_next_roundtrip() {
    use bincode_next::config;
    let mut rng = Lcg64Xsh32::new(STATE, STREAM);
    let batch = TelemetryBatch {
        records: generate_vec::<_, TelemetryRecord>(&mut rng, 32..33),
    };

    check_bincode(&batch, config::standard());
    check_bincode(&batch, config::standard().with_fixed_int_encoding());
    check_bincode(&batch, config::standard().with_cbor_format());
}

#[cfg(feature = "serde_json")]
#[test]
fn strict_serde_json_roundtrip() {
    let mut rng = Lcg64Xsh32::new(STATE, STREAM);
    let batch = TelemetryBatch {
        records: generate_vec::<_, TelemetryRecord>(&mut rng, 32..33),
    };
    let json = serde_json::to_vec(&batch).unwrap();
    let decoded: TelemetryBatch = serde_json::from_slice(&json).unwrap();
    assert_eq!(decoded, batch);

    // JSON strings with escape sequences (\", \\, \n) cannot be borrowed zero-copy as &str.
    assert!(
        serde_json::from_slice::<<TelemetryBatch as BorrowableData>::Borrowed<'_>>(&json).is_err()
    );
}

#[cfg(feature = "rkyv")]
#[test]
fn strict_rkyv_roundtrip() {
    let mut rng = Lcg64Xsh32::new(STATE, STREAM);
    let batch = TelemetryBatch {
        records: generate_vec::<_, TelemetryRecord>(&mut rng, 32..33),
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&batch).unwrap();
    let archived = rkyv::access::<
        rust_serialization_benchmark::datasets::telemetry::ArchivedTelemetryBatch,
        rkyv::rancor::Error,
    >(&bytes)
    .unwrap();
    let decoded: TelemetryBatch =
        rkyv::deserialize::<TelemetryBatch, rkyv::rancor::Error>(archived).unwrap();
    assert_eq!(decoded, batch);
}

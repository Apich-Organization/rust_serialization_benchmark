//! Embedded benchmark data, throughput calculator, and statistical helpers.

use crate::i18n::Lang;
use schema::stats::{self, AggregateCrateScore};
use schema::{Bench, Config, Results};
use std::collections::HashSet;

const LATEST_RAW: &str = include_str!("latest.json");
const CONFIG_RAW: &str = include_str!("config.json");
pub const LATEST_DATE: &str = include_str!("latest_date.txt");

pub fn load_results() -> Results {
    serde_json::from_str(LATEST_RAW).expect("valid latest.json")
}

pub fn load_config() -> Config {
    serde_json::from_str(CONFIG_RAW).expect("valid config.json")
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Compression {
    None,
    Zlib,
    Zstd,
}

impl Compression {
    pub const ALL: [Compression; 3] = [Compression::None, Compression::Zlib, Compression::Zstd];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Uncompressed",
            Self::Zlib => "Zlib",
            Self::Zstd => "Zstd",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::None => "无压缩",
            Self::Zlib => "Zlib",
            Self::Zstd => "Zstd",
        }
    }

    /// Approximate compression speed in seconds for `bytes` when measured time is absent.
    pub fn serialize_seconds(self, bytes: u64) -> f64 {
        let mb = bytes as f64 / 1_000_000.0;
        match self {
            Self::None => 0.0,
            Self::Zlib => mb / 50.0,
            Self::Zstd => mb / 250.0,
        }
    }

    /// Approximate decompression speed in seconds for `bytes`.
    pub fn deserialize_seconds(self, bytes: u64) -> f64 {
        let mb = bytes as f64 / 1_000_000.0;
        match self {
            Self::None => 0.0,
            Self::Zlib => mb / 350.0,
            Self::Zstd => mb / 1000.0,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Mode {
    Serialize,
    Deserialize,
    RoundTrip,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Serialize, Mode::Deserialize, Mode::RoundTrip];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Serialize, Lang::En) => "Serialize",
            (Self::Serialize, Lang::Zh) => "序列化",
            (Self::Deserialize, Lang::En) => "Deserialize",
            (Self::Deserialize, Lang::Zh) => "反序列化",
            (Self::RoundTrip, Lang::En) => "Round-trip",
            (Self::RoundTrip, Lang::Zh) => "往返（序列化 + 反序列化）",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Serialize => "serialize",
            Self::Deserialize => "deserialize",
            Self::RoundTrip => "roundtrip",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "deserialize" => Self::Deserialize,
            "roundtrip" => Self::RoundTrip,
            _ => Self::Serialize,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Bottleneck {
    Bandwidth,
    Cpu,
}

impl Bottleneck {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Bandwidth, Lang::En) => "Bandwidth",
            (Self::Bandwidth, Lang::Zh) => "带宽受限",
            (Self::Cpu, Lang::En) => "CPU",
            (Self::Cpu, Lang::Zh) => "CPU 受限",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CalcRow {
    pub feature: String,
    pub crate_name: String,
    pub version: String,
    pub encoding: Option<String>,
    pub compression: Compression,
    pub limit: Bottleneck,
    pub messages_per_second: f64,
    pub throughput_mb_s: f64,
    pub wire_bytes: u64,
    pub relative: f64,
}

fn best_nanos(b: Option<&Bench>) -> Option<f64> {
    match b? {
        Bench::Nanos(v) => v.iter().copied().reduce(f64::min),
        _ => None,
    }
}

fn best_bytes(b: Option<&Bench>) -> Option<u64> {
    match b? {
        Bench::Bytes(v) => v.iter().copied().min(),
        _ => None,
    }
}

pub fn dataset_message_meta(config: &Config, dataset: &str, lang: Lang) -> (u32, String) {
    if let Some(suite) = config.suites.get(dataset) {
        let count = suite.message_count.unwrap_or_else(|| match dataset {
            "log" => 10_000,
            "mesh" => 1,
            "minecraft_savedata" => 500,
            "mk48" => 1_000,
            "telemetry" => 500,
            _ => 1,
        });
        let unit = match lang {
            Lang::En => suite
                .message_unit
                .clone()
                .unwrap_or_else(|| "messages".into()),
            Lang::Zh => suite
                .message_unit_zh
                .clone()
                .unwrap_or_else(|| "条消息".into()),
        };
        (count, unit)
    } else {
        (1, lang.t("messages", "条消息").to_string())
    }
}

pub fn calc_throughput(
    results: &Results,
    config: &Config,
    dataset_name: &str,
    bandwidth_tb_month: f64,
    cpus: f64,
    enabled_compressions: &[Compression],
    mode: Mode,
) -> Vec<CalcRow> {
    let Some(dataset) = results.datasets.get(dataset_name) else {
        return Vec::new();
    };
    let (messages_per_bench, _) = dataset_message_meta(config, dataset_name, Lang::En);
    let bandwidth_bytes_per_sec =
        (bandwidth_tb_month.max(0.001) * 1_000_000_000_000.0) / (30.4 * 24.0 * 3600.0);
    let cpus = cpus.max(0.001);

    let mut rows = Vec::new();
    for (feature, feat_data) in &dataset.features {
        let Some(ser_ns) = best_nanos(feat_data.benches.get("serialize")) else {
            continue;
        };
        let de_ns = best_nanos(feat_data.benches.get("deserialize"));
        if mode != Mode::Serialize && de_ns.is_none() {
            continue;
        }
        let Some(raw_bytes) = best_bytes(feat_data.benches.get("size")) else {
            continue;
        };
        let zlib_bytes = best_bytes(feat_data.benches.get("zlib")).unwrap_or(raw_bytes);
        let zstd_bytes = best_bytes(feat_data.benches.get("zstd")).unwrap_or(raw_bytes);
        let zstd_ns = best_nanos(feat_data.benches.get("zstd_time"));
        let zlib_ns = best_nanos(feat_data.benches.get("zlib_time"));
        let zstd_de_ns = best_nanos(feat_data.benches.get("zstd_decompress_time"));

        let ser_s = ser_ns / 1e9;
        let de_s = de_ns.unwrap_or(0.0) / 1e9;

        let pkg = results.features.get(feature);
        let crate_name = pkg
            .map(|p| p.crate_name.clone())
            .unwrap_or_else(|| feature.clone());
        let version = pkg.map(|p| p.version.clone()).unwrap_or_default();
        let encoding = config.common_encodings.get(feature).cloned();

        for &comp in enabled_compressions {
            let (wire_bytes, comp_ser_s, comp_de_s) = match comp {
                Compression::None => (raw_bytes, 0.0, 0.0),
                Compression::Zlib => (
                    zlib_bytes,
                    zlib_ns
                        .map(|n| n / 1e9)
                        .unwrap_or_else(|| comp.serialize_seconds(raw_bytes)),
                    comp.deserialize_seconds(raw_bytes),
                ),
                Compression::Zstd => (
                    zstd_bytes,
                    zstd_ns
                        .map(|n| n / 1e9)
                        .unwrap_or_else(|| comp.serialize_seconds(raw_bytes)),
                    zstd_de_ns
                        .map(|n| n / 1e9)
                        .unwrap_or_else(|| comp.deserialize_seconds(raw_bytes)),
                ),
            };

            let limit_bw = bandwidth_bytes_per_sec
                / (wire_bytes.max(1) * if mode == Mode::RoundTrip { 2 } else { 1 }) as f64;

            let total_ser = ser_s + comp_ser_s;
            let total_de = de_s + comp_de_s;
            let cpu_time = match mode {
                Mode::Serialize => total_ser,
                Mode::Deserialize => total_de,
                Mode::RoundTrip => total_ser + total_de,
            };
            let limit_cpu = cpus / cpu_time.max(1e-12);

            let (benches_per_sec, limit) = if limit_bw < limit_cpu {
                (limit_bw, Bottleneck::Bandwidth)
            } else {
                (limit_cpu, Bottleneck::Cpu)
            };

            rows.push(CalcRow {
                feature: feature.clone(),
                crate_name: crate_name.clone(),
                version: version.clone(),
                encoding: encoding.clone(),
                compression: comp,
                limit,
                messages_per_second: benches_per_sec * messages_per_bench as f64,
                throughput_mb_s: benches_per_sec * (wire_bytes as f64 / 1_000_000.0),
                wire_bytes,
                relative: 0.0,
            });
        }
    }

    rows.sort_by(|a, b| {
        b.messages_per_second
            .partial_cmp(&a.messages_per_second)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let max = rows
        .iter()
        .map(|r| r.messages_per_second)
        .fold(0.0, f64::max);
    if max > 0.0 {
        for r in &mut rows {
            r.relative = r.messages_per_second / max;
        }
    }

    let mut seen = HashSet::new();
    rows.retain(|r| seen.insert(r.feature.clone()));
    rows
}

pub fn cross_dataset_summary(results: &Results) -> Vec<AggregateCrateScore> {
    stats::compute_cross_dataset_summary(results)
}

pub fn format_nanos(ns: f64) -> String {
    if ns >= 1_000_000.0 {
        format!("{:.2} ms", ns / 1_000_000.0)
    } else if ns >= 1_000.0 {
        format!("{:.2} µs", ns / 1_000.0)
    } else {
        format!("{ns:.1} ns")
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000 {
        format!("{:.2} MB", bytes as f64 / 1_000_000.0)
    } else if bytes >= 1_000 {
        format!("{:.1} KB", bytes as f64 / 1_000.0)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_rate(mps: f64) -> String {
    if mps >= 1_000_000.0 {
        format!("{:.2} M/s", mps / 1_000_000.0)
    } else if mps >= 1_000.0 {
        format!("{:.1} K/s", mps / 1_000.0)
    } else {
        format!("{mps:.1}/s")
    }
}

use cargo_metadata::Metadata;
use clap::Parser;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

use schema::{Bench, ConfidenceInterval, Config, PackageId, Results};

#[derive(Parser, Debug)]
#[command(name = "parser")]
#[command(about = "Parses benchmark logs from rust_serialization_benchmark into JSON", long_about = None)]
struct Args {
    log: PathBuf,
    #[arg(long)]
    config: PathBuf,
    #[arg(long)]
    meta: PathBuf,
    #[arg(long)]
    rustc_info: PathBuf,
    #[arg(long)]
    cpu_info: Option<PathBuf>,
    #[arg(short, long)]
    output: PathBuf,
}

fn parse_time(s: &str) -> f64 {
    let (n, unit) = s.split_once(' ').unwrap();
    let factor = match unit {
        "ns" => 1.0,
        "µs" => 1_000.0,
        "ms" => 1_000_000.0,
        "s" => 1_000_000_000.0,
        _ => panic!("unrecognized unit of time: {unit}"),
    };
    n.parse::<f64>().unwrap() * factor
}

pub fn parse_log(
    log: &str,
    config: &Config,
    metadata: &Metadata,
    rustc_info: String,
    cpu_info: Option<String>,
) -> Results {
    let time_benches_re = Regex::new(
        r"(?m)^(?<suite>[a-z0-9_\-]+)\/(?<feature>[a-z0-9_\-]+)\/(?<bench>[a-z0-9_\-]+)(?: \((?<variant>[a-z0-9_\-+ ,]*)\))?\s+time:\s+\[(?<lo>\d+\.\d+ [µnm]?s) (?<time>\d+\.\d+ [µnm]?s) (?<hi>\d+\.\d+ [µnm]?s)\]",
    )
    .unwrap();
    let size_benches_re = Regex::new(
        r"(?m)^(?<dataset>[a-z0-9_\-]+)\/(?<feature>[a-z0-9_\-]+)\/(?<bench>size|zlib|zstd)(?: \((?<variant>[a-z0-9_\-+ ,]*)\))? (?<size>\d+)",
    )
    .unwrap();

    let mut results = Results {
        cpu_info,
        rustc_info,
        ..Default::default()
    };

    for capture in time_benches_re.captures_iter(log) {
        let feature = &capture["feature"];
        results
            .features
            .entry(feature.to_string())
            .or_insert_with(|| find_package_id(feature, config, metadata));

        let dataset = results
            .datasets
            .entry(capture["suite"].to_string())
            .or_default();
        let package = dataset.features.entry(feature.to_string()).or_default();
        let bench = package
            .benches
            .entry(capture["bench"].to_string())
            .or_insert(Bench::nanos());
        let values = bench.unwrap_nanos();

        let value = parse_time(&capture["time"]);
        let ci = ConfidenceInterval {
            lower: parse_time(&capture["lo"]),
            upper: parse_time(&capture["hi"]),
        };
        if let Some(variant) = capture.name("variant") {
            let v = variant.as_str().to_string();
            values.variants.insert(v.clone(), value);
            values.ci_variants.insert(v, ci);
        } else {
            values.primary = Some(value);
            values.ci_primary = Some(ci);
        }
    }

    for capture in size_benches_re.captures_iter(log) {
        let feature = &capture["feature"];
        results
            .features
            .entry(feature.to_string())
            .or_insert_with(|| find_package_id(feature, config, metadata));

        let dataset = results
            .datasets
            .entry(capture["dataset"].to_string())
            .or_default();
        let package = dataset.features.entry(feature.to_string()).or_default();
        let bench = package
            .benches
            .entry(capture["bench"].to_string())
            .or_insert(Bench::bytes());
        let values = bench.unwrap_bytes();

        let value = capture["size"].parse().unwrap();
        if let Some(variant) = capture.name("variant") {
            values.variants.insert(variant.as_str().to_string(), value);
        } else {
            values.primary = Some(value);
        }
    }

    results
}

fn main() {
    let args = Args::parse();

    let log = fs::read_to_string(&args.log).unwrap();
    let config = Config::read(&args.config);
    let metadata =
        serde_json::from_str::<Metadata>(&fs::read_to_string(args.meta).unwrap()).unwrap();
    let rustc_info = fs::read_to_string(&args.rustc_info).unwrap();
    let cpu_info = args
        .cpu_info
        .as_ref()
        .map(|path| fs::read_to_string(path).unwrap());

    let results = parse_log(&log, &config, &metadata, rustc_info, cpu_info);
    fs::write(args.output, serde_json::to_string(&results).unwrap()).unwrap();
}

fn find_package_id(feature: &str, config: &Config, metadata: &Metadata) -> PackageId {
    if let Some(package_id) = config.crate_matching.get(feature) {
        PackageId {
            crate_name: package_id.crate_name.clone(),
            version: find_package_version(
                &package_id.crate_name,
                Some(&package_id.version),
                metadata,
            ),
        }
    } else {
        PackageId {
            crate_name: feature.to_string(),
            version: find_package_version(feature, None, metadata),
        }
    }
}

fn find_package_version(name: &str, version_req: Option<&str>, metadata: &Metadata) -> String {
    let packages: Vec<_> = metadata
        .packages
        .iter()
        .filter(|pkg| {
            pkg.name.as_str() == name
                && version_req
                    .map(|version_str| {
                        version_str
                            .parse::<semver::VersionReq>()
                            .unwrap_or_else(|err| {
                                panic!("invalid version spec in config: {version_str:?} - {err}")
                            })
                    })
                    .is_none_or(|req| req.matches(&pkg.version))
        })
        .collect();
    match *packages {
        [one_match] => one_match.version.to_string(),
        [] => panic!("package {name:?} with version {version_req:?} not found in crate metadata"),
        _ => panic!(
            "package {name:?} with version {version_req:?} matches multiple crates in crate \
            metadata"
        ),
    }
}

/// Check that the config exists, is valid json, and all the items in the crate mapping can be
/// found in the metadata
#[test]
fn check_config() {
    use cargo_metadata::{CargoOpt::AllFeatures, MetadataCommand};
    use std::path::Path;

    let config = Config::read(Path::new("../config.json"));

    let metadata_output = MetadataCommand::new()
        .features(AllFeatures)
        .cargo_command()
        .output()
        .expect("should execute");
    assert!(metadata_output.status.success());
    let metadata = serde_json::from_slice(&metadata_output.stdout).unwrap();

    for package_id in config.crate_matching.values() {
        let _ = find_package_version(&package_id.crate_name, Some(&package_id.version), &metadata);
    }
}

#[test]
fn test_parse_time_and_ci() {
    use cargo_metadata::{CargoOpt::AllFeatures, MetadataCommand};
    use std::path::Path;

    let config = Config::read(Path::new("../config.json"));
    let metadata_output = MetadataCommand::new()
        .features(AllFeatures)
        .cargo_command()
        .output()
        .expect("should execute");
    assert!(metadata_output.status.success());
    let metadata = serde_json::from_slice(&metadata_output.stdout).unwrap();

    let sample_log = "\
telemetry/bincode-next/serialize\n                        time:   [100.00 µs 105.00 µs 110.00 µs]\n\
telemetry/bincode-next/serialize (fixed)\n                        time:   [1.1000 ms 1.2000 ms 1.3000 ms]\n\
telemetry/bincode-next/size 12345\n\
telemetry/bincode-next/zlib 6789\n\
telemetry/bincode-next/zstd 6000\n\
telemetry/bincode-next/zstd_time time:   [50.000 µs 50.000 µs 50.000 µs]\n\
telemetry/bincode-next/zstd_decompress_time time:   [12.000 µs 12.000 µs 12.000 µs]\n\
telemetry/bincode-next/zlib_time time:   [80.000 µs 80.000 µs 80.000 µs]\n";

    let results = parse_log(sample_log, &config, &metadata, "rustc 1.102".into(), None);
    let ds = &results.datasets["telemetry"];
    let feat = &ds.features["bincode-next"];

    let ser = match &feat.benches["serialize"] {
        Bench::Nanos(v) => v,
        _ => panic!("expected nanos"),
    };
    assert!((ser.primary.unwrap() - 105_000.0).abs() < 1e-6);
    let ci = ser.ci_primary.unwrap();
    assert!((ci.lower - 100_000.0).abs() < 1e-6);
    assert!((ci.upper - 110_000.0).abs() < 1e-6);
    assert!((ser.variants["fixed"] - 1_200_000.0).abs() < 1e-6);
    assert!((ser.ci_variants["fixed"].upper - 1_300_000.0).abs() < 1e-6);

    assert!(feat.benches.contains_key("zstd_decompress_time"));
    assert!(feat.benches.contains_key("zlib_time"));
}

use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
    path::Path,
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PackageId {
    #[serde(alias = "name")]
    pub crate_name: String,
    pub version: String,
}

impl PackageId {
    pub fn crates_io_url(&self) -> String {
        format!(
            "https://crates.io/crates/{}/{}",
            self.crate_name, self.version
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Suite {
    pub description: String,
    #[serde(default)]
    pub description_zh: Option<String>,
    #[serde(default)]
    pub borrowable: bool,
    #[serde(default)]
    pub message_count: Option<u32>,
    #[serde(default)]
    pub message_unit: Option<String>,
    #[serde(default)]
    pub message_unit_zh: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Config {
    /// Benchmark suite information
    pub suites: HashMap<String, Suite>,
    /// Do-not-edit message inserted into the readme.md file warning contributors to modify the
    /// template instead
    pub do_not_edit_message: String,
    /// Information for distinguishing the appropriate crate for benchmarks whose name doesn't match
    /// the name of the crate, perhaps because multiple versions of that crate are being benchmarked
    pub crate_matching: HashMap<String, PackageId>,
    /// Information indicating which common encodings are implemented by the given libraries being
    /// benchmarked so that they can be compared side-by-side more directly; the keys are feature
    /// names and the values are names of common encodings
    pub common_encodings: HashMap<String, String>,
}

impl Config {
    pub fn read(path: &Path) -> Self {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Results {
    pub cpu_info: Option<String>,
    pub rustc_info: String,
    pub datasets: BTreeMap<String, Dataset>,
    pub features: Features,
}

pub type Features = BTreeMap<String, PackageId>;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Dataset {
    pub features: BTreeMap<String, Feature>,
}

/// Represents the name of a benchmarked feature in the output, annotated with the name of the
/// common encoding it implements if we know it.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct FeatureName<'a> {
    pub name: &'a str,
    pub common_encoding: Option<&'a str>,
}

impl Ord for FeatureName<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Order by:
        // 1. the common encoding (if we know it), falling back to the feature name
        // 2. features that have a known common encoding come first
        // 3. finally, within the same common encoding order by the feature name
        let this = (
            self.common_encoding.unwrap_or(self.name),
            self.common_encoding.is_none(),
            self.name,
        );
        let that = (
            other.common_encoding.unwrap_or(other.name),
            other.common_encoding.is_none(),
            other.name,
        );
        this.cmp(&that)
    }
}

impl PartialOrd<Self> for FeatureName<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Dataset {
    /// Groups features together with the given config, annotating them with the common encoding
    /// names from the config and returning a map that orders them according to that logic.
    pub fn grouped_features<'a>(
        &'a self,
        config: &'a Config,
    ) -> BTreeMap<FeatureName<'a>, &'a Feature> {
        self.features
            .iter()
            .map(|(name, feature)| {
                (
                    FeatureName {
                        name: name.as_str(),
                        common_encoding: config.common_encodings.get(name).map(String::as_str),
                    },
                    feature,
                )
            })
            .collect()
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Feature {
    pub benches: HashMap<String, Bench>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Bench {
    Nanos(Values<f64>),
    Bytes(Values<u64>),
}

impl Bench {
    pub fn nanos() -> Bench {
        Bench::Nanos(Values::default())
    }

    pub fn bytes() -> Bench {
        Bench::Bytes(Values::default())
    }

    pub fn unwrap_nanos(&mut self) -> &mut Values<f64> {
        match self {
            Bench::Nanos(b) => b,
            _ => panic!("expected nanos bench"),
        }
    }

    pub fn unwrap_bytes(&mut self) -> &mut Values<u64> {
        match self {
            Bench::Bytes(b) => b,
            _ => panic!("expected bytes bench"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct ConfidenceInterval {
    pub lower: f64,
    pub upper: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Values<T> {
    pub primary: Option<T>,
    pub variants: BTreeMap<String, T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ci_primary: Option<ConfidenceInterval>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ci_variants: BTreeMap<String, ConfidenceInterval>,
}

impl<T> Default for Values<T> {
    fn default() -> Self {
        Self {
            primary: None,
            variants: BTreeMap::new(),
            ci_primary: None,
            ci_variants: BTreeMap::new(),
        }
    }
}

impl<T> Values<T> {
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.variants.values().chain(self.primary.as_ref())
    }

    pub fn best_f64(&self) -> Option<f64>
    where
        T: Copy + Into<f64>,
    {
        self.iter().map(|&v| v.into()).reduce(f64::min)
    }
}

pub mod stats {
    use super::{Bench, ConfidenceInterval, Dataset, Results};
    use std::cmp::Ordering;
    use std::collections::{BTreeMap, BTreeSet};

    /// Computes throughput in MB/s (base-10 megabytes per second) from a payload
    /// size in bytes and an execution time in nanoseconds.
    pub fn throughput_mb_s(size_bytes: u64, nanos: f64) -> f64 {
        if nanos <= 0.0 || !nanos.is_finite() {
            return 0.0;
        }
        (size_bytes as f64 / 1_000_000.0) / (nanos / 1_000_000_000.0)
    }

    /// Computes compressed-to-raw ratio (lower means better compression).
    pub fn compression_ratio(compressed: u64, raw: u64) -> f64 {
        if raw == 0 {
            return 0.0;
        }
        compressed as f64 / raw as f64
    }

    /// Computes the symmetric relative half-width of a confidence interval in percent.
    pub fn ci_relative_half_width_pct(estimate: f64, ci: &ConfidenceInterval) -> f64 {
        if estimate <= 0.0 || !estimate.is_finite() {
            return 0.0;
        }
        let half = (ci.upper - ci.lower).abs() * 0.5;
        (half / estimate) * 100.0
    }

    /// Fleming–Wallace geometric mean of positive finite values.
    pub fn geometric_mean(values: &[f64]) -> Option<f64> {
        let mut sum_ln = 0.0;
        let mut count = 0usize;
        for &v in values {
            if v > 0.0 && v.is_finite() {
                sum_ln += v.ln();
                count += 1;
            }
        }
        if count == 0 {
            None
        } else {
            Some((sum_ln / count as f64).exp())
        }
    }

    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    pub struct AggregateCrateScore {
        pub feature: String,
        pub crate_name: String,
        pub version: String,
        pub datasets_covered: usize,
        pub serialize_pct: Option<f64>,
        pub deserialize_pct: Option<f64>,
        pub size_pct: Option<f64>,
        pub zstd_pct: Option<f64>,
        pub overall_pct: f64,
    }

    fn dataset_best(dataset: &Dataset, col: &str) -> Option<f64> {
        dataset
            .features
            .values()
            .filter_map(|f| f.benches.get(col))
            .filter_map(|b| match b {
                Bench::Nanos(v) => v.iter().copied().reduce(f64::min),
                Bench::Bytes(v) => v.iter().copied().min().map(|n| n as f64),
            })
            .reduce(f64::min)
    }

    fn crate_best(feature: &super::Feature, col: &str) -> Option<f64> {
        feature.benches.get(col).and_then(|b| match b {
            Bench::Nanos(v) => v.iter().copied().reduce(f64::min),
            Bench::Bytes(v) => v.iter().copied().min().map(|n| n as f64),
        })
    }

    /// Computes per-crate Fleming–Wallace geometric mean scores (0–100%, higher is better)
    /// across all datasets present in `results`.
    pub fn compute_cross_dataset_summary(results: &Results) -> Vec<AggregateCrateScore> {
        let mut all_features = BTreeSet::new();
        for ds in results.datasets.values() {
            for feat in ds.features.keys() {
                all_features.insert(feat.clone());
            }
        }

        let mut per_ds_mins: BTreeMap<&str, [Option<f64>; 4]> = BTreeMap::new();
        for (name, ds) in &results.datasets {
            per_ds_mins.insert(
                name.as_str(),
                [
                    dataset_best(ds, "serialize"),
                    dataset_best(ds, "deserialize"),
                    dataset_best(ds, "size"),
                    dataset_best(ds, "zstd"),
                ],
            );
        }

        let mut scores = Vec::new();
        for feature in all_features {
            let mut ser_ratios = Vec::new();
            let mut de_ratios = Vec::new();
            let mut size_ratios = Vec::new();
            let mut zstd_ratios = Vec::new();
            let mut datasets_covered = 0usize;

            for (ds_name, ds) in &results.datasets {
                let Some(feat_data) = ds.features.get(&feature) else {
                    continue;
                };
                datasets_covered += 1;
                let mins = per_ds_mins[ds_name.as_str()];
                if let (Some(min), Some(val)) = (mins[0], crate_best(feat_data, "serialize")) {
                    if val > 0.0 {
                        ser_ratios.push((min / val) * 100.0);
                    }
                }
                if let (Some(min), Some(val)) = (mins[1], crate_best(feat_data, "deserialize")) {
                    if val > 0.0 {
                        de_ratios.push((min / val) * 100.0);
                    }
                }
                if let (Some(min), Some(val)) = (mins[2], crate_best(feat_data, "size")) {
                    if val > 0.0 {
                        size_ratios.push((min / val) * 100.0);
                    }
                }
                if let (Some(min), Some(val)) = (mins[3], crate_best(feat_data, "zstd")) {
                    if val > 0.0 {
                        zstd_ratios.push((min / val) * 100.0);
                    }
                }
            }

            let serialize_pct = geometric_mean(&ser_ratios);
            let deserialize_pct = geometric_mean(&de_ratios);
            let size_pct = geometric_mean(&size_ratios);
            let zstd_pct = geometric_mean(&zstd_ratios);

            let dims: Vec<f64> = [serialize_pct, deserialize_pct, size_pct, zstd_pct]
                .into_iter()
                .flatten()
                .collect();
            let overall_pct = geometric_mean(&dims).unwrap_or(0.0);

            let pkg = results.features.get(&feature);
            scores.push(AggregateCrateScore {
                crate_name: pkg
                    .map(|p| p.crate_name.clone())
                    .unwrap_or_else(|| feature.clone()),
                version: pkg.map(|p| p.version.clone()).unwrap_or_default(),
                feature,
                datasets_covered,
                serialize_pct,
                deserialize_pct,
                size_pct,
                zstd_pct,
                overall_pct,
            });
        }

        scores.sort_by(|a, b| {
            b.overall_pct
                .partial_cmp(&a.overall_pct)
                .unwrap_or(Ordering::Equal)
        });
        scores
    }
}

#[cfg(test)]
mod tests {
    use super::stats::*;
    use super::*;

    #[test]
    fn test_geometric_mean_and_throughput() {
        let gm = geometric_mean(&[100.0, 25.0]).unwrap();
        assert!((gm - 50.0).abs() < 1e-9);
        assert!(geometric_mean(&[]).is_none());

        let mb_s = throughput_mb_s(1_000_000, 1_000_000.0); // 1MB in 1ms => 1000 MB/s
        assert!((mb_s - 1000.0).abs() < 1e-9);

        let ci = ConfidenceInterval {
            lower: 95.0,
            upper: 105.0,
        };
        assert!((ci_relative_half_width_pct(100.0, &ci) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_historical_json_backward_compat() {
        let path = Path::new("../../benchmark_results/2026-12-08_00-57-38.json");
        let raw = std::fs::read_to_string(path).unwrap();
        let results: Results = serde_json::from_str(&raw).unwrap();
        assert!(!results.datasets.is_empty());
        let summary = compute_cross_dataset_summary(&results);
        assert!(!summary.is_empty());
        assert!(summary[0].overall_pct > 0.0);
    }
}

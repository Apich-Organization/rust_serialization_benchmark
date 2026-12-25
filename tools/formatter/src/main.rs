use std::{
    borrow::Cow,
    collections::BTreeSet,
    fmt::{self, Display, Write},
    fs,
    path::PathBuf,
};

use clap::{Parser, ValueEnum};

use schema::{stats, Bench, Config, Dataset, FeatureName, Features, Results, Values};

#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum)]
enum Lang {
    En,
    #[value(name = "zh-CN")]
    ZhCn,
}

#[derive(Parser, Debug)]
#[command(name = "formatter")]
#[command(about = "Formats the README.md template using the parsed data from a benchmarking run")]
struct Args {
    input: PathBuf,
    #[arg(short, long)]
    config: PathBuf,
    #[arg(short, long)]
    template: PathBuf,
    #[arg(short, long)]
    date: String,
    #[arg(long, value_enum, default_value_t = Lang::En)]
    lang: Lang,
    #[arg(short, long)]
    output: PathBuf,
}

fn main() {
    let args = Args::parse();

    let config = Config::read(&args.config);

    let results =
        serde_json::from_str::<Results>(&fs::read_to_string(args.input).unwrap()).unwrap();
    let template = fs::read_to_string(args.template).unwrap();

    fs::write(
        args.output,
        format(&results, &config, &template, &args.date, args.lang).unwrap(),
    )
    .unwrap();
}

struct Tables {
    header: String,
    data: String,
    comparison: String,
}

struct Nanos(f64);

impl Display for Nanos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (value, suffix) = if self.0 > 1_000_000.0 {
            (self.0 / 1_000_000.0, "ms")
        } else if self.0 > 1_000.0 {
            (self.0 / 1_000.0, "µs")
        } else {
            (self.0, "ns")
        };
        let precision = 4usize.saturating_sub(value.log10().floor().max(0.0) as usize);
        write!(f, "{value:.precision$} {suffix}")
    }
}

struct Bytes(u64);

impl Display for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

struct Percent(f64, f64);

impl Display for Percent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}%", self.0 / self.1 * 100.0)
    }
}

fn format_values<T: Copy, U: Display>(
    values: &Values<T>,
    output: &mut String,
    display: impl Fn(T) -> U,
) -> fmt::Result {
    if let Some(value) = values.primary {
        write!(output, " {}", display(value))?;
    }

    for (name, value) in values.variants.iter() {
        write!(
            output,
            " <span title=\"{name}\">*{val}\\**</span>",
            val = display(*value)
        )?;
    }
    write!(output, " |")?;
    Ok(())
}

fn write_crate_row(
    output: &mut String,
    feature: FeatureName<'_>,
    features: &Features,
) -> fmt::Result {
    let package_id = features.get(feature.name).unwrap();
    if let Some(encoding) = feature.common_encoding {
        write!(
            output,
            "| {encoding}:<br> [{pkg} {version}][{feature}] |",
            pkg = package_id.crate_name,
            version = package_id.version,
            feature = feature.name,
        )
    } else {
        write!(
            output,
            "| [{pkg} {version}][{feature}] |",
            pkg = package_id.crate_name,
            version = package_id.version,
            feature = feature.name,
        )
    }
}

pub fn capitalize(s: &str) -> String {
    s.split('_')
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn column_label(col: &str, lang: Lang) -> Cow<'static, str> {
    match lang {
        Lang::En => Cow::Owned(capitalize(col)),
        Lang::ZhCn => Cow::Borrowed(match col {
            "serialize" => "序列化",
            "deserialize" => "反序列化",
            "borrow" => "借用解码",
            "size" => "大小",
            "zlib" => "Zlib",
            "zstd" => "Zstd",
            "zstd_time" => "Zstd 耗时",
            "access" => "访问",
            "read" => "读取",
            "update" => "原位更新",
            _ => return Cow::Owned(capitalize(col)),
        }),
    }
}

fn build_tables(
    features: &Features,
    dataset: &Dataset,
    config: &Config,
    columns: &[&str],
    placeholder: &str,
    lang: Lang,
) -> Result<Tables, fmt::Error> {
    let crate_col = match lang {
        Lang::En => "Crate",
        Lang::ZhCn => "Crate 库",
    };
    let mut header = format!("| {crate_col} |");
    for column in columns {
        write!(&mut header, " {} |", column_label(column, lang))?;
    }
    write!(&mut header, "\n|---|")?;
    for _ in columns {
        write!(&mut header, "--:|")?;
    }

    let mut data = String::new();
    let mut comparison = String::new();

    let mins = columns
        .iter()
        .cloned()
        .map(|col| {
            dataset
                .features
                .values()
                .filter_map(|feature| feature.benches.get(col))
                .map(|bench| match bench {
                    Bench::Nanos(values) => values.iter().cloned().reduce(f64::min).unwrap(),
                    Bench::Bytes(values) => values.iter().cloned().min().unwrap() as f64,
                })
                .reduce(f64::min)
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();

    for (feature, crate_) in dataset.grouped_features(config) {
        if columns.iter().any(|&c| crate_.benches.contains_key(c)) {
            write_crate_row(&mut data, feature, features)?;
            write_crate_row(&mut comparison, feature, features)?;

            for (&column, &min) in columns.iter().zip(mins.iter()) {
                if let Some(bench) = crate_.benches.get(column) {
                    match bench {
                        Bench::Nanos(values) => {
                            format_values(values, &mut data, Nanos)?;
                            format_values(values, &mut comparison, |x| Percent(min, x))?;
                        }
                        Bench::Bytes(values) => {
                            format_values(values, &mut data, Bytes)?;
                            format_values(values, &mut comparison, |x| Percent(min, x as f64))?;
                        }
                    }
                } else {
                    write!(&mut data, " {placeholder} |")?;
                    write!(&mut comparison, " {placeholder} |")?;
                }
            }
            writeln!(&mut data)?;
            writeln!(&mut comparison)?;
        }
    }

    Ok(Tables {
        header,
        data,
        comparison,
    })
}

fn format_summary(results: &Results, lang: Lang) -> Result<String, fmt::Error> {
    let summary = stats::compute_cross_dataset_summary(results);
    let mut out = String::new();

    match lang {
        Lang::En => {
            writeln!(
                &mut out,
                "| Crate | Datasets | GeoMean Serialize | GeoMean Deserialize | GeoMean Size | GeoMean Zstd | Overall Score |"
            )?;
        }
        Lang::ZhCn => {
            writeln!(
                &mut out,
                "| Crate 库 | 覆盖数据集 | 几何平均序列化 | 几何平均反序列化 | 几何平均体积 | 几何平均 Zstd | 综合得分 |"
            )?;
        }
    }
    writeln!(&mut out, "|---|--:|--:|--:|--:|--:|--:|")?;

    let fmt_opt = |v: Option<f64>| -> String {
        v.map(|x| format!("{x:.2}%"))
            .unwrap_or_else(|| "—".to_string())
    };

    for row in summary {
        writeln!(
            &mut out,
            "| [{pkg} {ver}][{feat}] | {ds} | {ser} | {de} | {sz} | {zstd} | **{overall:.2}%** |",
            pkg = row.crate_name,
            ver = row.version,
            feat = row.feature,
            ds = row.datasets_covered,
            ser = fmt_opt(row.serialize_pct),
            de = fmt_opt(row.deserialize_pct),
            sz = fmt_opt(row.size_pct),
            zstd = fmt_opt(row.zstd_pct),
            overall = row.overall_pct,
        )?;
    }

    Ok(out)
}

fn format(
    results: &Results,
    config: &Config,
    template: &str,
    date: &str,
    lang: Lang,
) -> Result<String, fmt::Error> {
    const ALL_SER_DE_COLS: &[&str] = &[
        "serialize",
        "deserialize",
        "borrow",
        "size",
        "zlib",
        "zstd",
        "zstd_time",
    ];
    const ZCD_COLS: &[&str] = &["access", "read", "update"];

    let (rustc_heading, cpu_heading) = match lang {
        Lang::En => ("### `rustc` version", "### CPU info"),
        Lang::ZhCn => ("### `rustc` 版本", "### CPU 信息"),
    };

    let mut runtime_info = format!(
        "\
        {rustc_heading}\n\
        \n\
        ```\n\
        {rustc_info_trimmed}\n\
        ```",
        rustc_info_trimmed = results.rustc_info.trim_end(),
    );
    if let Some(cpu_info) = &results.cpu_info {
        write!(
            &mut runtime_info,
            "\n\
            \n\
            {cpu_heading}\n\
            \n\
            ```\n\
            {cpu_info_trimmed}\n\
            ```",
            cpu_info_trimmed = cpu_info.trim_end(),
        )?;
    }

    let mut tables = String::new();

    for (dataset_name, dataset) in results.datasets.iter() {
        let mut ser_de_cols = Cow::from(ALL_SER_DE_COLS);
        // Only keep the "borrow" column if the suite has a borrowable test data type
        if !config
            .suites
            .get(dataset_name)
            .is_some_and(|suite| suite.borrowable)
        {
            ser_de_cols.to_mut().retain(|&col| col != "borrow");
        }
        let serde_tables =
            build_tables(&results.features, dataset, config, &ser_de_cols, "†", lang)?;
        let zcd_tables = build_tables(&results.features, dataset, config, ZCD_COLS, "‡", lang)?;

        let dataset_description = config
            .suites
            .get(dataset_name)
            .map(|suite| match lang {
                Lang::En => suite.description.as_str(),
                Lang::ZhCn => suite
                    .description_zh
                    .as_deref()
                    .unwrap_or(suite.description.as_str()),
            })
            .unwrap_or("Missing dataset description");

        let (raw_heading, raw_note, serde_heading, zcd_heading, comp_heading, comp_note) =
            match lang {
                Lang::En => (
                    "### Raw data",
                    "For operations, time per iteration; for size, bytes. Lower is better.",
                    "#### Serialize / deserialize speed and size",
                    "#### Zero-copy deserialization speed",
                    "### Comparison",
                    "Relative to best. Higher is better.",
                ),
                Lang::ZhCn => (
                    "### 原始数据",
                    "操作耗时为单次迭代时间；体积单位为字节（bytes）。越低越好。",
                    "#### 序列化 / 反序列化速度与体积",
                    "#### 零拷贝反序列化速度",
                    "### 相对对比",
                    "相对于该项最优值的百分比。越高越好。",
                ),
            };

        write!(
            &mut tables,
            "\
            ## `{dataset_name}`\n\
            \n\
            {dataset_description}\n\
            \n\
            {raw_heading}\n\
            \n\
            {raw_note}\n\
            \n\
            {serde_heading}\n\
            \n\
            {ser_de_header}\n\
            {ser_de_data}\n\
            {zcd_heading}\n\
            \n\
            {zcd_header}\n\
            {zcd_data}\n\
            {comp_heading}\n\
            \n\
            {comp_note}\n\
            \n\
            {serde_heading}\n\
            \n\
            {ser_de_header}\n\
            {ser_de_comparison}\n\
            {zcd_heading}\n\
            \n\
            {zcd_header}\n\
            {zcd_comparison}\n\
            ",
            ser_de_header = serde_tables.header,
            ser_de_data = serde_tables.data,
            ser_de_comparison = serde_tables.comparison,
            zcd_header = zcd_tables.header,
            zcd_data = zcd_tables.data,
            zcd_comparison = zcd_tables.comparison,
        )?;
    }

    let summary = format_summary(results, lang)?;

    let mut links = String::new();
    let features = results
        .datasets
        .values()
        .flat_map(|dataset| dataset.features.keys())
        .collect::<BTreeSet<_>>();
    for &feature in features.iter() {
        writeln!(
            &mut links,
            "[{feature}]: {}",
            results.features.get(feature).unwrap().crates_io_url(),
        )?;
    }

    Ok(template
        .replace("{dne}", &config.do_not_edit_message)
        .replace("{date}", date)
        .replace("{runtime_info}", &runtime_info)
        .replace("{summary}", &summary)
        .replace("{tables}", &tables)
        .replace("{links}", &links))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_format_en_and_zh_on_latest_json() {
        let config = Config::read(Path::new("../config.json"));
        let results: Results = serde_json::from_str(
            &fs::read_to_string("../../benchmark_results/2026-12-08_00-57-38.json").unwrap(),
        )
        .unwrap();
        let tpl = "{dne}\n{date}\n{summary}\n{runtime_info}\n{tables}\n{links}";
        let en = format(&results, &config, tpl, "2026-12-08 00:57:38", Lang::En).unwrap();
        let zh = format(&results, &config, tpl, "2026-12-08 00:57:38", Lang::ZhCn).unwrap();
        assert!(en.contains("GeoMean Serialize"));
        assert!(zh.contains("几何平均序列化"));
        assert!(en.contains("## `log`"));
        assert!(zh.contains("### 原始数据"));
    }
}

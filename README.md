<!-- AUTOMATICALLY GENERATED, DO NOT EDIT -->
<!-- edit tools/README.md.template or tools/README.zh-CN.md.template instead -->

# Apich Rust Serialization Benchmark

[简体中文](README.zh-CN.md) · [Interactive Benchmark Hub](https://benchmark.apich.org/serialization/) · [Apich Organization](https://apich.org/) · [Documentation](https://docs.apich.org/)

[![Discord Server](https://img.shields.io/discord/1459399539403522074.svg?label=Discord&logo=discord&color=blue)](https://discord.gg/D5e2czMTT9)
[![Zulip Chat](https://img.shields.io/badge/chat-on%20Zulip-5e7ce2?logo=zulip&logoColor=white)](https://apich.zulipchat.com/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Thorough, reproducible benchmarks for Rust serialization frameworks — maintained by [Apich Organization](https://apich.org/) as an actively modernized continuation of [`djkoloski/rust_serialization_benchmark`](https://github.com/djkoloski/rust_serialization_benchmark).

## Interactive Site — [`benchmark.apich.org`](https://benchmark.apich.org/)

Explore interactive throughput calculators (CPU vs. bandwidth bottlenecks across compression codecs), cross-dataset geometric mean rankings, and Pareto speed-vs-size charts on [**Apich Benchmarks**](https://benchmark.apich.org/serialization/).

## Upstream & Maintainers

This fork builds upon the foundational work of the original maintainers ([`djkoloski`](https://github.com/djkoloski), [`mumbleskates`](https://github.com/mumbleskates), and [`finnbear`](https://github.com/finnbear)). See [ATTRIBUTIONS.md](ATTRIBUTIONS.md) for full credits and [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.

## Quickstart

```console
cargo test -p schema -p parser -p formatter
cargo test --test strict_roundtrip
cargo check --benches
cargo run --locked -p bencher
```

## Measured Properties

All suites benchmark the following properties (time or size):

* **Serialize**: serialize data into a pre-allocated buffer
* **Deserialize**: deserialize a buffer into an owned Rust value
* **Borrow**: deserialize a buffer into a Rust value borrowing string/slice data from the input
* **Size**: encoded wire size in bytes
* **Zlib**: wire size after zlib compression
* **Zstd**: wire size after zstd compression
* **Zstd Time**: time taken to compress the serialized buffer with zstd (alongside zlib compression and zstd decompression timings in newer runs)

Zero-copy deserialization libraries additionally measure:

* **Access**: validate/access the root view in-place
* **Read**: traverse and read fields directly from the buffer
* **Update**: mutate fields in-place inside the buffer

Italicized results followed by an asterisk (`*value\**`) indicate situational variants (hover for details):

* ***(populate)***: converting from the standard Rust input type into the library's generated type
* ***(convert)***: converting from the library's generated type back into the standard Rust input type

## Cross-Dataset Summary (Geometric Mean)

Fleming–Wallace geometric mean of relative-to-best percentages (`100%` = fastest/smallest in every dataset). Higher is better.

| Crate | Datasets | GeoMean Serialize | GeoMean Deserialize | GeoMean Size | GeoMean Zstd | Overall Score |
|---|--:|--:|--:|--:|--:|--:|
| [bincode-next 3.2.1][bincode-next] | 5 | 82.06% | 87.81% | 88.57% | 88.91% | **86.79%** |
| [bitcode 0.6.9][bitcode] | 5 | 58.55% | 61.45% | 100.00% | 100.00% | **77.45%** |
| [wincode 0.6.3][wincode] | 5 | 77.95% | 82.12% | 68.44% | 82.05% | **77.43%** |
| [savefile 0.20.7][savefile] | 5 | 75.56% | 70.86% | 68.44% | 82.05% | **74.05%** |
| [rkyv 0.8.18][rkyv] | 5 | 55.84% | 94.59% | 64.48% | 77.40% | **71.66%** |
| [serde-zap 0.1.1][serde-zap] | 5 | 59.71% | 42.15% | 88.57% | 88.69% | **66.68%** |
| [nanoserde 0.2.1][nanoserde] | 5 | 38.17% | 50.21% | 68.22% | 81.96% | **57.21%** |
| [msgpacker 0.7.2][msgpacker] | 5 | 45.34% | 28.83% | 82.30% | 83.03% | **54.67%** |
| [zerompk 0.8.0][zerompk] | 5 | 41.85% | 34.27% | 76.80% | 79.95% | **54.48%** |
| [postcard 1.2.0][postcard] | 5 | 28.90% | 28.69% | 90.41% | 89.10% | **50.84%** |
| [borsh 1.9.0][borsh] | 5 | 13.60% | 37.11% | 78.72% | 86.35% | **43.04%** |
| [capnp 0.28.7][capnp] | 5 | 15.17% | — | 64.95% | 69.67% | **40.95%** |
| [bilrost 0.1016.3][bilrost] | 5 | 16.15% | 21.32% | 72.54% | 77.53% | **37.31%** |
| [minicbor 2.3.1][minicbor] | 5 | 16.29% | 17.02% | 72.96% | 76.80% | **35.30%** |
| [flatbuffers 26.12.11][flatbuffers] | 5 | 10.01% | — | 55.42% | 69.67% | **33.82%** |
| [buffa 0.9.2][buffa] | 5 | 10.98% | 20.99% | 66.39% | 73.27% | **32.54%** |
| [prost 0.14.6][prost] | 5 | 9.32% | 18.30% | 66.39% | 73.27% | **30.18%** |
| [protobuf 3.7.2][protobuf] | 5 | 7.24% | 13.68% | 66.39% | 73.27% | **26.34%** |
| [rmp-serde 1.3.1][rmp-serde] | 5 | 4.03% | 17.33% | 74.63% | 78.15% | **25.27%** |
| [bin-proto 1.1.0][bin-proto] | 5 | 3.95% | 16.67% | 68.44% | 82.05% | **24.65%** |
| [protobuf 4.36.2-release][protobuf4] | 5 | 3.90% | 15.52% | 66.39% | 73.27% | **23.30%** |
| [cbor4ii 1.2.5][cbor4ii] | 5 | 11.23% | 9.44% | 34.68% | 67.97% | **22.36%** |
| [flexon 0.4.9][flexon] | 5 | 2.52% | 9.38% | 22.59% | 55.55% | **13.12%** |
| [simd-json 0.19.0][simd-json] | 5 | 2.52% | 6.32% | 22.59% | 55.55% | **11.88%** |
| [ciborium 0.2.2][ciborium] | 5 | 1.62% | 3.38% | 34.69% | 67.97% | **10.65%** |
| [serde_json 1.0.157][serde_json] | 5 | 1.62% | 5.42% | 22.59% | 55.55% | **10.25%** |
| [flexbuffers 26.12.11][flexbuffers] | 5 | 0.95% | 5.33% | 28.41% | 36.47% | **8.52%** |
| [ron 0.12.3][ron] | 5 | 0.67% | 1.18% | 25.13% | 57.25% | **5.79%** |


## Last updated: 2026-12-25 12:20:23

<details><summary>Runtime info</summary>

### `rustc` version

```
rustc 1.103.0-nightly (33686a574 2026-12-24)
binary: rustc
commit-hash: 33686a574337fa6c456e59b2b2acad2fc35d68c5
commit-date: 2026-12-24
host: x86_64-unknown-linux-gnu
release: 1.103.0-nightly
LLVM version: 23.1.8
```

### CPU info

```
Architecture:                            x86_64
CPU op-mode(s):                          32-bit, 64-bit
Address sizes:                           48 bits physical, 48 bits virtual
Byte Order:                              Little Endian
CPU(s):                                  4
On-line CPU(s) list:                     0-3
Vendor ID:                               AuthenticAMD
Model name:                              AMD EPYC 9V74 80-Core Processor
CPU family:                              25
Model:                                   17
Thread(s) per core:                      2
Core(s) per socket:                      2
Socket(s):                               1
Stepping:                                1
BogoMIPS:                                5192.25
Flags:                                   fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ht syscall nx mmxext fxsr_opt pdpe1gb rdtscp lm constant_tsc rep_good nopl xtopology tsc_reliable nonstop_tsc cpuid extd_apicid aperfmperf tsc_known_freq pni pclmulqdq ssse3 fma cx16 pcid sse4_1 sse4_2 movbe popcnt aes xsave avx f16c rdrand hypervisor lahf_lm cmp_legacy svm cr8_legacy abm sse4a misalignsse 3dnowprefetch osvw topoext vmmcall fsgsbase bmi1 avx2 smep bmi2 erms invpcid avx512f avx512dq rdseed adx smap avx512ifma clflushopt clwb avx512cd sha_ni avx512bw avx512vl xsaveopt xsavec xgetbv1 xsaves user_shstk avx512_bf16 clzero xsaveerptr rdpru arat npt nrip_save tsc_scale vmcb_clean flushbyasid decodeassists pausefilter pfthreshold v_vmsave_vmload avx512vbmi umip avx512_vbmi2 gfni vaes vpclmulqdq avx512_vnni avx512_bitalg avx512_vpopcntdq rdpid fsrm
Virtualization:                          AMD-V
Hypervisor vendor:                       Microsoft
Virtualization type:                     full
L1d cache:                               64 KiB (2 instances)
L1i cache:                               64 KiB (2 instances)
L2 cache:                                2 MiB (2 instances)
L3 cache:                                32 MiB (1 instance)
NUMA node(s):                            1
NUMA node0 CPU(s):                       0-3
Vulnerability Gather data sampling:      Not affected
Vulnerability Ghostwrite:                Not affected
Vulnerability Indirect target selection: Not affected
Vulnerability Itlb multihit:             Not affected
Vulnerability L1tf:                      Not affected
Vulnerability Mds:                       Not affected
Vulnerability Meltdown:                  Not affected
Vulnerability Mmio stale data:           Not affected
Vulnerability Old microcode:             Not affected
Vulnerability Reg file data sampling:    Not affected
Vulnerability Retbleed:                  Not affected
Vulnerability Spec rstack overflow:      Vulnerable: Safe RET, no microcode
Vulnerability Spec store bypass:         Vulnerable
Vulnerability Spectre v1:                Mitigation; usercopy/swapgs barriers and __user pointer sanitization
Vulnerability Spectre v2:                Mitigation; Retpolines; STIBP disabled; RSB filling; PBRSB-eIBRS Not affected; BHI Not affected
Vulnerability Srbds:                     Not affected
Vulnerability Tsa:                       Vulnerable: No microcode
Vulnerability Tsx async abort:           Not affected
Vulnerability Vmscape:                   Not affected
```

</details>

## `log`

This data set is composed of HTTP request logs that are small and contain many strings.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*363.17 µs\**</span> <span title="prepend">*274.00 µs\**</span> | 2.0109 ms | 699.44 µs | 805202 | 328724 | 284807 | 3.0796 ms |
| [bin-proto 1.1.0][bin-proto] | 3.4619 ms | 3.6504 ms | † | 1046059 | 373002 | 311952 | 3.6894 ms |
| [bincode-next 3.2.1][bincode-next] | 161.91 µs <span title="cbor">*226.00 µs\**</span> <span title="fixed">*138.74 µs\**</span> | 1.1288 ms <span title="cbor">*1.2105 ms\**</span> <span title="fixed">*1.0915 ms\**</span> | 103.79 µs <span title="cbor">*225.22 µs\**</span> <span title="fixed">*96.167 µs\**</span> | 741680 <span title="cbor">*818010\**</span> <span title="fixed">*1046059\**</span> | 303697 <span title="cbor">*332279\**</span> <span title="fixed">*373002\**</span> | 256221 <span title="cbor">*284099\**</span> <span title="fixed">*311952\**</span> | 2.7939 ms <span title="cbor">*3.3202 ms\**</span> <span title="fixed">*3.5408 ms\**</span> |
| [bitcode 0.6.9][bitcode] | 98.284 µs | 1.0244 ms | 49.556 µs | 703985 | 288723 | 226578 | 2.0570 ms |
| [borsh 1.9.0][borsh] | 479.76 µs | 1.6153 ms | † | 886055 | 362149 | 286110 | 3.3049 ms |
| capnp:<br> [capnp 0.28.7][capnp] | 459.17 µs <span title="packed">*1.2081 ms\**</span> | † | † | 1443160 <span title="packed">*1047108\**</span> | 513906 <span title="packed">*481185\**</span> | 426831 <span title="packed">*455582\**</span> | 5.1701 ms <span title="packed">*4.3740 ms\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 458.34 µs | 4.0159 ms | 2.9661 ms | 1408015 | 402849 | 323485 | 3.8924 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 3.4108 ms | 10.805 ms | † | 1408015 | 402849 | 323485 | 3.9711 ms |
| [flatbuffers 26.12.11][flatbuffers] | 789.03 µs | † | † | 1276888 | 467414 | 386476 | 3.9774 ms |
| [flexbuffers 26.12.11][flexbuffers] | 5.3391 ms | 5.4564 ms | 4.5007 ms | 1829992 | 714161 | 691357 | 7.1691 ms |
| json:<br> [flexon 0.4.9][flexon] | 1.8789 ms | 2.5701 ms | † | 1827686 | 470450 | 361109 | 4.8057 ms |
| json:<br> [serde_json 1.0.157][serde_json] | 3.2330 ms | 4.9060 ms | † | 1827686 | 470450 | 361109 | 4.9751 ms |
| json:<br> [simd-json 0.19.0][simd-json] | 1.9906 ms | 3.5972 ms | † | 1827686 | 470450 | 361109 | 4.7723 ms |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 269.69 µs | 1.9369 ms | 748.87 µs | 765340 | 314972 | 264093 | 2.9629 ms |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 1.2522 ms | 2.2274 ms | 1.1079 ms | 785341 | 325097 | 277619 | 3.1339 ms |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 266.98 µs | 1.6467 ms | 619.05 µs | 785341 | 325097 | 277619 | 3.1542 ms |
| [minicbor 2.3.1][minicbor] | 389.33 µs | 2.2036 ms | 1.0668 ms | 818010 | 332279 | 284099 | 3.2883 ms |
| [nanoserde 0.2.1][nanoserde] | 184.90 µs | 1.5636 ms | † | 1046059 | 373002 | 311952 | 3.5033 ms |
| [postcard 1.2.0][postcard] | 370.45 µs | 1.7507 ms | 515.99 µs | 725201 | 302164 | 253001 | 2.6878 ms |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*740.59 µs\**</span> <span title="populate + encode">*1.8004 ms\**</span> | <span title="decode">*2.2314 ms\**</span> <span title="decode + convert">*2.2714 ms\**</span> | 1.3466 ms | 884808 | 362664 | 315184 | 3.6453 ms |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*714.23 µs\**</span> <span title="populate + encode">*1.7458 ms\**</span> | <span title="decode">*2.6133 ms\**</span> <span title="decode + convert">*2.6783 ms\**</span> | † | 884808 | 362664 | 315184 | 3.7545 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.0328 ms\**</span> <span title="populate + encode">*2.3210 ms\**</span> | <span title="decode">*2.9657 ms\**</span> <span title="decode + convert">*2.9937 ms\**</span> | † | 884808 | 362664 | 315184 | 3.6664 ms |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*1.4429 ms\**</span> <span title="populate + encode">*5.8960 ms\**</span> | <span title="decode + convert">*5.6703 ms\**</span> <span title="decode, unvalidated">*2.4518 ms\**</span> | † | 884808 | 362664 | 315184 | 3.6603 ms |
| [rkyv 0.8.18][rkyv] | 186.70 µs | <span title="unvalidated">*1.0888 ms\**</span> <span title="validated upfront with error">*1.3986 ms\**</span> | † | 1011536 | 393341 | 325939 | 3.7740 ms |
| [ron 0.12.3][ron] | 9.6581 ms | 21.736 ms | 19.850 ms | 1607684 | 448758 | 349662 | 4.8077 ms |
| [savefile 0.20.7][savefile] | 150.11 µs | 1.5759 ms | † | 1046075 | 373015 | 311940 | 3.5194 ms |
| [serde-zap 0.1.1][serde-zap] | 139.18 µs | 1.5840 ms | 443.62 µs | 741680 | 303697 | 256221 | 2.7844 ms |
| [wincode 0.6.3][wincode] | 142.56 µs | 1.3101 ms | 306.89 µs | 1046059 | 373002 | 311952 | 3.5212 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*56.105 ns\**</span> | <span title="packed">*590.34 µs\**</span> <span title="validated on-demand with error">*96.053 µs\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*2.1829 ns\**</span> <span title="validated upfront with error">*2.1338 ms\**</span> | <span title="unvalidated">*40.230 µs\**</span> <span title="validated upfront with error">*2.1732 ms\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*1.0919 ns\**</span> <span title="validated upfront with error">*297.93 µs\**</span> | <span title="unvalidated">*6.1717 µs\**</span> <span title="validated upfront with error">*306.74 µs\**</span> | <span title="unvalidated">*4.9299 µs\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*27.06%\**</span> <span title="prepend">*35.87%\**</span> | 50.94% | 7.09% | 87.43% | 87.83% | 79.55% | 66.79% |
| [bin-proto 1.1.0][bin-proto] | 2.84% | 28.06% | † | 67.30% | 77.41% | 72.63% | 55.75% |
| [bincode-next 3.2.1][bincode-next] | 60.70% <span title="cbor">*43.49%\**</span> <span title="fixed">*70.84%\**</span> | 90.75% <span title="cbor">*84.63%\**</span> <span title="fixed">*93.85%\**</span> | 47.75% <span title="cbor">*22.00%\**</span> <span title="fixed">*51.53%\**</span> | 94.92% <span title="cbor">*86.06%\**</span> <span title="fixed">*67.30%\**</span> | 95.07% <span title="cbor">*86.89%\**</span> <span title="fixed">*77.41%\**</span> | 88.43% <span title="cbor">*79.75%\**</span> <span title="fixed">*72.63%\**</span> | 73.62% <span title="cbor">*61.95%\**</span> <span title="fixed">*58.09%\**</span> |
| [bitcode 0.6.9][bitcode] | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.9.0][borsh] | 20.49% | 63.42% | † | 79.45% | 79.72% | 79.19% | 62.24% |
| capnp:<br> [capnp 0.28.7][capnp] | 21.40% <span title="packed">*8.14%\**</span> | † | † | 48.78% <span title="packed">*67.23%\**</span> | 56.18% <span title="packed">*60.00%\**</span> | 53.08% <span title="packed">*49.73%\**</span> | 39.79% <span title="packed">*47.03%\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 21.44% | 25.51% | 1.67% | 50.00% | 71.67% | 70.04% | 52.85% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 2.88% | 9.48% | † | 50.00% | 71.67% | 70.04% | 51.80% |
| [flatbuffers 26.12.11][flatbuffers] | 12.46% | † | † | 55.13% | 61.77% | 58.63% | 51.72% |
| [flexbuffers 26.12.11][flexbuffers] | 1.84% | 18.77% | 1.10% | 38.47% | 40.43% | 32.77% | 28.69% |
| json:<br> [flexon 0.4.9][flexon] | 5.23% | 39.86% | † | 38.52% | 61.37% | 62.75% | 42.80% |
| json:<br> [serde_json 1.0.157][serde_json] | 3.04% | 20.88% | † | 38.52% | 61.37% | 62.75% | 41.35% |
| json:<br> [simd-json 0.19.0][simd-json] | 4.94% | 28.48% | † | 38.52% | 61.37% | 62.75% | 43.10% |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 36.44% | 52.89% | 6.62% | 91.98% | 91.67% | 85.79% | 69.43% |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 7.85% | 45.99% | 4.47% | 89.64% | 88.81% | 81.61% | 65.64% |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 36.81% | 62.21% | 8.01% | 89.64% | 88.81% | 81.61% | 65.21% |
| [minicbor 2.3.1][minicbor] | 25.24% | 46.49% | 4.65% | 86.06% | 86.89% | 79.75% | 62.56% |
| [nanoserde 0.2.1][nanoserde] | 53.16% | 65.52% | † | 67.30% | 77.41% | 72.63% | 58.72% |
| [postcard 1.2.0][postcard] | 26.53% | 58.51% | 9.60% | 97.07% | 95.55% | 89.56% | 76.53% |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*13.27%\**</span> <span title="populate + encode">*5.46%\**</span> | <span title="decode">*45.91%\**</span> <span title="decode + convert">*45.10%\**</span> | 3.68% | 79.56% | 79.61% | 71.89% | 56.43% |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*13.76%\**</span> <span title="populate + encode">*5.63%\**</span> | <span title="decode">*39.20%\**</span> <span title="decode + convert">*38.25%\**</span> | † | 79.56% | 79.61% | 71.89% | 54.79% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*9.52%\**</span> <span title="populate + encode">*4.23%\**</span> | <span title="decode">*34.54%\**</span> <span title="decode + convert">*34.22%\**</span> | † | 79.56% | 79.61% | 71.89% | 56.10% |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*6.81%\**</span> <span title="populate + encode">*1.67%\**</span> | <span title="decode + convert">*18.07%\**</span> <span title="decode, unvalidated">*41.78%\**</span> | † | 79.56% | 79.61% | 71.89% | 56.20% |
| [rkyv 0.8.18][rkyv] | 52.64% | <span title="unvalidated">*94.09%\**</span> <span title="validated upfront with error">*73.24%\**</span> | † | 69.60% | 73.40% | 69.52% | 54.50% |
| [ron 0.12.3][ron] | 1.02% | 4.71% | 0.25% | 43.79% | 64.34% | 64.80% | 42.79% |
| [savefile 0.20.7][savefile] | 65.47% | 65.00% | † | 67.30% | 77.40% | 72.64% | 58.45% |
| [serde-zap 0.1.1][serde-zap] | 70.62% | 64.67% | 11.17% | 94.92% | 95.07% | 88.43% | 73.88% |
| [wincode 0.6.3][wincode] | 68.94% | 78.19% | 16.15% | 67.30% | 77.41% | 72.63% | 58.42% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*1.95%\**</span> | <span title="packed">*1.05%\**</span> <span title="validated on-demand with error">*6.43%\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*50.02%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*15.34%\**</span> <span title="validated upfront with error">*0.28%\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*2.01%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `mesh`

This data set is a single mesh. The mesh contains an array of triangles, each of which has three vertices and a normal vector.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*5.4141 ms\**</span> <span title="prepend">*4.7977 ms\**</span> | 6.8041 ms | 8625005 | 6443885 | 6231907 | 64.937 ms |
| [bin-proto 1.1.0][bin-proto] | 7.8395 ms | 8.8681 ms | 6000008 | 5378500 | 5346870 | 7.5625 ms |
| [bincode-next 3.2.1][bincode-next] | 150.22 µs <span title="cbor">*3.3897 ms\**</span> <span title="fixed">*148.44 µs\**</span> | 150.47 µs <span title="cbor">*4.7105 ms\**</span> <span title="fixed">*147.31 µs\**</span> | 6000005 <span title="cbor">*8122314\**</span> <span title="fixed">*6000008\**</span> | 5378498 <span title="cbor">*6493606\**</span> <span title="fixed">*5378500\**</span> | 5346890 <span title="cbor">*6389907\**</span> <span title="fixed">*5346870\**</span> | 8.5614 ms <span title="cbor">*58.355 ms\**</span> <span title="fixed">*8.6859 ms\**</span> |
| [bitcode 0.6.9][bitcode] | 1.4057 ms | 1.4196 ms | 6000006 | 5182294 | 4924137 | 13.398 ms |
| [borsh 1.9.0][borsh] | 5.9623 ms | 3.8136 ms | 6000004 | 5378497 | 5346903 | 7.5253 ms |
| capnp:<br> [capnp 0.28.7][capnp] | 6.9690 ms <span title="packed">*16.390 ms\**</span> | † | 14000088 <span title="packed">*10401670\**</span> | 7130112 <span title="packed">*7308343\**</span> | 6045915 <span title="packed">*7921988\**</span> | 73.269 ms <span title="packed">*63.084 ms\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 6.5139 ms | 43.131 ms | 13125016 | 7524199 | 6757333 | 83.116 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 56.406 ms | 94.669 ms | 13122324 | 7524791 | 6758494 | 72.468 ms |
| [flatbuffers 26.12.11][flatbuffers] | 426.80 µs | † | 6000024 | 5378517 | 5346914 | 7.9267 ms |
| [flexbuffers 26.12.11][flexbuffers] | 89.639 ms | 71.355 ms | 26609424 | 11902197 | 12484988 | 136.24 ms |
| json:<br> [flexon 0.4.9][flexon] | 59.190 ms | 39.850 ms | 26192884 | 9566644 | 8584410 | 132.82 ms |
| json:<br> [serde_json 1.0.157][serde_json] | 77.843 ms | 94.194 ms | 26192884 | 9566644 | 8584410 | 140.71 ms |
| json:<br> [simd-json 0.19.0][simd-json] | 50.441 ms | 98.751 ms | 26192884 | 9566644 | 8584410 | 146.67 ms |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 586.41 µs | 3.5968 ms | 7500005 | 6058442 | 6014457 | 8.7023 ms |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 18.167 ms | 10.300 ms | 8125006 | 6494876 | 6389885 | 58.290 ms |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 602.56 µs | 2.9591 ms | 8125006 | 6494876 | 6389885 | 62.294 ms |
| [minicbor 2.3.1][minicbor] | 3.1038 ms | 10.377 ms | 8125006 | 6494911 | 6389640 | 57.628 ms |
| [nanoserde 0.2.1][nanoserde] | 1.5014 ms | 921.73 µs | 6000008 | 5378500 | 5346870 | 8.3184 ms |
| [postcard 1.2.0][postcard] | 459.61 µs | 5.6324 ms | 6000003 | 5378496 | 5346902 | 8.0679 ms |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*5.6888 ms\**</span> <span title="populate + encode">*8.3720 ms\**</span> | <span title="decode">*8.2746 ms\**</span> <span title="decode + convert">*8.1284 ms\**</span> | 8750000 | 6665541 | 6423104 | 65.322 ms |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*6.6402 ms\**</span> <span title="populate + encode">*7.1833 ms\**</span> | <span title="decode">*9.0484 ms\**</span> <span title="decode + convert">*9.2099 ms\**</span> | 8750000 | 6665541 | 6423104 | 57.589 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*11.928 ms\**</span> <span title="populate + encode">*23.696 ms\**</span> | <span title="decode">*22.710 ms\**</span> <span title="decode + convert">*22.879 ms\**</span> | 8750000 | 6665541 | 6423104 | 56.701 ms |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*43.598 ms\**</span> <span title="populate + encode">*98.991 ms\**</span> | <span title="decode + convert">*53.659 ms\**</span> <span title="decode, unvalidated">*27.700 ms\**</span> | 8750000 | 6665541 | 6423104 | 56.701 ms |
| [rkyv 0.8.18][rkyv] | 150.54 µs | <span title="unvalidated">*145.44 µs\**</span> <span title="validated upfront with error">*145.25 µs\**</span> | 6000008 | 5378501 | 5346870 | 7.8933 ms |
| [ron 0.12.3][ron] | 166.81 ms | 472.33 ms | 22192584 | 8971754 | 8136830 | 141.54 ms |
| [savefile 0.20.7][savefile] | 142.27 µs | 148.86 µs | 6000024 | 5378519 | 5346931 | 8.2287 ms |
| [serde-zap 0.1.1][serde-zap] | 454.89 µs | 1.0900 ms | 6000005 | 5378498 | 5346890 | 8.0392 ms |
| [wincode 0.6.3][wincode] | 160.32 µs | 143.49 µs | 6000008 | 5378500 | 5346870 | 8.1861 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*79.129 ns\**</span> | <span title="packed">*8.7357 ms\**</span> <span title="validated on-demand with error">*1.7275 ms\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*2.4244 ns\**</span> <span title="validated upfront with error">*44.107 ns\**</span> | <span title="unvalidated">*44.398 µs\**</span> <span title="validated upfront with error">*61.065 µs\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*1.2157 ns\**</span> <span title="validated upfront with error">*4.5641 ns\**</span> | <span title="unvalidated">*37.697 µs\**</span> <span title="validated upfront with error">*37.798 µs\**</span> | <span title="unvalidated">*180.60 µs\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*2.63%\**</span> <span title="prepend">*2.97%\**</span> | 2.11% | 69.57% | 80.42% | 79.01% | 11.59% |
| [bin-proto 1.1.0][bin-proto] | 1.81% | 1.62% | 100.00% | 96.35% | 92.09% | 99.51% |
| [bincode-next 3.2.1][bincode-next] | 94.71% <span title="cbor">*4.20%\**</span> <span title="fixed">*95.84%\**</span> | 95.36% <span title="cbor">*3.05%\**</span> <span title="fixed">*97.41%\**</span> | 100.00% <span title="cbor">*73.87%\**</span> <span title="fixed">*100.00%\**</span> | 96.35% <span title="cbor">*79.81%\**</span> <span title="fixed">*96.35%\**</span> | 92.09% <span title="cbor">*77.06%\**</span> <span title="fixed">*92.09%\**</span> | 87.90% <span title="cbor">*12.90%\**</span> <span title="fixed">*86.64%\**</span> |
| [bitcode 0.6.9][bitcode] | 10.12% | 10.11% | 100.00% | 100.00% | 100.00% | 56.17% |
| [borsh 1.9.0][borsh] | 2.39% | 3.76% | 100.00% | 96.35% | 92.09% | 100.00% |
| capnp:<br> [capnp 0.28.7][capnp] | 2.04% <span title="packed">*0.87%\**</span> | † | 42.86% <span title="packed">*57.68%\**</span> | 72.68% <span title="packed">*70.91%\**</span> | 81.45% <span title="packed">*62.16%\**</span> | 10.27% <span title="packed">*11.93%\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 2.18% | 0.33% | 45.71% | 68.88% | 72.87% | 9.05% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 0.25% | 0.15% | 45.72% | 68.87% | 72.86% | 10.38% |
| [flatbuffers 26.12.11][flatbuffers] | 33.33% | † | 100.00% | 96.35% | 92.09% | 94.94% |
| [flexbuffers 26.12.11][flexbuffers] | 0.16% | 0.20% | 22.55% | 43.54% | 39.44% | 5.52% |
| json:<br> [flexon 0.4.9][flexon] | 0.24% | 0.36% | 22.91% | 54.17% | 57.36% | 5.67% |
| json:<br> [serde_json 1.0.157][serde_json] | 0.18% | 0.15% | 22.91% | 54.17% | 57.36% | 5.35% |
| json:<br> [simd-json 0.19.0][simd-json] | 0.28% | 0.15% | 22.91% | 54.17% | 57.36% | 5.13% |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 24.26% | 3.99% | 80.00% | 85.54% | 81.87% | 86.47% |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 0.78% | 1.39% | 73.85% | 79.79% | 77.06% | 12.91% |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 23.61% | 4.85% | 73.85% | 79.79% | 77.06% | 12.08% |
| [minicbor 2.3.1][minicbor] | 4.58% | 1.38% | 73.85% | 79.79% | 77.06% | 13.06% |
| [nanoserde 0.2.1][nanoserde] | 9.48% | 15.57% | 100.00% | 96.35% | 92.09% | 90.47% |
| [postcard 1.2.0][postcard] | 30.95% | 2.55% | 100.00% | 96.35% | 92.09% | 93.27% |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*2.50%\**</span> <span title="populate + encode">*1.70%\**</span> | <span title="decode">*1.73%\**</span> <span title="decode + convert">*1.77%\**</span> | 68.57% | 77.75% | 76.66% | 11.52% |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*2.14%\**</span> <span title="populate + encode">*1.98%\**</span> | <span title="decode">*1.59%\**</span> <span title="decode + convert">*1.56%\**</span> | 68.57% | 77.75% | 76.66% | 13.07% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.19%\**</span> <span title="populate + encode">*0.60%\**</span> | <span title="decode">*0.63%\**</span> <span title="decode + convert">*0.63%\**</span> | 68.57% | 77.75% | 76.66% | 13.27% |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*0.33%\**</span> <span title="populate + encode">*0.14%\**</span> | <span title="decode + convert">*0.27%\**</span> <span title="decode, unvalidated">*0.52%\**</span> | 68.57% | 77.75% | 76.66% | 13.27% |
| [rkyv 0.8.18][rkyv] | 94.51% | <span title="unvalidated">*98.66%\**</span> <span title="validated upfront with error">*98.79%\**</span> | 100.00% | 96.35% | 92.09% | 95.34% |
| [ron 0.12.3][ron] | 0.09% | 0.03% | 27.04% | 57.76% | 60.52% | 5.32% |
| [savefile 0.20.7][savefile] | 100.00% | 96.39% | 100.00% | 96.35% | 92.09% | 91.45% |
| [serde-zap 0.1.1][serde-zap] | 31.28% | 13.16% | 100.00% | 96.35% | 92.09% | 93.61% |
| [wincode 0.6.3][wincode] | 88.74% | 100.00% | 100.00% | 96.35% | 92.09% | 91.93% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*1.54%\**</span> | <span title="packed">*0.43%\**</span> <span title="validated on-demand with error">*2.18%\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*50.14%\**</span> <span title="validated upfront with error">*2.76%\**</span> | <span title="unvalidated">*84.91%\**</span> <span title="validated upfront with error">*61.73%\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*26.64%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*99.73%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `minecraft_savedata`

This data set is composed of Minecraft player saves that contain highly structured data.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*829.03 µs\**</span> <span title="prepend">*723.89 µs\**</span> | 2.8822 ms | 1.5571 ms | 493597 | 284472 | 252488 | 2.6914 ms |
| [bin-proto 1.1.0][bin-proto] | 1.5601 ms | 2.6593 ms | † | 566675 | 241409 | 233490 | 2.3391 ms |
| [bincode-next 3.2.1][bincode-next] | 188.57 µs <span title="cbor">*398.78 µs\**</span> <span title="fixed">*159.64 µs\**</span> | 1.3719 ms <span title="cbor">*1.5432 ms\**</span> <span title="fixed">*1.4025 ms\**</span> | 357.18 µs <span title="cbor">*520.14 µs\**</span> <span title="fixed">*302.03 µs\**</span> | 368584 <span title="cbor">*428383\**</span> <span title="fixed">*569675\**</span> | 223680 <span title="cbor">*251160\**</span> <span title="fixed">*242633\**</span> | 208606 <span title="cbor">*230018\**</span> <span title="fixed">*233812\**</span> | 2.0679 ms <span title="cbor">*2.3581 ms\**</span> <span title="fixed">*2.5148 ms\**</span> |
| [bitcode 0.6.9][bitcode] | 102.67 µs | 1.1192 ms | 136.57 µs | 328708 | 202872 | 183727 | 822.07 µs |
| [borsh 1.9.0][borsh] | 544.72 µs | 1.5526 ms | † | 447031 | 236287 | 211729 | 1.9273 ms |
| capnp:<br> [capnp 0.28.7][capnp] | 435.56 µs <span title="packed">*1.0096 ms\**</span> | † | † | 804816 <span title="packed">*489955\**</span> | 338606 <span title="packed">*295459\**</span> | 282995 <span title="packed">*274444\**</span> | 3.6920 ms <span title="packed">*2.4131 ms\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 745.28 µs | 4.0747 ms | 3.0269 ms | 1119903 | 348622 | 277594 | 3.5733 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 3.6446 ms | 10.091 ms | † | 1119897 | 348621 | 277593 | 3.1132 ms |
| [flatbuffers 26.12.11][flatbuffers] | 3.6325 ms | † | † | 852936 | 349916 | 298107 | 3.5837 ms |
| [flexbuffers 26.12.11][flexbuffers] | 7.9575 ms | 6.9118 ms | 5.8270 ms | 1201056 | 563741 | 562091 | 6.3083 ms |
| json:<br> [flexon 0.4.9][flexon] | 2.2288 ms | 3.7310 ms | † | 1639753 | 471298 | 363163 | 5.6831 ms |
| json:<br> [serde_json 1.0.157][serde_json] | 3.3780 ms | 5.9038 ms | † | 1639753 | 471298 | 363163 | 5.5397 ms |
| json:<br> [simd-json 0.19.0][simd-json] | 2.0733 ms | 3.8156 ms | † | 1639753 | 471298 | 363163 | 5.5335 ms |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 224.73 µs | 2.5271 ms | 1.3146 ms | 392777 | 239208 | 222920 | 2.2240 ms |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 1.4674 ms | 2.7921 ms | 1.6103 ms | 426661 | 247728 | 228777 | 2.2680 ms |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 275.42 µs | 1.9863 ms | 915.33 µs | 418125 | 246307 | 227606 | 2.3817 ms |
| [minicbor 2.3.1][minicbor] | 577.56 µs | 3.1319 ms | 1.8319 ms | 431269 | 252288 | 231234 | 2.2246 ms |
| [nanoserde 0.2.1][nanoserde] | 180.32 µs | 1.5464 ms | † | 567675 | 242000 | 233820 | 2.2601 ms |
| [postcard 1.2.0][postcard] | 449.66 µs | 2.0118 ms | 782.61 µs | 368557 | 224306 | 209660 | 2.0166 ms |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*971.55 µs\**</span> <span title="populate + encode">*2.7729 ms\**</span> | <span title="decode">*3.0136 ms\**</span> <span title="decode + convert">*3.2054 ms\**</span> | 2.3165 ms | 603084 | 309010 | 272320 | 3.0836 ms |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*987.89 µs\**</span> <span title="populate + encode">*2.5208 ms\**</span> | <span title="decode">*3.0769 ms\**</span> <span title="decode + convert">*3.1560 ms\**</span> | † | 603084 | 309010 | 272320 | 2.7880 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.0716 ms\**</span> <span title="populate + encode">*2.8303 ms\**</span> | <span title="decode">*3.3120 ms\**</span> <span title="decode + convert">*3.5244 ms\**</span> | † | 603084 | 309010 | 272320 | 2.8933 ms |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*1.6848 ms\**</span> <span title="populate + encode">*6.9042 ms\**</span> | <span title="decode + convert">*5.9457 ms\**</span> <span title="decode, unvalidated">*2.6390 ms\**</span> | † | 603084 | 309010 | 272320 | 2.6002 ms |
| [rkyv 0.8.18][rkyv] | 261.60 µs | <span title="unvalidated">*1.3474 ms\**</span> <span title="validated upfront with error">*1.7162 ms\**</span> | † | 602888 | 257431 | 221673 | 2.2774 ms |
| [ron 0.12.3][ron] | 8.5427 ms | 27.305 ms | 25.197 ms | 1479259 | 440536 | 347338 | 5.8692 ms |
| [savefile 0.20.7][savefile] | 150.86 µs | 1.6514 ms | † | 566691 | 241423 | 233494 | 2.2540 ms |
| [serde-zap 0.1.1][serde-zap] | 172.98 µs | 1.8410 ms | 673.33 µs | 368584 | 223680 | 208606 | 2.0403 ms |
| [wincode 0.6.3][wincode] | 168.05 µs | 1.6439 ms | 520.43 µs | 566675 | 241409 | 233490 | 2.4908 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*68.207 ns\**</span> | <span title="packed">*375.75 µs\**</span> <span title="validated on-demand with error">*384.39 ns\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*2.6175 ns\**</span> <span title="validated upfront with error">*2.4851 ms\**</span> | <span title="unvalidated">*1.6664 µs\**</span> <span title="validated upfront with error">*2.4335 ms\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*1.2951 ns\**</span> <span title="validated upfront with error">*274.87 µs\**</span> | <span title="unvalidated">*174.33 ns\**</span> <span title="validated upfront with error">*287.03 µs\**</span> | <span title="unvalidated">*723.96 ns\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*12.38%\**</span> <span title="prepend">*14.18%\**</span> | 38.83% | 8.77% | 66.59% | 71.32% | 72.77% | 30.54% |
| [bin-proto 1.1.0][bin-proto] | 6.58% | 42.09% | † | 58.01% | 84.04% | 78.69% | 35.14% |
| [bincode-next 3.2.1][bincode-next] | 54.45% <span title="cbor">*25.75%\**</span> <span title="fixed">*64.31%\**</span> | 81.58% <span title="cbor">*72.52%\**</span> <span title="fixed">*79.80%\**</span> | 38.24% <span title="cbor">*26.26%\**</span> <span title="fixed">*45.22%\**</span> | 89.18% <span title="cbor">*76.73%\**</span> <span title="fixed">*57.70%\**</span> | 90.70% <span title="cbor">*80.77%\**</span> <span title="fixed">*83.61%\**</span> | 88.07% <span title="cbor">*79.88%\**</span> <span title="fixed">*78.58%\**</span> | 39.75% <span title="cbor">*34.86%\**</span> <span title="fixed">*32.69%\**</span> |
| [bitcode 0.6.9][bitcode] | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.9.0][borsh] | 18.85% | 72.09% | † | 73.53% | 85.86% | 86.77% | 42.65% |
| capnp:<br> [capnp 0.28.7][capnp] | 23.57% <span title="packed">*10.17%\**</span> | † | † | 40.84% <span title="packed">*67.09%\**</span> | 59.91% <span title="packed">*68.66%\**</span> | 64.92% <span title="packed">*66.95%\**</span> | 22.27% <span title="packed">*34.07%\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 13.78% | 27.47% | 4.51% | 29.35% | 58.19% | 66.19% | 23.01% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 2.82% | 11.09% | † | 29.35% | 58.19% | 66.19% | 26.41% |
| [flatbuffers 26.12.11][flatbuffers] | 2.83% | † | † | 38.54% | 57.98% | 61.63% | 22.94% |
| [flexbuffers 26.12.11][flexbuffers] | 1.29% | 16.19% | 2.34% | 27.37% | 35.99% | 32.69% | 13.03% |
| json:<br> [flexon 0.4.9][flexon] | 4.61% | 30.00% | † | 20.05% | 43.05% | 50.59% | 14.47% |
| json:<br> [serde_json 1.0.157][serde_json] | 3.04% | 18.96% | † | 20.05% | 43.05% | 50.59% | 14.84% |
| json:<br> [simd-json 0.19.0][simd-json] | 4.95% | 29.33% | † | 20.05% | 43.05% | 50.59% | 14.86% |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 45.69% | 44.29% | 10.39% | 83.69% | 84.81% | 82.42% | 36.96% |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 7.00% | 40.08% | 8.48% | 77.04% | 81.89% | 80.31% | 36.25% |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 37.28% | 56.35% | 14.92% | 78.61% | 82.37% | 80.72% | 34.52% |
| [minicbor 2.3.1][minicbor] | 17.78% | 35.74% | 7.46% | 76.22% | 80.41% | 79.46% | 36.95% |
| [nanoserde 0.2.1][nanoserde] | 56.94% | 72.37% | † | 57.90% | 83.83% | 78.58% | 36.37% |
| [postcard 1.2.0][postcard] | 22.83% | 55.63% | 17.45% | 89.19% | 90.44% | 87.63% | 40.77% |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*10.57%\**</span> <span title="populate + encode">*3.70%\**</span> | <span title="decode">*37.14%\**</span> <span title="decode + convert">*34.92%\**</span> | 5.90% | 54.50% | 65.65% | 67.47% | 26.66% |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*10.39%\**</span> <span title="populate + encode">*4.07%\**</span> | <span title="decode">*36.37%\**</span> <span title="decode + convert">*35.46%\**</span> | † | 54.50% | 65.65% | 67.47% | 29.49% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*9.58%\**</span> <span title="populate + encode">*3.63%\**</span> | <span title="decode">*33.79%\**</span> <span title="decode + convert">*31.76%\**</span> | † | 54.50% | 65.65% | 67.47% | 28.41% |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*6.09%\**</span> <span title="populate + encode">*1.49%\**</span> | <span title="decode + convert">*18.82%\**</span> <span title="decode, unvalidated">*42.41%\**</span> | † | 54.50% | 65.65% | 67.47% | 31.62% |
| [rkyv 0.8.18][rkyv] | 39.25% | <span title="unvalidated">*83.06%\**</span> <span title="validated upfront with error">*65.21%\**</span> | † | 54.52% | 78.81% | 82.88% | 36.10% |
| [ron 0.12.3][ron] | 1.20% | 4.10% | 0.54% | 22.22% | 46.05% | 52.90% | 14.01% |
| [savefile 0.20.7][savefile] | 68.06% | 67.77% | † | 58.00% | 84.03% | 78.69% | 36.47% |
| [serde-zap 0.1.1][serde-zap] | 59.35% | 60.79% | 20.28% | 89.18% | 90.70% | 88.07% | 40.29% |
| [wincode 0.6.3][wincode] | 61.09% | 68.08% | 26.24% | 58.01% | 84.04% | 78.69% | 33.00% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*1.90%\**</span> | <span title="packed">*0.05%\**</span> <span title="validated on-demand with error">*45.35%\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*49.48%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*10.46%\**</span> <span title="validated upfront with error">*0.01%\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.06%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `mk48`

This data set is composed of mk48.io game updates that contain data with many exploitable patterns and invariants.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*4.5719 ms\**</span> <span title="prepend">*2.3353 ms\**</span> | 7.6410 ms | 1692383 | 1278579 | 1230538 | 10.684 ms |
| [bin-proto 1.1.0][bin-proto] | 5.1398 ms | 6.5843 ms | 1780759 | 1112665 | 1035921 | 9.7681 ms |
| [bincode-next 3.2.1][bincode-next] | 688.08 µs <span title="cbor">*1.5457 ms\**</span> <span title="fixed">*491.57 µs\**</span> | 2.6027 ms <span title="cbor">*3.4094 ms\**</span> <span title="fixed">*2.1235 ms\**</span> | 1392769 <span title="cbor">*1713214\**</span> <span title="fixed">*1843543\**</span> | 1101871 <span title="cbor">*1238227\**</span> <span title="fixed">*1126890\**</span> | 1046622 <span title="cbor">*1214793\**</span> <span title="fixed">*1033748\**</span> | 8.7442 ms <span title="cbor">*10.787 ms\**</span> <span title="fixed">*10.077 ms\**</span> |
| [bitcode 0.6.9][bitcode] | 650.25 µs | 2.0602 ms | 957214 | 862761 | 835849 | 2.9401 ms |
| [borsh 1.9.0][borsh] | 2.9332 ms | 2.6068 ms | 1509603 | 1092930 | 1023052 | 8.9872 ms |
| capnp:<br> [capnp 0.28.7][capnp] | 2.3573 ms <span title="packed">*4.1295 ms\**</span> | † | 2720424 <span title="packed">*1605715\**</span> | 1532307 <span title="packed">*1263829\**</span> | 1224496 <span title="packed">*1112160\**</span> | 13.380 ms <span title="packed">*7.5475 ms\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 3.0900 ms | 15.622 ms | 6011245 | 1673970 | 1443239 | 20.427 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 21.842 ms | 49.771 ms | 6011093 | 1673917 | 1443261 | 19.475 ms |
| [flatbuffers 26.12.11][flatbuffers] | 4.4977 ms | † | 2318228 | 1426953 | 1254182 | 12.456 ms |
| [flexbuffers 26.12.11][flexbuffers] | 36.151 ms | 33.769 ms | 5344656 | 2636862 | 2779878 | 31.435 ms |
| json:<br> [flexon 0.4.9][flexon] | 10.617 ms | 18.533 ms | 9370404 | 2370901 | 1817082 | 35.967 ms |
| json:<br> [serde_json 1.0.157][serde_json] | 19.299 ms | 28.240 ms | 9370404 | 2370901 | 1817082 | 36.830 ms |
| json:<br> [simd-json 0.19.0][simd-json] | 11.608 ms | 37.224 ms | 9370404 | 2370901 | 1817082 | 36.070 ms |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 910.31 µs | 4.4891 ms | 1445820 | 1140198 | 1122246 | 7.7074 ms |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 9.0149 ms | 8.5721 ms | 1724777 | 1242585 | 1210172 | 9.3546 ms |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 1.0236 ms | 4.1895 ms | 1663936 | 1215664 | 1179631 | 10.482 ms |
| [minicbor 2.3.1][minicbor] | 2.1197 ms | 8.8193 ms | 1749308 | 1255341 | 1230679 | 10.052 ms |
| [nanoserde 0.2.1][nanoserde] | 814.72 µs | 2.4188 ms | 1801687 | 1119655 | 1038266 | 9.7670 ms |
| [postcard 1.2.0][postcard] | 1.6165 ms | 3.6876 ms | 1297404 | 1068362 | 1026119 | 6.8643 ms |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*3.1710 ms\**</span> <span title="populate + encode">*6.8061 ms\**</span> | <span title="decode">*6.7642 ms\**</span> <span title="decode + convert">*7.8429 ms\**</span> | 1849844 | 1323304 | 1281767 | 9.8159 ms |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*4.9437 ms\**</span> <span title="populate + encode">*8.4035 ms\**</span> | <span title="decode">*8.0177 ms\**</span> <span title="decode + convert">*8.7726 ms\**</span> | 1849844 | 1323304 | 1281767 | 11.668 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*5.2448 ms\**</span> <span title="populate + encode">*11.651 ms\**</span> | <span title="decode">*11.446 ms\**</span> <span title="decode + convert">*12.443 ms\**</span> | 1849844 | 1323304 | 1281767 | 11.767 ms |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*8.9589 ms\**</span> <span title="populate + encode">*38.997 ms\**</span> | <span title="decode + convert">*22.268 ms\**</span> <span title="decode, unvalidated">*10.602 ms\**</span> | 1849844 | 1323304 | 1281767 | 11.312 ms |
| [rkyv 0.8.18][rkyv] | 921.57 µs | <span title="unvalidated">*1.7862 ms\**</span> <span title="validated upfront with error">*2.2736 ms\**</span> | 2067172 | 1369660 | 1196418 | 11.527 ms |
| [ron 0.12.3][ron] | 36.430 ms | 140.56 ms | 8651918 | 2210969 | 1799566 | 30.141 ms |
| [savefile 0.20.7][savefile] | 695.37 µs | 2.5439 ms | 1780775 | 1112676 | 1035943 | 9.2128 ms |
| [serde-zap 0.1.1][serde-zap] | 668.90 µs | 3.7842 ms | 1392769 | 1101871 | 1046622 | 8.5045 ms |
| [wincode 0.6.3][wincode] | 638.35 µs | 1.9373 ms | 1780759 | 1112665 | 1035921 | 9.1441 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*63.693 ns\**</span> | <span title="packed">*1.2285 ms\**</span> <span title="validated on-demand with error">*596.87 ns\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*2.4783 ns\**</span> <span title="validated upfront with error">*6.0544 ms\**</span> | <span title="unvalidated">*3.1147 µs\**</span> <span title="validated upfront with error">*5.8195 ms\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*1.1665 ns\**</span> <span title="validated upfront with error">*424.80 µs\**</span> | <span title="unvalidated">*315.37 ns\**</span> <span title="validated upfront with error">*413.46 µs\**</span> | <span title="unvalidated">*602.39 ns\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*10.75%\**</span> <span title="prepend">*21.05%\**</span> | 23.38% | 56.56% | 67.48% | 67.93% | 27.52% |
| [bin-proto 1.1.0][bin-proto] | 9.56% | 27.13% | 53.75% | 77.54% | 80.69% | 30.10% |
| [bincode-next 3.2.1][bincode-next] | 71.44% <span title="cbor">*31.80%\**</span> <span title="fixed">*100.00%\**</span> | 68.63% <span title="cbor">*52.39%\**</span> <span title="fixed">*84.12%\**</span> | 68.73% <span title="cbor">*55.87%\**</span> <span title="fixed">*51.92%\**</span> | 78.30% <span title="cbor">*69.68%\**</span> <span title="fixed">*76.56%\**</span> | 79.86% <span title="cbor">*68.81%\**</span> <span title="fixed">*80.86%\**</span> | 33.62% <span title="cbor">*27.26%\**</span> <span title="fixed">*29.18%\**</span> |
| [bitcode 0.6.9][bitcode] | 75.60% | 86.70% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.9.0][borsh] | 16.76% | 68.52% | 63.41% | 78.94% | 81.70% | 32.71% |
| capnp:<br> [capnp 0.28.7][capnp] | 20.85% <span title="packed">*11.90%\**</span> | † | 35.19% <span title="packed">*59.61%\**</span> | 56.30% <span title="packed">*68.27%\**</span> | 68.26% <span title="packed">*75.16%\**</span> | 21.97% <span title="packed">*38.95%\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 15.91% | 11.43% | 15.92% | 51.54% | 57.91% | 14.39% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 2.25% | 3.59% | 15.92% | 51.54% | 57.91% | 15.10% |
| [flatbuffers 26.12.11][flatbuffers] | 10.93% | † | 41.29% | 60.46% | 66.64% | 23.60% |
| [flexbuffers 26.12.11][flexbuffers] | 1.36% | 5.29% | 17.91% | 32.72% | 30.07% | 9.35% |
| json:<br> [flexon 0.4.9][flexon] | 4.63% | 9.64% | 10.22% | 36.39% | 46.00% | 8.17% |
| json:<br> [serde_json 1.0.157][serde_json] | 2.55% | 6.33% | 10.22% | 36.39% | 46.00% | 7.98% |
| json:<br> [simd-json 0.19.0][simd-json] | 4.23% | 4.80% | 10.22% | 36.39% | 46.00% | 8.15% |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 54.00% | 39.79% | 66.21% | 75.67% | 74.48% | 38.15% |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 5.45% | 20.84% | 55.50% | 69.43% | 69.07% | 31.43% |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 48.02% | 42.64% | 57.53% | 70.97% | 70.86% | 28.05% |
| [minicbor 2.3.1][minicbor] | 23.19% | 20.25% | 54.72% | 68.73% | 67.92% | 29.25% |
| [nanoserde 0.2.1][nanoserde] | 60.34% | 73.85% | 53.13% | 77.06% | 80.50% | 30.10% |
| [postcard 1.2.0][postcard] | 30.41% | 48.44% | 73.78% | 80.76% | 81.46% | 42.83% |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*15.50%\**</span> <span title="populate + encode">*7.22%\**</span> | <span title="decode">*26.41%\**</span> <span title="decode + convert">*22.77%\**</span> | 51.75% | 65.20% | 65.21% | 29.95% |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*9.94%\**</span> <span title="populate + encode">*5.85%\**</span> | <span title="decode">*22.28%\**</span> <span title="decode + convert">*20.36%\**</span> | 51.75% | 65.20% | 65.21% | 25.20% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*9.37%\**</span> <span title="populate + encode">*4.22%\**</span> | <span title="decode">*15.61%\**</span> <span title="decode + convert">*14.36%\**</span> | 51.75% | 65.20% | 65.21% | 24.99% |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*5.49%\**</span> <span title="populate + encode">*1.26%\**</span> | <span title="decode + convert">*8.02%\**</span> <span title="decode, unvalidated">*16.85%\**</span> | 51.75% | 65.20% | 65.21% | 25.99% |
| [rkyv 0.8.18][rkyv] | 53.34% | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*78.56%\**</span> | 46.31% | 62.99% | 69.86% | 25.51% |
| [ron 0.12.3][ron] | 1.35% | 1.27% | 11.06% | 39.02% | 46.45% | 9.75% |
| [savefile 0.20.7][savefile] | 70.69% | 70.22% | 53.75% | 77.54% | 80.68% | 31.91% |
| [serde-zap 0.1.1][serde-zap] | 73.49% | 47.20% | 68.73% | 78.30% | 79.86% | 34.57% |
| [wincode 0.6.3][wincode] | 77.01% | 92.20% | 53.75% | 77.54% | 80.69% | 32.15% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*1.83%\**</span> | <span title="packed">*0.03%\**</span> <span title="validated on-demand with error">*52.84%\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*47.07%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*10.13%\**</span> <span title="validated upfront with error">*0.01%\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.08%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `telemetry`

This strict synthetic observability batch stresses multi-byte UTF-8 and escape-heavy strings, raw binary blobs, worst-case 64-bit signed/high-bit varints, high-precision floats, sparse options, enums, and nested tag/span collections.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*79.204 µs\**</span> <span title="prepend">*64.284 µs\**</span> | 426.52 µs | 223.85 µs | 160283 | 75991 | 73334 | 538.85 µs |
| [bin-proto 1.1.0][bin-proto] | 753.55 µs | 777.01 µs | † | 196392 | 79180 | 75495 | 641.06 µs |
| [bincode-next 3.2.1][bincode-next] | 29.586 µs <span title="cbor">*63.886 µs\**</span> <span title="fixed">*26.110 µs\**</span> | 247.00 µs <span title="cbor">*345.66 µs\**</span> <span title="fixed">*231.77 µs\**</span> | 89.050 µs <span title="cbor">*153.94 µs\**</span> <span title="fixed">*78.451 µs\**</span> | 149948 <span title="cbor">*180197\**</span> <span title="fixed">*197892\**</span> | 70674 <span title="cbor">*84766\**</span> <span title="fixed">*79919\**</span> | 69019 <span title="cbor">*82532\**</span> <span title="fixed">*75461\**</span> | 557.22 µs <span title="cbor">*770.46 µs\**</span> <span title="fixed">*674.73 µs\**</span> |
| [bitcode 0.6.9][bitcode] | 24.738 µs | 192.86 µs | 64.925 µs | 140519 | 66489 | 66122 | 272.65 µs |
| [borsh 1.9.0][borsh] | 73.820 µs | 322.98 µs | † | 172228 | 77917 | 71224 | 669.13 µs |
| capnp:<br> [capnp 0.28.7][capnp] | 59.518 µs <span title="packed">*169.17 µs\**</span> | † | † | 237760 <span title="packed">*188555\**</span> | 99477 <span title="packed">*93204\**</span> | 87599 <span title="packed">*88468\**</span> | 720.32 µs <span title="packed">*626.91 µs\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 128.11 µs | 687.03 µs | 536.18 µs | 299028 | 100997 | 89156 | 881.86 µs |
| cbor:<br> [ciborium 0.2.2][ciborium] | 926.21 µs | 2.5147 ms | † | 298776 | 100973 | 89135 | 907.62 µs |
| [flatbuffers 26.12.11][flatbuffers] | 283.45 µs | † | † | 235704 | 102535 | 89350 | 804.46 µs |
| [flexbuffers 26.12.11][flexbuffers] | 1.4467 ms | 1.4554 ms | 1.2982 ms | 322628 | 138229 | 130221 | 1.1510 ms |
| json:<br> [flexon 0.4.9][flexon] | 590.55 µs | 1.1049 ms | † | 431550 | 126390 | 104666 | 1.6656 ms |
| json:<br> [serde_json 1.0.157][serde_json] | 847.45 µs | 1.5701 ms | † | 431550 | 126390 | 104666 | 1.6348 ms |
| json:<br> [simd-json 0.19.0][simd-json] | 645.49 µs | 1.1148 ms | † | 431550 | 126390 | 104666 | 1.5695 ms |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 25.350 µs | 360.16 µs | 140.29 µs | 151717 | 72213 | 72229 | 510.71 µs |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 489.03 µs | 660.86 µs | 489.86 µs | 171747 | 81941 | 79113 | 638.42 µs |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 26.963 µs | 295.87 µs | 116.83 µs | 157445 | 73615 | 72802 | 495.61 µs |
| [minicbor 2.3.1][minicbor] | 92.606 µs | 627.95 µs | 418.64 µs | 180193 | 84945 | 82083 | 649.92 µs |
| [nanoserde 0.2.1][nanoserde] | 47.535 µs | 329.40 µs | † | 196892 | 79550 | 75642 | 637.23 µs |
| [postcard 1.2.0][postcard] | 62.945 µs | 398.80 µs | 181.56 µs | 148633 | 70157 | 69321 | 518.05 µs |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*75.980 µs\**</span> <span title="populate + encode">*291.38 µs\**</span> | <span title="decode">*376.13 µs\**</span> <span title="decode + convert">*393.31 µs\**</span> | 218.26 µs | 167694 | 79133 | 75904 | 531.98 µs |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*96.334 µs\**</span> <span title="populate + encode">*283.06 µs\**</span> | <span title="decode">*473.66 µs\**</span> <span title="decode + convert">*492.03 µs\**</span> | † | 167694 | 79133 | 75904 | 556.58 µs |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*114.39 µs\**</span> <span title="populate + encode">*354.85 µs\**</span> | <span title="decode">*464.06 µs\**</span> <span title="decode + convert">*494.24 µs\**</span> | † | 167694 | 79133 | 75904 | 627.55 µs |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*183.04 µs\**</span> <span title="populate + encode">*970.61 µs\**</span> | <span title="decode + convert">*900.60 µs\**</span> <span title="decode, unvalidated">*330.72 µs\**</span> | † | 167694 | 79133 | 75904 | 578.04 µs |
| [rkyv 0.8.18][rkyv] | 42.678 µs | <span title="unvalidated">*196.62 µs\**</span> <span title="validated upfront with error">*270.18 µs\**</span> | † | 221552 | 98585 | 88228 | 846.79 µs |
| [ron 0.12.3][ron] | 2.3898 ms | 6.3984 ms | † | 408386 | 121641 | 103579 | 1.4505 ms |
| [savefile 0.20.7][savefile] | 28.458 µs | 321.87 µs | † | 196408 | 79192 | 75514 | 641.33 µs |
| [serde-zap 0.1.1][serde-zap] | 28.238 µs | 354.00 µs | 153.26 µs | 149948 | 70674 | 69019 | 523.54 µs |
| [wincode 0.6.3][wincode] | 22.256 µs | 253.51 µs | 85.415 µs | 196392 | 79180 | 75495 | 562.85 µs |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*56.141 ns\**</span> | <span title="packed">*76.173 µs\**</span> <span title="validated on-demand with error">*514.48 ns\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*2.1903 ns\**</span> <span title="validated upfront with error">*399.67 µs\**</span> | <span title="unvalidated">*1.8854 µs\**</span> <span title="validated upfront with error">*464.01 µs\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*1.2622 ns\**</span> <span title="validated upfront with error">*49.906 µs\**</span> | <span title="unvalidated">*231.08 ns\**</span> <span title="validated upfront with error">*48.889 µs\**</span> | <span title="unvalidated">*332.88 ns\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1016.3][bilrost] | <span title="encode">*28.10%\**</span> <span title="prepend">*34.62%\**</span> | 45.22% | 29.00% | 87.67% | 87.50% | 90.17% | 50.60% |
| [bin-proto 1.1.0][bin-proto] | 2.95% | 24.82% | † | 71.55% | 83.97% | 87.58% | 42.53% |
| [bincode-next 3.2.1][bincode-next] | 75.22% <span title="cbor">*34.84%\**</span> <span title="fixed">*85.24%\**</span> | 78.08% <span title="cbor">*55.79%\**</span> <span title="fixed">*83.21%\**</span> | 72.91% <span title="cbor">*42.18%\**</span> <span title="fixed">*82.76%\**</span> | 93.71% <span title="cbor">*77.98%\**</span> <span title="fixed">*71.01%\**</span> | 94.08% <span title="cbor">*78.44%\**</span> <span title="fixed">*83.20%\**</span> | 95.80% <span title="cbor">*80.12%\**</span> <span title="fixed">*87.62%\**</span> | 48.93% <span title="cbor">*35.39%\**</span> <span title="fixed">*40.41%\**</span> |
| [bitcode 0.6.9][bitcode] | 89.97% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.9.0][borsh] | 30.15% | 59.71% | † | 81.59% | 85.33% | 92.84% | 40.75% |
| capnp:<br> [capnp 0.28.7][capnp] | 37.39% <span title="packed">*13.16%\**</span> | † | † | 59.10% <span title="packed">*74.52%\**</span> | 66.84% <span title="packed">*71.34%\**</span> | 75.48% <span title="packed">*74.74%\**</span> | 37.85% <span title="packed">*43.49%\**</span> |
| cbor:<br> [cbor4ii 1.2.5][cbor4ii] | 17.37% | 28.07% | 12.11% | 46.99% | 65.83% | 74.16% | 30.92% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 2.40% | 7.67% | † | 47.03% | 65.85% | 74.18% | 30.04% |
| [flatbuffers 26.12.11][flatbuffers] | 7.85% | † | † | 59.62% | 64.85% | 74.00% | 33.89% |
| [flexbuffers 26.12.11][flexbuffers] | 1.54% | 13.25% | 5.00% | 43.55% | 48.10% | 50.78% | 23.69% |
| json:<br> [flexon 0.4.9][flexon] | 3.77% | 17.45% | † | 32.56% | 52.61% | 63.17% | 16.37% |
| json:<br> [serde_json 1.0.157][serde_json] | 2.63% | 12.28% | † | 32.56% | 52.61% | 63.17% | 16.68% |
| json:<br> [simd-json 0.19.0][simd-json] | 3.45% | 17.30% | † | 32.56% | 52.61% | 63.17% | 17.37% |
| messagepack:<br> [msgpacker 0.7.2][msgpacker] | 87.79% | 53.55% | 46.28% | 92.62% | 92.07% | 91.54% | 53.39% |
| messagepack:<br> [rmp-serde 1.3.1][rmp-serde] | 4.55% | 29.18% | 13.25% | 81.82% | 81.14% | 83.58% | 42.71% |
| messagepack:<br> [zerompk 0.8.0][zerompk] | 82.54% | 65.18% | 55.57% | 89.25% | 90.32% | 90.82% | 55.01% |
| [minicbor 2.3.1][minicbor] | 24.03% | 30.71% | 15.51% | 77.98% | 78.27% | 80.56% | 41.95% |
| [nanoserde 0.2.1][nanoserde] | 46.82% | 58.55% | † | 71.37% | 83.58% | 87.41% | 42.79% |
| [postcard 1.2.0][postcard] | 35.36% | 48.36% | 35.76% | 94.54% | 94.77% | 95.39% | 52.63% |
| protobuf:<br> [buffa 0.9.2][buffa] | <span title="encode">*29.29%\**</span> <span title="populate + encode">*7.64%\**</span> | <span title="decode">*51.27%\**</span> <span title="decode + convert">*49.04%\**</span> | 29.75% | 83.79% | 84.02% | 87.11% | 51.25% |
| protobuf:<br> [prost 0.14.6][prost] | <span title="encode">*23.10%\**</span> <span title="populate + encode">*7.86%\**</span> | <span title="decode">*40.72%\**</span> <span title="decode + convert">*39.20%\**</span> | † | 83.79% | 84.02% | 87.11% | 48.99% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*19.46%\**</span> <span title="populate + encode">*6.27%\**</span> | <span title="decode">*41.56%\**</span> <span title="decode + convert">*39.02%\**</span> | † | 83.79% | 84.02% | 87.11% | 43.45% |
| protobuf:<br> [protobuf 4.36.2-release][protobuf4] | <span title="encode">*12.16%\**</span> <span title="populate + encode">*2.29%\**</span> | <span title="decode + convert">*21.41%\**</span> <span title="decode, unvalidated">*58.32%\**</span> | † | 83.79% | 84.02% | 87.11% | 47.17% |
| [rkyv 0.8.18][rkyv] | 52.15% | <span title="unvalidated">*98.09%\**</span> <span title="validated upfront with error">*71.38%\**</span> | † | 63.42% | 67.44% | 74.94% | 32.20% |
| [ron 0.12.3][ron] | 0.93% | 3.01% | † | 34.41% | 54.66% | 63.84% | 18.80% |
| [savefile 0.20.7][savefile] | 78.21% | 59.92% | † | 71.54% | 83.96% | 87.56% | 42.51% |
| [serde-zap 0.1.1][serde-zap] | 78.82% | 54.48% | 42.36% | 93.71% | 94.08% | 95.80% | 52.08% |
| [wincode 0.6.3][wincode] | 100.00% | 76.08% | 76.01% | 71.55% | 83.97% | 87.58% | 48.44% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| capnp:<br> [capnp 0.28.7][capnp] | <span title="validated on-demand with error">*2.25%\**</span> | <span title="packed">*0.30%\**</span> <span title="validated on-demand with error">*44.92%\**</span> | ‡ |
| [flatbuffers 26.12.11][flatbuffers] | <span title="unvalidated">*57.63%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*12.26%\**</span> <span title="validated upfront with error">*0.05%\**</span> | ‡ |
| [rkyv 0.8.18][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.47%\**</span> | <span title="unvalidated">*100.00%\**</span> |

[bilrost]: https://crates.io/crates/bilrost/0.1016.3
[bin-proto]: https://crates.io/crates/bin-proto/1.1.0
[bincode-next]: https://crates.io/crates/bincode-next/3.2.1
[bitcode]: https://crates.io/crates/bitcode/0.6.9
[borsh]: https://crates.io/crates/borsh/1.9.0
[buffa]: https://crates.io/crates/buffa/0.9.2
[capnp]: https://crates.io/crates/capnp/0.28.7
[cbor4ii]: https://crates.io/crates/cbor4ii/1.2.5
[ciborium]: https://crates.io/crates/ciborium/0.2.2
[flatbuffers]: https://crates.io/crates/flatbuffers/26.12.11
[flexbuffers]: https://crates.io/crates/flexbuffers/26.12.11
[flexon]: https://crates.io/crates/flexon/0.4.9
[minicbor]: https://crates.io/crates/minicbor/2.3.1
[msgpacker]: https://crates.io/crates/msgpacker/0.7.2
[nanoserde]: https://crates.io/crates/nanoserde/0.2.1
[postcard]: https://crates.io/crates/postcard/1.2.0
[prost]: https://crates.io/crates/prost/0.14.6
[protobuf]: https://crates.io/crates/protobuf/3.7.2
[protobuf4]: https://crates.io/crates/protobuf/4.36.2-release
[rkyv]: https://crates.io/crates/rkyv/0.8.18
[rmp-serde]: https://crates.io/crates/rmp-serde/1.3.1
[ron]: https://crates.io/crates/ron/0.12.3
[savefile]: https://crates.io/crates/savefile/0.20.7
[serde-zap]: https://crates.io/crates/serde-zap/0.1.1
[serde_json]: https://crates.io/crates/serde_json/1.0.157
[simd-json]: https://crates.io/crates/simd-json/0.19.0
[wincode]: https://crates.io/crates/wincode/0.6.3
[zerompk]: https://crates.io/crates/zerompk/0.8.0


## Footnotes

\* *mouse over for situational details*

† *this deserialization capability is not supported*

‡ *buffer mutation is not supported (`capnp` and `flatbuffers` may support it in other languages, not Rust)*

---

[Code of Conduct](CODE_OF_CONDUCT.md) · [Security Policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Attributions](ATTRIBUTIONS.md) · [MIT License](LICENSE)

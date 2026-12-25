# 参与 Apich Rust 序列化基准测试开发

[English](CONTRIBUTING.md)

欢迎任何能够提升本基准测试准确性、公平性、可复现性与时效性的贡献。

## 本地构建与验证

请使用 Rust nightly（与 `rust-toolchain.toml` 一致）、`wasm32-unknown-unknown` 目标以及 `trunk`（用于构建 `pages/` 下的交互式网站）。

```console
cargo test -p schema -p parser -p formatter
cargo test --test strict_roundtrip
cargo check --benches
```

如需运行完整基准测试并重新生成 `README.md` 与 `README.zh-CN.md`：

```console
cargo run --locked -p bencher
```

## 按改动选择检查项

| 改动范围 | 源码与测试路径 | 对应的检查命令 |
|---|---|---|
| Crate 适配器或基准测试框架 | `src/bench_*.rs`、`benches/bench.rs`、`Cargo.toml` | `cargo check --benches` 与 `cargo test --test strict_roundtrip` |
| 数据集或 Schema 定义 | `src/datasets/*`、`build.rs`、`protobuf4-generated/` | `cargo check --features regenerate` 与 `cargo test --test strict_roundtrip` |
| 解析器、Schema 或 README 格式化工具 | `tools/schema/`、`tools/parser/`、`tools/formatter/` | `cargo test -p schema -p parser -p formatter` |
| 交互式网站（`benchmark.apich.org`） | `pages/` | `cd pages && trunk build --release --features hydrate && cargo run --features ssr --bin ssg -- dist /pkg/apich-benchmark-site.js /assets/css/style.css` |
| 文档与模板 | `tools/README*.template`、`*.md` | 使用 `formatter` 重新生成 `README.md` / `README.zh-CN.md`，请勿直接手改生成产物 |

## 更新、新增与移除 Crate

### 更新现有 Crate

- 更新至最新发布且符合语义化版本兼容的稳定版本（除非该 Crate 尚无稳定版，否则不要更新到预发布版本）。
- 遵守 **7 天冷静期**：目标版本在 crates.io 上发布时间须满一周。
- 保持改动最小且独立：每个 Pull Request 仅更新一个序列化框架。

### 新增 Crate

- 仅接纳处于积极维护状态、文档清晰且可稳定构建的 Crate。
- 请尽量提供愿意协助维护该适配器（应对数据集或工具链升级）的联系人句柄。
- 公平实现所有适用数据集，包括 `PartialEq` 往返一致性校验以及（如支持）`BorrowableData` / 零拷贝变体。

### 移除策略

长期无人维护或持续构建失败且无法修复的 Crate 可能会被移出基准测试套件，以保证整体健康运行。

## AI 辅助开发说明

在代码整洁、准确且经过充分验证的前提下，欢迎使用 AI 辅助开发工具。请在 Pull Request 描述中如实披露 AI 辅助情况，并确保所有讨论遵守我们的[行为准则](CODE_OF_CONDUCT_zh.md)。

## 提交改动

请在 Pull Request 中说明对基准结果或用户可见行为的影响，并列出实际运行的验证命令。需要保密的安全问题请通过[安全策略](SECURITY.zh-CN.md)中的渠道报告。

如需提交带有开发者来源证明（DCO）签署和加密签名的提交，请先阅读 DCO 并配置 Git 身份和签名密钥，暂存改动后运行 `git commit -s -S`。运行 `git log -1 --show-signature --format=full` 可同时检查签署与签名。[DCO 1.1](https://developercertificate.org/) · [Git 提交选项](https://git-scm.com/docs/git-commit)

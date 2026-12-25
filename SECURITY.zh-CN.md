# 安全策略

[English](SECURITY.md) | [简体中文](SECURITY.zh-CN.md)

## 支持范围

安全更新适用于本仓库的 `master` 分支，包括基准测试套件（`src/`、`benches/`）、结果解析与格式化工具（`tools/`）以及静态网站生成器（`pages/`）。

## 报告漏洞

请通过 **security@apich.org** 私下报告疑似漏洞，并注明受影响的组件、Crate 版本或工具链步骤、影响范围，以及在可安全分享前提下的最小复现样例。

请勿针对安全漏洞、被测依赖的供应链风险或零拷贝 / `unsafe` 适配器中的健全性（soundness）缺陷公开提交 Issue。

## 供应链与执行边界

- **Crate 冷静期：** 依赖更新须遵守在 crates.io 发布后至少 7 天的冷静期，以降低供应链风险。
- **预编译代码生成工具：** `prebuilt/` 中的 Windows 代码生成二进制文件（`protoc.exe`、`capnp.exe`、`flatc.exe`）仅用于本地重新生成 Schema；CI 在 Linux 上使用经过校验的上游发行版。
- **不可信输入：** 使用 `unsafe` 的基准适配器（例如未校验的零拷贝读取）在报告中均明确标注为 `unvalidated`，绝不应被视为可用于处理不可信网络输入的安全路径。

## 组织贡献者标准

以下要求适用于组织成员；外部贡献者可将其作为配置自身开发环境的参考。

- **工作站**：推荐使用 Fedora KDE Plasma Desktop，并在受组织管理的工作站上启用 LUKS 全盘加密。
- **终端安全**：组织主机启用 Wazuh 代理、强制模式 SELinux、firewalld、Lynis、ClamAV、rkhunter、chkrootkit、AIDE 与 unhide，并配合 Wazuh、Greenbone 及经授权的网络资产盘点服务。
- **身份认证**：组织账号与 SSH 访问须使用基于 YubiKey 的身份认证。

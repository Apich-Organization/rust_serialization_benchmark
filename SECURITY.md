# Security Policy

[English](SECURITY.md) | [简体中文](SECURITY.zh-CN.md)

## Supported Scope

Security updates apply to the `master` branch of this repository, including the benchmark harness (`src/`, `benches/`), the result parser and formatter (`tools/`), and the static site generator (`pages/`).

## Reporting a Vulnerability

Report suspected vulnerabilities privately to **security@apich.org**. Describe the affected component, crate version, or toolchain step, along with its impact and a minimal reproduction when it is safe to share.

Please do not open public issues for security vulnerabilities, supply-chain concerns in benchmarked dependencies, or soundness bugs in zero-copy / `unsafe` benchmark adapters.

## Supply-Chain & Execution Boundaries

- **Crate cooldown:** Dependency updates follow a minimum 7-day cooldown after publication on crates.io to reduce supply-chain exposure.
- **Prebuilt codegen tools:** Windows codegen binaries in `prebuilt/` (`protoc.exe`, `capnp.exe`, `flatc.exe`) are pinned for local schema regeneration; CI runs on Linux using verified upstream releases.
- **Untrusted inputs:** Benchmark adapters that use `unsafe` (such as unchecked zero-copy reads) are explicitly labeled as `unvalidated` in reports and must never be treated as safe for untrusted network input.

## Organization Contributor Standards

These requirements apply to organization members; external contributors may use them as guidance for their own environments.

- **Workstations**: Fedora KDE Plasma Desktop is recommended, with LUKS full-disk encryption enabled on managed workstations.
- **Endpoint security**: Managed hosts use Wazuh agents, enforcing SELinux, firewalld, Lynis, ClamAV, rkhunter, chkrootkit, AIDE, and unhide, alongside Wazuh, Greenbone, and authorized network inventory services.
- **Identity**: Organization accounts and SSH access require YubiKey-backed authentication.

<div align="center">

<pre>
####################################################################################################
#                                                                                                  #
#                                                                                                  #
#        ____                       _ _         _____                _                             #
#       / ___|  ___  ___ _   _ _ __(_) |_ _   _| ____|_ ____   _____| | ___  _ __   ___  ___       #
#       \___ \ / _ \/ __| | | | '__| | __| | | |  _| | '_ \ \ / / _ \ |/ _ \| '_ \ / _ \/ __|      #
#        ___) |  __/ (__| |_| | |  | | |_| |_| | |___| | | \ V /  __/ | (_) | |_) |  __/\__ \      #
#       |____/ \___|\___|\__,_|_|  |_|\__|\__, |_____|_| |_|\_/ \___|_|\___/| .__/ \___||___/      #
#                                         |___/                             |_|                    #
#                                                                                                  #
#                                                                                                  #
####################################################################################################
</pre>

*Formal policy semantics, a hardened runtime, and audit-ready bundles—specified, built, and checked in the open.*

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Lean](https://img.shields.io/badge/Lean-4.17-1f6feb.svg)](https://leanprover.github.io/)
[![Rust](https://img.shields.io/badge/Rust-1.88-dea584.svg)](https://www.rust-lang.org/)

</div>

This repository ties together **machine-checked specifications** (Lean&nbsp;4), a **Rust** policy engine with a **Wasmtime** evaluation path, **Python** tooling for compliance bundles and linting, and optional **Go**, **Node**, and **Python** bindings. Continuous integration runs formatters, tests, and supply-chain gates so the default branch stays reproducible and reviewable.

---

### Documentation

| Resource | Description |
| :-- | :-- |
| [docs/README.md](docs/README.md) | Index of all documentation |
| [Architecture](docs/ARCHITECTURE.md) | Data flow, components, CI mapping |
| [Contributing](CONTRIBUTING.md) | Setup, style, and PR expectations |
| [Security](SECURITY.md) | Reporting vulnerabilities, SBOM, tooling |
| [Traceability](TRACEABILITY.md) | Lean modules ↔ Rust and automation |

---

## What you will find here

| Layer | Role |
| :---- | :--- |
| **Specifications** | RBAC/ABAC, tenant isolation, and attestation models live under `Spec/`, checked with Lake. |
| **Runtime** | The `policyengine` crate loads policies, evaluates them (including WASM), and supports attestation workflows. |
| **Tooling** | Scripts and packages under `bundle/` and `scripts/` produce and validate compliance-oriented artifacts. |
| **Bindings** | Thin shims in `bindings/` integrate with host languages; CI smoke-checks where cross-compilation applies. |

---

## Project focus

These are the outcomes the codebase is organized around. All are active development areas—not a maturity matrix.

| ID | Theme | Where to look |
| :-- | :---- | :------------ |
| SE-1 | RBAC / ABAC semantics | `Spec/RBAC/`, `engine/` |
| SE-2 | Multi-tenant isolation | `Spec/Tenant/`, FSM and isolation modules |
| SE-3 | Attestation flows | `Spec/Attest/`, `engine` attestation helpers, `attest-verify` |
| SE-4 | WASM policy evaluation | Wasmtime path; WASM smoke job in CI |
| SE-5 | Compliance bundles | `bundle/gen.py`, `bundle/validate_manifest.py` |

---

## Architecture (overview)

For a full component list and CI gate mapping, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

```mermaid
flowchart TB
  subgraph spec["Formal layer — Lean"]
    RBAC["RBAC / ABAC"]
    TEN["Tenant FSM and isolation"]
    ATT["Attestation model"]
  end

  subgraph rt["Runtime — Rust"]
    PE["policyengine"]
    WASM["Wasmtime"]
  end

  subgraph tools["Tooling"]
    GEN["bundle/gen.py"]
    VAL["validate_manifest.py"]
    LINT["policy_lint.py"]
  end

  subgraph bind["Bindings"]
    B["Go · Node · Python"]
  end

  RBAC --> PE
  TEN --> PE
  ATT --> PE
  PE --> WASM
  PE --> GEN
  GEN --> VAL
  PE --> bind
  LINT -.-> PE
```

---

## Repository map

| Path | Contents |
| :--- | :------- |
| [`Spec/`](Spec/) | Lean sources (`lake build`; smoke: `lake exe test_rbac`, `test_tenant`, `test_attest`) |
| [`engine/`](engine/) | `policyengine` — library plus `policyengine-server`, `rbac-gen`, `attest-verify` |
| [`bundle/`](bundle/) | Compliance bundle Python package |
| [`bindings/`](bindings/) | `go`, `node` (Neon), `python` (PyO3) |
| [`examples/`](examples/) | Sample `policy.yaml` files |
| [`scripts/`](scripts/) | e.g. [`policy_lint.py`](scripts/policy_lint.py) — see [scripts/README.md](scripts/README.md) |
| [`tests/`](tests/) | Python tests |
| [`docs/`](docs/) | Architecture and doc index |
| [`.github/workflows/`](.github/workflows/) | Rust, Lean, Python, security, SBOM, bindings, CodeQL |

Pinned toolchains: [`lean-toolchain`](lean-toolchain), [`rust-toolchain.toml`](rust-toolchain.toml).

---

## Prerequisites

| Tool | Purpose |
| :--- | :------ |
| [elan](https://github.com/leanprover/elan) | Installs the pinned Lean toolchain from `lean-toolchain` |
| [rustup](https://rustup.rs/) | Installs the Rust toolchain from `rust-toolchain.toml` (1.88) |
| Python **3.12+** | Editable install: `pip install -e ".[dev]"` via [`pyproject.toml`](pyproject.toml) |
| Docker | Optional — [`Dockerfile`](Dockerfile), [`Dockerfile.sgx`](Dockerfile.sgx), [`Dockerfile.sev`](Dockerfile.sev), [`docker-compose.jepsen.yml`](docker-compose.jepsen.yml) |

---

## Quick start

```bash
git clone https://github.com/your-username/security-envelopes.git
cd security-envelopes

# Lean (one-time)
curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh

# Rust (one-time)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

pip install -e ".[dev]"

lake build
cargo build --release
```

---

## Verify your install

Run the same categories of checks CI exercises:

```bash
# Lean smoke executables (see lakefile.lean)
lake exe test_rbac && lake exe test_tenant && lake exe test_attest

# Rust
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Python
ruff check bundle scripts tests
pytest tests/ -v

# Optional locally; required in CI for Rust changes affecting deps
cargo deny check
cargo audit
```

**Example policies** — [`examples/`](examples/) (e.g. `examples/01_simple_rbac/policy.yaml`):

```bash
python scripts/policy_lint.py examples/*/policy.yaml
```

**CLI entry points** (from repo root):

```bash
cargo run -p policyengine --bin rbac-gen -- --help
cargo run -p policyengine --bin attest-verify -- --help
python bundle/gen.py --help
```

There is no bundled `examples/go/main.go`; wire your own tests against the crates and bindings you need.

---

## Continuous integration

| Workflow | What it covers |
| :--------- | :------------- |
| `ci-rust.yml` | fmt, clippy, deny, audit, tests, release binaries, WASM smoke |
| `ci-lean.yml` | `lake build`, Lean executables |
| `ci-python.yml` | ruff, mypy (selected modules), pytest |
| `policy-lint.yml` | YAML policies under `examples/` |
| `ci-security.yml` | Scheduled audit + deny |
| `ci-sbom.yml` | SBOM artifact on `main` (CycloneDX via Anchore action) |
| `codeql.yml` | CodeQL for Rust |
| `ci-bindings-*.yml` | Go / Node / Python binding smoke checks |
| `formal-verify.yml` | Optional external formal verification hook |

---

## Contributing and security

Contributing guidelines, pre-commit, and review expectations: **[CONTRIBUTING.md](CONTRIBUTING.md)**.

Vulnerability reporting and supply-chain notes: **[SECURITY.md](SECURITY.md)**.

---

## Performance

Treat latency and scale figures as **deployment-specific** until you measure them in your environment and record results in benchmarks or release notes.

---

## License

[MIT](LICENSE).

---

## Acknowledgments

[Lean](https://leanprover.github.io/), the Rust project, [Wasmtime](https://wasmtime.dev/), [mathlib](https://github.com/leanprover-community/mathlib4), and everyone building open, verifiable systems.

## Summary

<!-- What does this PR change and why? -->

## How tested

- [ ] `cargo fmt`, `cargo clippy -D warnings`, `cargo test` (if Rust changed)
- [ ] `cargo deny check` / `cargo audit` (if dependencies or lockfiles changed)
- [ ] `lake build` and `lake exe test_rbac`, `test_tenant`, `test_attest` (if Lean changed)
- [ ] `ruff check`, `pytest tests/` (if Python changed)

## Checklist

- [ ] No secrets or credentials committed
- [ ] [TRACEABILITY.md](../TRACEABILITY.md) updated if formal spec ↔ code mapping changed
- [ ] [docs/README.md](../docs/README.md) or [README.md](../README.md) updated if user-facing workflows or layout changed materially

import Lake
open Lake DSL

package security_envelopes where
  srcDir := "Spec"

require mathlib from git
  "https://github.com/leanprover-community/mathlib4.git" @ "v4.17.0"

@[default_target]
lean_lib SecurityEnvelopes where
  roots := #[
    `RBAC.Core,
    `RBAC.Proofs,
    `RBAC.ABAC,
    `Tenant.FSM,
    `Tenant.Isolation,
    `Tenant.Integration,
    `Attest.Quote,
    `Attest.SGX,
    `Attest.SEV
  ]

lean_exe test_rbac where
  root := `Tests.RBAC

lean_exe test_tenant where
  root := `Tests.Tenant

lean_exe test_attest where
  root := `Tests.Attest

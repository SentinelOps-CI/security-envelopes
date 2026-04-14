/-
# RBAC executable smoke test

Minimal entrypoint so `lake exe test_rbac` runs in CI. Expand with deeper
examples as the API stabilizes.
-/

import RBAC.Core
import RBAC.Proofs

namespace Tests.RBAC

def main : IO Unit := do
  IO.println "RBAC smoke test: OK"

end Tests.RBAC

/-
# Tenant executable smoke test
-/

import Tenant.FSM
import Tenant.Isolation

namespace Tests.Tenant

def main : IO Unit := do
  let fsm := TenantFSM.mkEmpty
  let _ := Tenant.Isolation.stateConsistency fsm
  IO.println "Tenant smoke test: OK"

end Tests.Tenant

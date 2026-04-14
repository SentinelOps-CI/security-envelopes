/-
# Tenant isolation properties

This module exposes isolation-related propositions used by tests and proofs,
built on the FSM model in `Tenant.FSM`.
-/

import Tenant.FSM

open Tenant

namespace Tenant.Isolation

def isolationInvariant (state : TenantState) : Prop :=
  IsolationInvariants.isolationInvariant state

def nonInterference (fsm : TenantFSM) : Prop :=
  IsolationInvariants.noCrossTenantAccess fsm.state

def resourceQuotaEnforcement (fsm : TenantFSM) : Prop :=
  IsolationInvariants.resourceUsageWithinQuotas fsm.state

def namespaceIsolation (fsm : TenantFSM) : Prop :=
  IsolationInvariants.allNamespacesBelongToExistingTenants fsm.state ∧
  IsolationInvariants.allUsageCorrespondsToExistingNamespaces fsm.state

def stateConsistency (fsm : TenantFSM) : Prop :=
  IsolationInvariants.isolationInvariant fsm.state

end Tenant.Isolation

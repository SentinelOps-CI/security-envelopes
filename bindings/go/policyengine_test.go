package policyengine

import "testing"

func TestPackageBuilds(t *testing.T) {
	t.Log("Go bindings package loads; CGO linkage is validated in environments with libpolicyengine.")
}

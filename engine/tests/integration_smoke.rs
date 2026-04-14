//! Integration smoke tests for the policy engine crate.

use policyengine::config::Config;
use policyengine::PolicyEngine;

#[tokio::test]
async fn engine_starts_with_default_config() {
    let engine = PolicyEngine::new(Config::default()).await;
    assert!(engine.is_ok());
}

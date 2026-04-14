//! Verify a JSON-encoded attestation quote (development / CI helper).

use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;
use policyengine::attestation::{AttestationConfig, AttestationQuote, AttestationVerifier};

#[derive(Parser, Debug)]
#[command(name = "attest-verify")]
struct Args {
    /// Path to JSON attestation quote
    #[arg(short, long)]
    quote: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let raw = fs::read_to_string(&args.quote).context("read quote file")?;
    let quote: AttestationQuote = serde_json::from_str(&raw).context("parse JSON quote")?;

    let config = AttestationConfig {
        max_quote_age_seconds: 3600,
        trusted_public_keys: vec![],
        required_features: vec![],
        min_platform_version: "0".into(),
    };
    let mut verifier = AttestationVerifier::new(config);
    let result = verifier.verify_quote(&quote)?;
    println!("{result:#?}");
    Ok(())
}

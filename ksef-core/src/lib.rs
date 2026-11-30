//! Core domain logic for mAI-KSeF: invoice model, config loading, FA(3) XML
//! generation, and the KSeF client.
//!
//! Both the CLI (`ksef-cli`) and future front-ends (MCP server, web) are thin
//! layers over this crate.

pub mod client;
pub mod config;
pub mod fa3;
pub mod model;

pub use client::{Client, Environment, Token};
pub use config::load_invoice;
pub use model::Invoice;

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// The sample invoice, embedded at compile time from the shared fixture.
    const SAMPLE_TOML: &str = include_str!("../tests/fixtures/sample.toml");

    fn sample_invoice() -> Invoice {
        toml::from_str(SAMPLE_TOML).expect("sample.toml fixture must parse")
    }

    #[test]
    fn totals_match_known_invoice() {
        let inv = sample_invoice();
        // From the real September 2026 invoice.
        assert_eq!(inv.total_net(), dec!(11111.11));
        assert_eq!(inv.total_vat(), dec!(2555.56));
        assert_eq!(inv.total_gross(), dec!(13666.67));
    }

    #[test]
    fn fa3_renders_and_contains_key_fields() {
        let inv = sample_invoice();
        let xml = fa3::render(&inv);
        assert!(xml.starts_with("<?xml"));
        assert!(xml.contains("<NIP>1234567883</NIP>"));
        assert!(xml.contains("<NIP>9876543210</NIP>"));
        assert!(xml.contains("<P_2>1/09/2026</P_2>"));
        assert!(xml.contains("<P_15>13666.67</P_15>"));
        // Bank account spaces are stripped.
        assert!(xml.contains("<NrRB>20161019027790033568019355</NrRB>"));
    }

    #[test]
    fn invoice_with_nip_typo_fails_to_load() {
        let typo = SAMPLE_TOML.replace("1234567883", "1234567833");
        let err = toml::from_str::<Invoice>(&typo).unwrap_err().to_string();
        assert!(err.contains("invalid checksum"), "unexpected error: {err}");
    }

    #[test]
    fn environment_defaults_to_test() {
        assert_eq!(Environment::default(), Environment::Test);
        assert!(!Environment::default().is_production());
    }
}

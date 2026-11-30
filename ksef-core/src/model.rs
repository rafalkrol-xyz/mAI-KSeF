//! Domain model for a KSeF invoice.
//!
//! This is deliberately scoped to the recurring B2B service invoice shape
//! (one seller, one buyer, service line items at a single VAT rate). It is not
//! a general FA(3) model — it covers the subset actually used, and can grow.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::Date;


/// Polish tax identifier (NIP): 10 digits, validated on construction.
///
/// Checks the FA(3) XSD pattern `[1-9]((\d[1-9])|([1-9]\d))\d{7}` and the
/// mod-11 checksum, so a typo in `invoice.toml` fails at load time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Nip(String);

/// Why a string is not a valid [`Nip`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NipError {
    #[error("NIP {0:?} must be exactly 10 digits (no dashes or spaces)")]
    Format(String),
    #[error("NIP {0:?} is not allowed by the FA(3) schema (first digit 0, or digits 2-3 are \"00\")")]
    Pattern(String),
    #[error("NIP {0:?} has an invalid checksum (typo?)")]
    Checksum(String),
}

impl Nip {
    /// Checksum weights for the first 9 digits.
    const WEIGHTS: [u32; 9] = [6, 5, 7, 2, 3, 4, 5, 6, 7];

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Nip {
    type Error = NipError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        // Digits as numbers; `None` if any char is not an ASCII digit.
        let digits: Option<Vec<u32>> = raw.chars().map(|c| c.to_digit(10)).collect();
        let digits = match digits {
            Some(d) if d.len() == 10 => d,
            _ => return Err(NipError::Format(raw)),
        };

        if digits[0] == 0 || (digits[1] == 0 && digits[2] == 0) {
            return Err(NipError::Pattern(raw));
        }

        let sum: u32 = digits.iter().zip(Self::WEIGHTS).map(|(d, w)| d * w).sum();
        // A remainder of 10 can never match one digit, so it is always invalid.
        if sum % 11 != digits[9] {
            return Err(NipError::Checksum(raw));
        }

        Ok(Nip(raw))
    }
}

impl From<Nip> for String {
    fn from(nip: Nip) -> Self {
        nip.0
    }
}

impl std::fmt::Display for Nip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}


/// A party on the invoice (seller or buyer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Party {
    /// Polish tax identifier, validated when the invoice is loaded.
    pub nip: Nip,
    /// Legal name.
    pub name: String,
    pub address: Address,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    /// Street line, e.g. "Agrykola 1".
    pub street: String,
    /// Postal code, e.g. "00-460".
    pub postal_code: String,
    /// City, e.g. "Warszawa".
    pub city: String,
    /// ISO country code, e.g. "PL".
    #[serde(default = "default_country")]
    pub country: String,
}

fn default_country() -> String {
    "PL".to_string()
}

/// VAT rate as a percentage
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct VatRate(pub u8);

impl VatRate {
    /// The FA(3) `StawkaPodatku` code. 23% maps to the standard rate.
    pub fn as_fraction(self) -> Decimal {
        Decimal::from(self.0) / Decimal::from(100)
    }
}

/// A single invoice line item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineItem {
    /// Description, e.g. "Konsultacje informatyczne we wrześniu 2026 ...".
    pub description: String,
    /// Net unit price in the invoice currency.
    pub unit_net: Decimal,
    /// Quantity.
    pub quantity: Decimal,
    /// Unit of measure, e.g. "kpl.".
    pub measure: String,
    pub vat_rate: VatRate,
}

impl LineItem {
    /// Net value = unit_net * quantity.
    pub fn net_value(&self) -> Decimal {
        self.unit_net * self.quantity
    }

    /// VAT amount on this line, rounded to 2 decimals (grosze).
    pub fn vat_amount(&self) -> Decimal {
        (self.net_value() * self.vat_rate.as_fraction()).round_dp(2)
    }

    /// Gross value = net + VAT.
    pub fn gross_value(&self) -> Decimal {
        self.net_value() + self.vat_amount()
    }
}

/// Payment details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    /// Payment form. Your invoices use "Przelew" (bank transfer).
    #[serde(default = "default_payment_form")]
    pub form: String,
    /// IBAN / bank account number (spaces allowed in config, stripped on output).
    pub account: String,
    /// Payment due date.
    pub due_date: Date,
}

fn default_payment_form() -> String {
    "Przelew".to_string()
}

/// A complete invoice ready to be rendered to FA(3) and submitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    /// Invoice number, e.g. "1/09/2026".
    pub number: String,
    /// Issue date (data wystawienia).
    pub issue_date: Date,
    /// Date the service was completed (data dokonania/zakończenia usługi).
    pub sale_date: Date,
    /// Optional place of issue (miejsce wystawienia).
    #[serde(default)]
    pub issue_place: Option<String>,
    /// ISO currency code, e.g. "PLN".
    #[serde(default = "default_currency")]
    pub currency: String,
    pub seller: Party,
    pub buyer: Party,
    pub items: Vec<LineItem>,
    pub payment: Payment,
}

fn default_currency() -> String {
    "PLN".to_string()
}

impl Invoice {
    /// Total net across all items.
    pub fn total_net(&self) -> Decimal {
        self.items.iter().map(|i| i.net_value()).sum()
    }

    /// Total VAT across all items.
    pub fn total_vat(&self) -> Decimal {
        self.items.iter().map(|i| i.vat_amount()).sum()
    }

    /// Total gross (kwota należności ogółem).
    pub fn total_gross(&self) -> Decimal {
        self.total_net() + self.total_vat()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn nip(s: &str) -> Result<Nip, NipError> {
        Nip::try_from(s.to_string())
    }

    #[test]
    fn nip_accepts_valid() {
        assert!(nip("1234567883").is_ok());
        assert!(nip("9876543210").is_ok());
    }

    #[test]
    fn nip_rejects_bad_checksum() {
        // Remainder 10: never valid.
        assert_eq!(nip("1234567890"), Err(NipError::Checksum("1234567890".into())));
        // Last digit off by one.
        assert_eq!(nip("1234567884"), Err(NipError::Checksum("1234567884".into())));
    }

    #[test]
    fn nip_rejects_xsd_pattern() {
        // Both have a valid checksum, but the schema forbids them.
        assert_eq!(nip("0987654327"), Err(NipError::Pattern("0987654327".into())));
        assert_eq!(nip("1004567891"), Err(NipError::Pattern("1004567891".into())));
    }

    #[test]
    fn nip_rejects_bad_format() {
        for bad in ["123456788", "12345678833", "123-456-78-83", "12345678a3", ""] {
            assert_eq!(nip(bad), Err(NipError::Format(bad.into())), "input {bad:?}");
        }
    }
}

//! What the user chose to hide.

use crate::category::Category;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_PATTERN_LEN: usize = 256;
pub const MAX_CUSTOM_RULES: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomPattern {
    pub name: String,
    pub pattern: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub categories: BTreeSet<Category>,
    /// ISO 3166 regions used to interpret phone numbers without a `+` prefix.
    pub phone_regions: Vec<String>,
    pub custom_patterns: Vec<CustomPattern>,
    /// Literal words to hide. May themselves be private, so they are left out
    /// of exported profiles unless the user asks for them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_terms: Vec<String>,
}

impl std::fmt::Debug for Profile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Profile")
            .field("name", &self.name)
            .field("categories", &self.categories)
            .field(
                "custom_terms",
                &format_args!("[{} hidden]", self.custom_terms.len()),
            )
            .finish_non_exhaustive()
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self::everything()
    }
}

impl Profile {
    fn with(name: &str, categories: &[Category]) -> Self {
        Self {
            name: name.into(),
            categories: categories.iter().copied().collect(),
            phone_regions: vec!["US".into(), "GB".into(), "TR".into(), "DE".into()],
            custom_patterns: Vec::new(),
            custom_terms: Vec::new(),
        }
    }

    pub fn everything() -> Self {
        Self::with("everything", &Category::ALL)
    }

    pub fn developer() -> Self {
        use Category::*;
        Self::with(
            "developer",
            &[
                ApiKey,
                Password,
                RandomString,
                Email,
                IpAddress,
                Hostname,
                UserPath,
                Custom,
            ],
        )
    }

    pub fn personal() -> Self {
        use Category::*;
        Self::with("personal", &[Password, Email, Phone, Card, Iban, Custom])
    }

    pub fn support() -> Self {
        use Category::*;
        Self::with(
            "support",
            &[
                ApiKey, Password, Email, Phone, Card, IpAddress, Hostname, Custom,
            ],
        )
    }

    pub fn preset(name: &str) -> Option<Self> {
        Some(match name {
            "everything" => Self::everything(),
            "developer" => Self::developer(),
            "personal" => Self::personal(),
            "support" => Self::support(),
            _ => return None,
        })
    }

    /// A copy that is safe to share: literal terms are removed.
    pub fn for_export(&self) -> Self {
        Self {
            custom_terms: Vec::new(),
            ..self.clone()
        }
    }
}

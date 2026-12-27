use serde::{Deserialize, Serialize};

/// What a detector looks for. The order is the display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    ApiKey,
    Password,
    RandomString,
    Email,
    Phone,
    Card,
    Iban,
    IpAddress,
    Hostname,
    UserPath,
    Custom,
}

impl Category {
    pub const ALL: [Category; 11] = [
        Category::ApiKey,
        Category::Password,
        Category::RandomString,
        Category::Email,
        Category::Phone,
        Category::Card,
        Category::Iban,
        Category::IpAddress,
        Category::Hostname,
        Category::UserPath,
        Category::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Category::ApiKey => "api_key",
            Category::Password => "password",
            Category::RandomString => "random_string",
            Category::Email => "email",
            Category::Phone => "phone",
            Category::Card => "card",
            Category::Iban => "iban",
            Category::IpAddress => "ip_address",
            Category::Hostname => "hostname",
            Category::UserPath => "user_path",
            Category::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }

    /// Text burned on the mask. A-Z only, see `raster::glyph`.
    pub fn mask_label(self) -> &'static str {
        match self {
            Category::ApiKey => "API KEY",
            Category::Password => "SECRET",
            Category::RandomString => "TOKEN",
            Category::Email => "EMAIL",
            Category::Phone => "PHONE",
            Category::Card => "CARD",
            Category::Iban => "IBAN",
            Category::IpAddress => "IP",
            Category::Hostname => "HOST",
            Category::UserPath => "USER",
            Category::Custom => "CUSTOM",
        }
    }
}

//! The access key ID a Location signs as, and the secret access key the
//! secret it names holds (ADR-0019, amendment 2026-10-29; ADR-0015,
//! amendment 2026-11-25): declared and held once for every AWS technology.
//! The secret is a `password` secret, kept in the Administration Database
//! and read at each request (`transport::presenting::presented`), since
//! Signature Version 4 signs every request.
//!
//! [`ACCESS_KEY_ID`] is the declaration, built with the `declaration`
//! feature alone; `configured` and `signing_as` are code, behind the
//! default feature. aws-s3, aws-sns, aws-sqs and aws-kinesis each read the
//! setting themselves until 2026-12-09.

#[cfg(feature = "default")]
use transport::Presenting;
#[cfg(feature = "default")]
use transport::error::Result;
#[cfg(feature = "default")]
use xcore::settings::Read;
use xcore::settings::{Applies, Kind, Presence, Setting};

/// The setting a Location names the access key ID it signs as by, among
/// each AWS technology's `Configured::SETTINGS`.
pub const ACCESS_KEY_ID: Setting = Setting {
    name: "access_key_id",
    kind: Kind::Text,
    presence: Presence::Optional,
    meaning: "The access key ID requests are signed as, with the secret access key the \
              Location's secret holds: AKIAIOSFODNN7EXAMPLE.",
    applies: Applies::Both,
};

/// The access key ID a Location's `settings` sign as, empty where they
/// name none: [`signing_as`] then refuses a secret handed to it.
#[cfg(feature = "default")]
#[must_use]
pub fn configured(settings: &Read) -> String {
    settings
        .optional_text(ACCESS_KEY_ID.name)
        .unwrap_or_default()
        .to_string()
}

/// `presenting`, the secret a Location names, kept where `access_key` is
/// the access key ID it signs as: Signature Version 4 names the access key
/// ID beside every signature, so a Location naming a secret and no
/// `access_key_id` is refused as the node starts
/// (`transport::presenting::without_holder`), as MQTT refuses a password
/// with no user name.
///
/// # Errors
/// Permanent, in words, where `access_key` is empty.
#[cfg(feature = "default")]
pub fn signing_as(access_key: &str, presenting: Presenting) -> Result<Presenting> {
    if access_key.is_empty() {
        return Err(transport::presenting::without_holder(
            presenting.first(),
            "the secret access key of the access key ID",
            ACCESS_KEY_ID.name,
        ));
    }
    Ok(presenting)
}

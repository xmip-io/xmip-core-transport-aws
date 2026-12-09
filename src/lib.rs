#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    warn(
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing,
        reason = "reads bytes a Party sent: a length or offset that does not fit is refused, \
                  never a panic; a test indexes what it checked, and its panic is its failure"
    )
)]

//! What every AWS technology speaks over HTTP. Not a transport of its own:
//! aws-s3, aws-sqs, aws-sns and aws-kinesis ride on it, and on the http
//! technology beneath it.
//!
//! ```text
//! signing.rs     what Signature Version 4 asks of a request, and the scope
//!                it is signed under: the signing itself the mechanism's
//!                module's, a Location presenting and a far end admitting
//!                through the capability's traits
//! access_key.rs  the access key ID a Location signs as, and its secret
//! client.rs      one endpoint as a technology's client speaks to it, each
//!                request signed
//! query.rs       the Query API, for aws-sqs and aws-sns
//! json.rs        the JSON 1.1 protocol, for aws-kinesis
//! fixture.rs     a request signed as the tests' stand-in signs it, with
//!                the `test-support` feature
//! ```
//!
//! The signer and the Query API lived in the http technology from
//! 2026-09-14, when aws-sqs was found importing aws-s3 and aws-sns importing
//! aws-sqs, and JSON 1.1 in aws-kinesis. The owner ruled on 2026-09-22 that
//! what one vendor speaks leaves HTTP for a crate of that vendor's: http
//! keeps HTTP, and a technology riding on AWS depends on this crate, never
//! on a sibling (ADR-0044). The signer left on 2026-12-04 for its
//! mechanism's module, xmip-core-authenticate-aws-sigv4 (ADR-0068).
//!
//! Built with its `declaration` feature alone, the crate is the setting
//! every AWS technology declares, `access_key::ACCESS_KEY_ID`: the transport
//! guide's "The declaration",
//! `module/core/capability/transport/doc/adding-a-transport.md`.

#[cfg(feature = "declaration")]
pub mod access_key;
#[cfg(feature = "default")]
pub mod client;
#[cfg(feature = "test-support")]
pub mod fixture;
#[cfg(feature = "default")]
pub mod json;
#[cfg(feature = "default")]
pub mod query;
#[cfg(feature = "default")]
pub mod signing;

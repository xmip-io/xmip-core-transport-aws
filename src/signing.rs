//! What an AWS technology carries for Signature Version 4, which signs and
//! checks nothing here: the mechanism is its module's,
//! xmip-core-authenticate-aws-sigv4, reached through the presenting and
//! admitting traits (`http::signed`; ADR-0068, amendment 2026-12-04; the
//! owner, 2026-12-04: *Each authentication should be in its module aka
//! repo*).
//!
//! A technology writes what AWS's protocol asks of a request before it is
//! signed — `x-amz-date`, and `x-amz-content-sha256` where the service asks
//! for the payload's hash, S3 alone, which a technology says by building
//! its signer [`Signer::hashing_payload_in_header`], never by the
//! service's name — and names the scope the signature is made under, its
//! region and service. A far end hands a request it took to its admission
//! under the same scope ([`admitted`]).
//!
//! Until 2026-12-04 the signer and its check were here, `sigv4`.

use codec::civil::CivilTime;
use codec::digest::{Sha256, sha256};
use codec::hex;
use http::signed;
use net::http::Request;
use transport::admit::Admit;
use transport::error::{Result, TransportError};
use transport::{Channel, Form, Frame, Outgoing};
use xcore::{Clock, SystemClock};

/// The `Authorization` scheme Signature Version 4 signs a request in.
pub const SCHEME: &str = "AWS4-HMAC-SHA256";

/// The form a Location's own secret goes out in: an access key's secret,
/// signing each request (`Configured::OWN`).
pub const OWN: &[Form] = &[Form::new(Frame::Authorization, SCHEME)];

/// Where an AWS technology presents an identity: in `Authorization`
/// (`Configured::FRAMES`).
pub const FRAMES: &[Frame] = &[Frame::Authorization];

/// The header the moment of signing travels in.
const DATE: &str = "x-amz-date";

/// The header a service that asks for it — S3 — takes the payload hash in.
const PAYLOAD: &str = "x-amz-content-sha256";

/// The scope a request for `service` in `region` is signed under, as the
/// challenge's first line carries it: `eu-north-1/s3`.
#[must_use]
pub fn scope(region: &str, service: &str) -> String {
    format!("{region}/{service}")
}

/// A Location's requests to one service in one region, each signed by the
/// identity it presents as it goes.
#[derive(Clone, Debug)]
pub struct Signer {
    signed: signed::Signer,
    scope: String,
    payload_header: bool,
}

impl Signer {
    /// Signing for `service` — `s3`, `sqs`, `sns`, `kinesis` — in `region`
    /// by `signer`.
    #[must_use]
    pub fn new(service: &str, region: &str, signer: signed::Signer) -> Self {
        Self {
            signed: signer,
            scope: scope(region, service),
            payload_header: false,
        }
    }

    /// Carry the payload hash in `x-amz-content-sha256`, as S3 asks.
    #[must_use]
    pub const fn hashing_payload_in_header(mut self) -> Self {
        self.payload_header = true;
        self
    }

    /// `request`, its body held on it, dated now and signed. Every header
    /// already on it is signed, so `Host` goes on first.
    ///
    /// # Errors
    ///
    /// What the identity's presenter refuses (`http::signed::Signer::sign`),
    /// or a body longer than a `u64` counts, which no target holds.
    pub fn sign(&self, request: Request) -> Result<Request> {
        let payload = hex::encode(&sha256(&request.body));
        let Ok(length) = u64::try_from(request.body.len()) else {
            return Err(TransportError::permanent(
                "a body is longer than a u64 counts",
            ));
        };
        self.sign_hashed(request, &payload, length)
    }

    /// `request`'s head, dated now and signed, its body `length` bytes
    /// written after it as it is read, `payload` their hex SHA-256: a
    /// Message hashed by one read of it ([`payload_hash`]) and sent by
    /// another, so nothing of it is held to sign it (open problem 38,
    /// 2026-12-02).
    ///
    /// # Errors
    ///
    /// What the identity's presenter refuses (`http::signed::Signer::sign`).
    pub fn sign_hashed(&self, request: Request, payload: &str, length: u64) -> Result<Request> {
        let mut request = request.header(DATE, &now());
        if self.payload_header {
            request = request.header(PAYLOAD, payload);
        }
        self.signed.sign(&self.scope, request, length)
    }
}

/// The access key ID `admit` admits `request` as, signed for `service` in
/// `region`: what an AWS far end serves a request on.
///
/// # Errors
///
/// In the words the mechanism or the gates refused it in
/// (`http::signed::admitted`).
pub fn admitted(
    admit: &dyn Admit,
    service: &str,
    region: &str,
    request: &Request,
) -> Result<String> {
    signed::admitted(admit, &scope(region, service), request, Channel::clear())
}

/// Why a far end refuses `request`, signed for `service` in `region`, where
/// it is handed `admit` and that refuses it ([`admitted`]); `None` where it
/// admits it, or where the far end is handed nothing to admit through and
/// takes every request, as an open bucket, queue, topic or stream does.
#[must_use]
pub fn not_admitted(
    admit: Option<&dyn Admit>,
    service: &str,
    region: &str,
    request: &Request,
) -> Option<TransportError> {
    admit.and_then(|admit| admitted(admit, service, region, request).err())
}

/// The payload hash Signature Version 4 signs, of `outgoing`, read from its
/// start a piece at a time and never held: the first of the two reads of a
/// Message a send that signs its payload makes, the second sending it
/// ([`Signer::sign_hashed`]; open problem 38, 2026-12-02).
///
/// # Errors
///
/// Where the Message could not be read, or is not of its length.
pub fn payload_hash(outgoing: &Outgoing<'_>) -> Result<String> {
    let mut hashing = Sha256::new();
    outgoing.write_to(&mut hashing)?;
    Ok(hex::encode(&hashing.finish()))
}

/// The moment now, as `x-amz-date` writes it, ISO 8601's basic format:
/// `20260908T120000Z`. Its calendar and its form are codec's
/// (`codec::civil`), its clock xmip-core's (`xcore::Clock`).
#[must_use]
pub fn now() -> String {
    CivilTime::from_unix(SystemClock.unix_seconds()).basic()
}

#[cfg(test)]
mod tests {
    use std::assert_matches;
    use std::sync::Arc;

    use super::*;
    use net::Endpoint;
    use transport::secured::Kept;
    use xcore::SecretKind;

    fn signer(kept: &Arc<Kept>) -> signed::Signer {
        let endpoint = Endpoint::parse("http://s3.local").expect("an endpoint");
        let presenting = kept.presenting_in("partner-x.s3", OWN);
        signed::Signer::new(Some(presenting), "AKID", &endpoint, "aws-s3")
    }

    #[test]
    fn a_request_is_dated_hashed_where_asked_and_signed_under_its_region_and_service() {
        let kept = Arc::new(Kept::default());
        kept.set("partner-x.s3", SecretKind::Password, "drawn-secret");
        let request = Request::new("PUT", "/probe/in.edi")
            .header(codec::header::HOST, "s3.local")
            .body(b"UNA");
        let s3 = Signer::new("s3", "eu-north-1", signer(&kept)).hashing_payload_in_header();
        let signed = s3.sign(request.clone()).expect("signed");
        let date = signed.header_value(DATE).expect("dated");
        assert!(date.len() == 16 && date.ends_with('Z'), "{date}");
        assert_eq!(
            signed.header_value(PAYLOAD),
            Some(hex::encode(&sha256(b"UNA")).as_str())
        );
        assert_eq!(
            signed.header_value(codec::header::AUTHORIZATION),
            Some("AWS4-HMAC-SHA256 drawn-secret"),
            "the stand-in's word, put where the presenter's goes"
        );
        let sqs = Signer::new("sqs", "eu-north-1", signer(&kept));
        assert_eq!(
            sqs.sign(request).expect("signed").header_value(PAYLOAD),
            None
        );
        assert_eq!(scope("eu-north-1", "s3"), "eu-north-1/s3");
        let unsigned = Request::new("GET", "/probe");
        assert_matches!(
            not_admitted(None, "s3", "eu-north-1", &unsigned),
            None,
            "a far end handed nothing to admit through takes every request"
        );
    }

    #[test]
    fn a_streamed_payload_is_hashed_as_it_is_read() {
        let held = Outgoing::held(b"UNA");
        assert_eq!(
            payload_hash(&held).expect("hashed"),
            hex::encode(&sha256(b"UNA"))
        );
    }
}

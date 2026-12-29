//! What the AWS technologies' tests sign a request with by hand: the
//! capability's stand-in mechanism's words (`transport::stand_in`;
//! ADR-0068), which `http::fixture::admitting` admits. Never a production
//! build: the `test-support` feature, taken as a dev-dependency.
//!
//! aws-s3, aws-sns, aws-sqs and aws-kinesis each wrote this helper in
//! their session's tests until 2026-12-09.

use net::http::Request;

use crate::signing::SCHEME;

/// `request` to `service` — `s3`, `sns`, `sqs`, `kinesis` — at
/// `<service>.local`, signed as the stand-in mechanism signs by `secret`.
#[must_use]
pub fn signed_by(request: Request, service: &str, secret: &str) -> Request {
    request
        .header(codec::header::HOST, &format!("{service}.local"))
        .header(codec::header::AUTHORIZATION, &format!("{SCHEME} {secret}"))
}

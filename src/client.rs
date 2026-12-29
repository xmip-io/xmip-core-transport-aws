//! One AWS endpoint as a technology's client speaks to it: where it is, the
//! signer every request to it goes through, how long an endpoint that stops
//! answering is waited for, and the connections kept to it.
//!
//! aws-s3, aws-sns and aws-kinesis each carried this shell until
//! 2026-12-09; each technology's client now holds one and says only what
//! its service asks and answers. aws-sqs signs for the queue URL each
//! request goes to, so it forms its request against that URL instead.

use std::fmt;
use std::time::Duration;

use http::endpoint::{Connections, Offer};
use net::Endpoint;
use net::http::{Request, Response};
use transport::error::Result;
use transport::{Outgoing, Presenting};

use crate::signing::Signer;

/// One AWS endpoint, each request to it signed.
pub struct Client {
    endpoint: Endpoint,
    signer: Signer,
    timeout: Option<Duration>,
    /// The connections kept to the service, shared with the transport that
    /// made this client.
    connections: Connections,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("endpoint", &self.endpoint)
            .field("signer", &self.signer)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Speak to `service` — `s3`, `sns`, `kinesis` — at `endpoint`,
    /// `http://host:port` or `https://host:port`, in `region`, each request
    /// signed for `technology` by the identity `presenting` holds, for
    /// `access_key` where it is the Location's own secret; unsigned where
    /// none is handed.
    ///
    /// # Errors
    /// Where `endpoint` is not an HTTP URL.
    pub fn new(
        endpoint: &str,
        service: &str,
        region: &str,
        access_key: &str,
        presenting: Option<Presenting>,
        technology: &'static str,
    ) -> Result<Self> {
        let endpoint = Endpoint::parse(endpoint)?;
        let signer = http::signed::Signer::new(presenting, access_key, &endpoint, technology);
        Ok(Self {
            signer: Signer::new(service, region, signer),
            endpoint,
            timeout: None,
            connections: Connections::new(),
        })
    }

    /// Carry each payload's hash in `x-amz-content-sha256`, as S3 asks
    /// ([`Signer::hashing_payload_in_header`]).
    #[must_use]
    pub fn hashing_payload_in_header(mut self) -> Self {
        self.signer = self.signer.hashing_payload_in_header();
        self
    }

    /// Give up on an endpoint that stops answering after `timeout`; wait
    /// as long as the connection does where it is `None`.
    #[must_use]
    pub const fn timing_out_after(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = timeout;
        self
    }

    /// Keep connections among `connections`, which the transport holds
    /// across every client it makes.
    #[must_use]
    pub fn sharing(mut self, connections: Connections) -> Self {
        self.connections = connections;
        self
    }

    /// Where the service is.
    #[must_use]
    pub const fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// What the endpoint answered `request`, its `Host` set and signed with
    /// the body it holds, the answer's status not yet judged: each service
    /// judges its own.
    ///
    /// # Errors
    /// What the identity's presenter refused, or where the endpoint could
    /// not be reached.
    pub fn exchange(&self, request: Request) -> Result<Response> {
        let signed = self.signer.sign(self.hosted(request))?;
        self.connections
            .exchange(&self.endpoint, self.timeout, Offer::Http11, &signed)
    }

    /// What the endpoint answered `request`'s head, its `Host` set and
    /// signed for `payload`, the hex SHA-256 of `body`, which is written
    /// after the head as it is read: a Message hashed by one read of it and
    /// sent by another, never held (open problem 38, 2026-12-02).
    ///
    /// # Errors
    /// What the identity's presenter refused, where the endpoint could not
    /// be reached, or where `body` could not be read.
    pub fn exchange_from(
        &self,
        request: Request,
        payload: &str,
        body: &Outgoing<'_>,
    ) -> Result<Response> {
        let signed = self
            .signer
            .sign_hashed(self.hosted(request), payload, body.length())?;
        self.connections
            .exchange_from(&self.endpoint, self.timeout, Offer::Http11, &signed, body)
    }

    /// What `endpoint` answered `request` as it is, unsigned, over the
    /// connections and the timeout this client keeps: a call the service
    /// hands a URL for, as SNS hands a subscription's confirmation.
    ///
    /// # Errors
    /// Where the endpoint could not be reached.
    pub fn fetch(&self, endpoint: &Endpoint, request: &Request) -> Result<Response> {
        self.connections
            .exchange(endpoint, self.timeout, Offer::Http11, request)
    }

    /// `request` with the endpoint's authority in `Host`, put on before it
    /// is signed so the signature covers it.
    fn hosted(&self, request: Request) -> Request {
        request.header(codec::header::HOST, &self.endpoint.authority())
    }
}

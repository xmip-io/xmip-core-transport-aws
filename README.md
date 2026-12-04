# xmip-core-transport-aws

What every AWS technology speaks over HTTP: what Signature Version 4 asks of a
request, the Query API
and the JSON 1.1 protocol, both sides of each. Not a transport of its own:
[aws-s3](https://github.com/IlleNilsson/xmip-core-transport-aws-s3),
[aws-sqs](https://github.com/IlleNilsson/xmip-core-transport-aws-sqs),
[aws-sns](https://github.com/IlleNilsson/xmip-core-transport-aws-sns) and
[aws-kinesis](https://github.com/IlleNilsson/xmip-core-transport-aws-kinesis)
ride on it, and it rides on
[xmip-core-transport-http](https://github.com/IlleNilsson/xmip-core-transport-http).
A technology of
[xmip-core-transport](https://github.com/IlleNilsson/xmip-core-transport).

| module | what |
| --- | --- |
| `signing` | what Signature Version 4 asks of a request — `x-amz-date`, and `x-amz-content-sha256` where a signer is built `hashing_payload_in_header`, as aws-s3 builds its own, never decided by the service's name — and the scope it is signed under; the signature is made and checked by [xmip-core-authenticate-aws-sigv4](https://github.com/IlleNilsson/xmip-core-authenticate-aws-sigv4), a Location presenting and a far end admitting through `http::signed` (ADR-0068, amendment 2026-12-04). Until 2026-12-04 it was `sigv4`, both sides here |
| `query` | the Query API, for aws-sqs and aws-sns |
| `json` | the JSON 1.1 protocol, for aws-kinesis; a `Service` names each one |

Created 2026-09-24 on the owner's ruling of 2026-09-22: what one vendor speaks
leaves the http technology for a crate of that vendor's. The signer and the
Query API lived in http from 2026-09-14, and JSON 1.1 in aws-kinesis
(ADR-0044, amendment 2026-09-24).

The Query API's form body is written and read by `codec::percent::encode_pairs` and `decode_pairs`, one reading with HTTP's query; until 2026-09-28 this crate wrote and decoded the form again.

## The declaration

The setting every AWS technology declares, `access_key_id`, is a `const` here, `access_key::ACCESS_KEY_ID` (ADR-0064, amendment 2026-11-26). Built with its `declaration` feature alone (`--no-default-features --features declaration`), the crate is that and nothing more: `access_key::signing_as`, the signer, the protocols and every crate they are built on — the http technology, and with it TLS — are behind the default feature. A technology's own declaration takes it so, aws-s3's, aws-kinesis', aws-sns' and aws-sqs' since 2026-11-26, and the library the surfaces load carries it through the gathering crate xmip-core-declaration (open problem 48). `test/Declaration.Test.ps1` in the estate holds that the declaration builds nothing the transport capability does not.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`IlleNilsson/.github@v1`.

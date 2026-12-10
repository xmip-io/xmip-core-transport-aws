# xmip-core-transport-aws

What every AWS (Amazon Web Services) technology speaks over HTTP: what Signature Version 4 asks of a request, the Query API and the JSON 1.1 protocol, both sides of each. Not a transport of its own:
[aws-s3](https://github.com/xmip-io/xmip-core-transport-aws-s3),
[aws-sqs](https://github.com/xmip-io/xmip-core-transport-aws-sqs),
[aws-sns](https://github.com/xmip-io/xmip-core-transport-aws-sns) and
[aws-kinesis](https://github.com/xmip-io/xmip-core-transport-aws-kinesis)
ride on it, and it rides on
[xmip-core-transport-http](https://github.com/xmip-io/xmip-core-transport-http).
What one vendor speaks lives in a crate of that vendor's, never in http and never in a sibling (ADR-0044, amendment 2026-09-24).
A technology of
[xmip-core-transport](https://github.com/xmip-io/xmip-core-transport).

| module | what |
| --- | --- |
| `signing` | what Signature Version 4 asks of a request before it is signed: `x-amz-date`, and `x-amz-content-sha256` where a signer is built `hashing_payload_in_header`, as aws-s3 builds its own, never decided by the service's name; the scope it is signed under, its region and service; the payload hash of a Message read once to hash it and once to send it (`payload_hash`); where the identity goes out, `signing::FRAMES` and `signing::OWN`, an `Authorization` header in the `AWS4-HMAC-SHA256` scheme; and a far end's check, `signing::not_admitted`, which every technology's `Session` asks before it answers |
| `access_key` | the `access_key_id` setting every AWS technology declares, and `signing_as`, which refuses a Location naming a secret and no access key ID as the node starts |
| `query` | the Query API, for aws-sqs and aws-sns: a form body written and read by `codec::percent::encode_pairs` and `decode_form_pairs`, answered in flat XML; and `query::code`, the `<Code>` an XML error answer names, which aws-s3 judges its answers by too |
| `json` | the JSON 1.1 protocol, for aws-kinesis; a `Service` names each one |

## Signing

This crate signs and checks nothing. The signature is made and checked by its mechanism's module, [xmip-core-authenticate-aws-sigv4](https://github.com/xmip-io/xmip-core-authenticate-aws-sigv4), which the service links with each AWS technology: a Location presents through `http::signed::Signer`, and a far end admits a request it took through `signing::admitted`, over `http::signed::admitted` (ADR-0068, amendment 2026-12-04; the owner, 2026-12-04: *Each authentication should be in its module aka repo*).

What every AWS technology's Location signs with is the same. The identity is the Location's own `secret`, a secret access key (`signing::OWN`) signing as its `access_key_id`, or a Party's (ADR-0019 clause 3); a Location naming a secret and no `access_key_id` is refused as the node starts (`access_key::signing_as`), and one handed no identity sends unsigned, as an anonymous client does. The secret is read at each request, so one set or replaced is signed with from the next request on, without a restart (ADR-0019, amendment 2026-10-29; ADR-0015, amendment 2026-11-25). Each technology's far end, its `Session`, admits a request through the admission it is handed and takes every request where it is handed none; its tests sign and admit by the capability's stand-in (`http::fixture::admitting`), and Signature Version 4 itself is tested in its module. Each technology's README says which requests its Locations sign and under which scope.

## The declaration

The setting every AWS technology declares, `access_key_id`, is a `const` here, `access_key::ACCESS_KEY_ID` (ADR-0064, amendment 2026-11-26), which aws-s3's, aws-sqs', aws-sns' and aws-kinesis' declarations take. Built with its `declaration` feature alone, the crate is that and nothing more, as the capability's guide says: [The declaration](https://github.com/xmip-io/xmip-core-transport/blob/main/doc/adding-a-transport.md#the-declaration).

| setting | side | default | what it sets |
| --- | --- | --- | --- |
| `access_key_id` | both | optional | the access key ID requests are signed as |

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.

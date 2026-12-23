# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## sha2-rattle, subtle-rattle, openssl-rattle and scrypt-rattle

By the same author, under the GNU General Public License, version 3. These packages are copied without a change:

| Files here | Copied from |
|:--|:--|
| `sha2/`, `sha256/`, `sha512/` | [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle), commit `e30a266`: the interface of the crate `sha2` over the proved SHA-256 and SHA-512 of openssl-rattle's `crypto/sha256` and `crypto/sha512` (commit `00ddabe`) |
| `subtle/` | [subtle-rattle](https://github.com/jiayaoqijia/subtle-rattle), commit `b371d9f`: `Choice` and `ConstantTimeEq`, used to compare tags |

These files are adapted, and keep the copyright line of their source:

| Files here | Follow |
|:--|:--|
| `hmac/specs/Fips.antt`, `hmac/src/pads.rt`, `hmac/proofs/Pads.antt`, `hmac/proofs/Invariants.antt` | openssl-rattle's [`crypto/hmac_sha2`](https://github.com/jiayaoqijia/openssl-rattle/tree/00ddabe19060a1f93ac50181524127a73b81368f/crypto/hmac_sha2) (commit `00ddabe`): the definition of HMAC after FIPS 198-1, filling the key and the pads, and their lemmas |
| `pbkdf2/specs`, `pbkdf2/lemmas`, `pbkdf2/src/lib.rt`, `pbkdf2/proofs` | [scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle)'s `pbkdf2` (commit `dae58aa`): the definition of PBKDF2 after RFC 8018, for HMAC-SHA-256 there and for any pseudorandom function here, the code, the lemmas and the proofs |
| `tests/vector_test/src/bytes.rs`, `tests/vector_test/src/main.rs`, `tests/oracle/src/main.rs`, `bench/src/times.rs` | sha2-rattle and [sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle) |

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The code of
`sha256/src/lib.rt`, `sha512/src/lib.rt` and `hmac/src/pads.rt` is a modified port of OpenSSL's `crypto/sha` and
`crypto/hmac/hmac.c`, and says so at its top.

## The Rust crates `hmac`, `pbkdf2`, `digest` and `sha2`

By the RustCrypto developers, under the MIT or Apache-2.0 license, as you choose. The texts are in
[`licenses/hmac`](licenses/hmac), [`licenses/pbkdf2`](licenses/pbkdf2) and [`licenses/sha2`](licenses/sha2).

| Files | Follow |
|:--|:--|
| `hmac/src/mac.rt` | The names and signatures of the trait `Mac`, `CtOutput`, `MacError` and `InvalidLength` in `digest` 0.11.3 |
| `hmac/src/hmacs.rt` | `Hmac<D>` and the checks of `verify_slice` and `verify_truncated_left` in `hmac` 0.13.0 and `digest` 0.11.3 |
| `pbkdf2/src/lib.rt` | `pbkdf2_hmac` and `pbkdf2_hmac_array` in `pbkdf2` 0.13.0 |
| `tests/vector_test/src/published.rs` | The tags of `hmac`'s `tests/data` (RFC 4231 and Wycheproof), read out of its blobby files, and the keys of `pbkdf2`'s `tests/pbkdf2.rs` |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them. No copy of them is in this
repository.

## The Rust crate `subtle`

By Isis Agora Lovecruft and Henry de Valence, under the [3-clause BSD license](licenses/subtle/LICENSE), which still
holds for what `subtle/` takes from it.

## Test vectors

`tests/vector_test/src/published.rs` has the examples of [RFC 4231](https://www.rfc-editor.org/rfc/rfc4231) and of
section 11 of [RFC 7914](https://www.rfc-editor.org/rfc/rfc7914), and tests of
[Wycheproof](https://github.com/C2SP/wycheproof), under the Apache License 2.0, as the Rust crate has them.

## Standards

The definitions were written from [RFC 2104](https://www.rfc-editor.org/rfc/rfc2104),
[FIPS 198-1](https://csrc.nist.gov/pubs/fips/198-1/final), [RFC 8018](https://www.rfc-editor.org/rfc/rfc8018) and
[FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final).

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

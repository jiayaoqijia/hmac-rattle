// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crates, so both programs make the same calls. `crate::api` names the types and functions: those of `hmac`,
// `pbkdf2` and `sha2` here, and of the Rust crates there.

use crate::api::*;
use crate::bytes;

/// The hash functions, in the order of their numbers in the test file
pub const COUNT: u64 = 6;

/// The length of the key of a line: all from 0 to 299, which covers keys shorter than a block, of one block, and longer
/// ones that are hashed first.
pub fn key_length(seed: u64) -> usize {
    ((seed >> 16) % 300) as usize
}

pub fn outputs(kind: u8, hash: u64, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    let key = bytes::bytes((pattern + 2) % 5, seed ^ 0x6a09e667f3bcc908, key_length(seed));
    let cuts = bytes::cuts(seed, len);
    match hash {
        0 => cases224(kind, &key, &data, &cuts, seed),
        1 => cases256(kind, &key, &data, &cuts, seed),
        2 => cases384(kind, &key, &data, &cuts, seed),
        3 => cases512(kind, &key, &data, &cuts, seed),
        4 => cases512_224(kind, &key, &data, &cuts, seed),
        _ => cases512_256(kind, &key, &data, &cuts, seed),
    }
}

/// The tag of `data`, at once.
macro_rules! tag {
    ($hash:ident, $key:expr, $data:expr) => {{
        let mut mac = Hmac::<$hash>::new_from_slice($key).unwrap();
        mac.update($data);
        mac.finalize().into_bytes()
    }};
}

/// For one hash function, the kinds of line:
///
/// - `w`: the tag of a text at once, with `chain_update`, and the size
/// - `p`: the text in pieces, with copies of the MAC that go on in another way
/// - `v`: what `verify_slice` and `verify_truncated_left` say of the right tag, of tags with one bit changed, and of
///   tags that are too short or too long
/// - `k`: keys of PBKDF2 with HMAC: the text is the password, the key of the line is the salt, and the seed chooses
///   the count of rounds (0 to 40) and the length of the derived key (0 to 300), and one key of 40 bytes as an array
macro_rules! cases {
    ($name:ident, $hash:ident) => {
        fn $name(kind: u8, key: &[u8], data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
            let mut out: Vec<u8> = Vec::new();
            if kind == b'w' {
                out.extend_from_slice(&tag!($hash, key, data)[..]);
                let chained = Hmac::<$hash>::new_from_slice(key).unwrap().chain_update(data);
                out.extend_from_slice(&chained.finalize().into_bytes()[..]);
                out.push(Hmac::<$hash>::output_size() as u8);
            } else if kind == b'p' {
                let mut mac = Hmac::<$hash>::new_from_slice(key).unwrap();
                let mut from = 0;
                for (i, &to) in cuts.iter().enumerate() {
                    mac.update(&data[from..to]);
                    from = to;
                    if (seed >> i) % 3 == 0 {
                        let mut other = mac.clone();
                        other.update(&data[..to / 2]);
                        out.extend_from_slice(&other.chain_update(b"another ending").finalize().into_bytes()[..]);
                    }
                }
                out.extend_from_slice(&mac.finalize().into_bytes()[..]);
            } else if kind == b'k' {
                let rounds = (seed >> 32) as u32 % 41;
                let mut derived = vec![0u8; ((seed >> 40) % 301) as usize];
                pbkdf2_hmac::<$hash>(data, key, rounds, &mut derived);
                out.extend_from_slice(&derived);
                out.extend_from_slice(&pbkdf2_hmac_array::<$hash, 40>(data, key, rounds));
            } else {
                let right = tag!($hash, key, data);
                let size = right.len();
                let start = Hmac::<$hash>::new_from_slice(key).unwrap().chain_update(data);
                let mut tags: Vec<Vec<u8>> = Vec::new();
                tags.push(right[..].to_vec());
                let mut changed = right[..].to_vec();
                changed[(seed % size as u64) as usize] ^= 1 << ((seed >> 8) % 8);
                tags.push(changed);
                let mut last = right[..].to_vec();
                last[size - 1] ^= 0x80;
                tags.push(last);
                tags.push(right[..size - 1].to_vec());
                let mut longer = right[..].to_vec();
                longer.push(0);
                tags.push(longer);
                tags.push(Vec::new());
                let cut = 1 + (seed >> 24) as usize % size;
                tags.push(right[..cut].to_vec());
                let mut wrong = right[..cut].to_vec();
                wrong[cut - 1] ^= 0x10;
                tags.push(wrong);
                tags.push(right[..1].to_vec());
                for tag in &tags {
                    out.push(start.clone().verify_slice(tag).is_ok() as u8);
                    out.push(start.clone().verify_truncated_left(tag).is_ok() as u8);
                }
            }
            out
        }
    };
}

cases!(cases224, Sha224);
cases!(cases256, Sha256);
cases!(cases384, Sha384);
cases!(cases512, Sha512);
cases!(cases512_224, Sha512_224);
cases!(cases512_256, Sha512_256);

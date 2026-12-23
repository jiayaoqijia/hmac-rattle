// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crates `hmac` 0.13.0, `pbkdf2` 0.13.0 and `sha2` 0.11.3 give.
//!
//! A line is `KIND HASH PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. HASH is the
//! number of the hash function in `cases.rs`. PATTERN, SEED and LENGTH name the text, the key and the pieces
//! (`bytes.rs`, `cases.rs`). The kinds are in `cases.rs`: `w` a whole text, `p` random pieces, `v` checks of tags,
//! `k` keys of PBKDF2.

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

/// The types that `cases.rs` uses: those of the Rust crates.
mod api {
    pub use hmac::digest::OutputSizeUser;
    pub use hmac::{Hmac, KeyInit, Mac};
    pub use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
    pub use sha2::{Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261224 };

    let mut lengths: Vec<usize> = (0..=400).collect();
    lengths.extend([65_535, 65_536, 65_537, 1 << 20]);
    for _ in 0..100 {
        lengths.push((400 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for hash in 0..cases::COUNT {
            for kind in [b'w', b'p', b'v', b'k'] {
                let pattern = random.next() % 5;
                let seed = random.next();
                write!(out, "{} {hash} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::outputs(kind, hash, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}

// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times HMAC and PBKDF2. This file also compiles against the Rust crates `hmac`, `pbkdf2` and `sha2`, with which it
// compares: see README.md. `crate::api` names the types.

use crate::api::*;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>10}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

macro_rules! tags {
    ($hash:ident, $data:ident) => {{
        println!("Hmac<{}>", stringify!($hash));
        time!("  new_from_slice, 32-byte key", 100_000, {
            black_box(Hmac::<$hash>::new_from_slice(black_box(&$data[..32])).unwrap());
        });
        time!("  new_from_slice, 200-byte key", 100_000, {
            black_box(Hmac::<$hash>::new_from_slice(black_box(&$data[..200])).unwrap());
        });
        let keyed = Hmac::<$hash>::new_from_slice(&$data[..32]).unwrap();
        for (name, len, rounds) in [
            ("  tag of 64 bytes", 64, 100_000),
            ("  tag of 1024 bytes", 1024, 10_000),
            ("  tag of 1048576 bytes", 1 << 20, 10),
        ] {
            time!(name, rounds, {
                black_box(keyed.clone().chain_update(black_box(&$data[..len])).finalize().into_bytes());
            });
        }
        let tag = keyed.clone().chain_update(&$data[..64]).finalize().into_bytes();
        time!("  verify_slice after 64 bytes", 100_000, {
            black_box(keyed.clone().chain_update(black_box(&$data[..64])).verify_slice(black_box(&tag[..])).is_ok());
        });
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);
    tags!(Sha256, data);
    tags!(Sha512, data);
    println!("PBKDF2");
    time!("  HMAC-SHA-256, 1000 rounds, 32 bytes", 100, {
        black_box(pbkdf2_hmac_array::<Sha256, 32>(black_box(b"password"), black_box(b"salt"), 1000));
    });
    time!("  HMAC-SHA-512, 1000 rounds, 64 bytes", 100, {
        black_box(pbkdf2_hmac_array::<Sha512, 64>(black_box(b"password"), black_box(b"salt"), 1000));
    });
}

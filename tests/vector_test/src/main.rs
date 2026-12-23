// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sha2-rattle Authors
// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Compares with published tags, and then with those of the file named on the command line, which tests/oracle wrote.
// Its first lines say how to read it.

mod bytes;
mod cases;
mod published;

/// The types that `cases.rs` and `published.rs` use: those of this repository.
mod api {
    pub use hmac::{Hmac, Mac};
    pub use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
    pub use sha2::{Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (wrong_tags, all) = published::check();
    println!("published tags: {} of {} right", all - wrong_tags, all);
    let (wrong_keys, all) = published::check_keys();
    println!("published keys of PBKDF2: {} of {} right", all - wrong_keys, all);
    let wrong = wrong_tags + wrong_keys;
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (hash, next) = number(&data, from + 2);
        let (pattern, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let outputs = cases::outputs(kind, hash, pattern, seed, len as usize);
        let mut at = next;
        let mut same = true;
        for byte in outputs {
            same = same && data[at] != b'\n' && digit(data[at]) * 16 + digit(data[at + 1]) == byte;
            if data[at] != b'\n' {
                at += 2;
            }
        }
        if same && data[at] == b'\n' {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        while data[at] != b'\n' {
            at += 1;
        }
        from = at + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 || wrong != 0 {
        std::process::exit(1);
    }
}

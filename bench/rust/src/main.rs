// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

/// The types that `times.rs` uses: those of the Rust crates.
mod api {
    pub use hmac::{Hmac, KeyInit, Mac};
    pub use pbkdf2::pbkdf2_hmac_array;
    pub use sha2::{Sha256, Sha512};
}

fn main() {
    times::all();
}

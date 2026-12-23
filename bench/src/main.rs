// Copyright 2026 The hmac-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

/// The types that `times.rs` uses: those of this repository.
mod api {
    pub use hmac::{Hmac, Mac};
    pub use pbkdf2::pbkdf2_hmac_array;
    pub use sha2::{Sha256, Sha512};
}

fn main() {
    times::all();
}

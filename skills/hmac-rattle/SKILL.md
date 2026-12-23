---
name: hmac-rattle
description: "Use hmac-rattle, HMAC and PBKDF2 over SHA-2 (the crates hmac 0.13.0 and pbkdf2 0.13.0) with proofs, for Rattle. Use when Rattle code (.rt files) uses `hmac::Hmac`, `hmac::Mac` or `pbkdf2::pbkdf2_hmac`, needs a message authentication tag, has to check a tag that came with a message, derives a key from a password, when porting Rust code that uses the `hmac` or `pbkdf2` crates, or when a proof has to say what such a tag or key is."
license: GPL-3.0-only
---

# hmac-rattle

HMAC and PBKDF2 with the interfaces of the Rust crates `hmac` 0.13.0 and `pbkdf2` 0.13.0, over the six hash functions
of SHA-2. Their contracts are proved from RFC 2104, FIPS 198-1 and RFC 8018, so your proofs can build on them. The
proofs say that the code computes the standards' tags and keys for every key and however the text is cut, and that
the checks accept exactly the right tag. They say nothing about security, and nothing about the time of the compiled
code: the source compares tags with no branch on their bytes, which is all that is claimed.

Before you use it, ask what it is for:

- For a tag on a message: `Hmac<Sha256>` with a random secret key of 32 bytes or more.
- For checking a tag that came from outside: `verify_slice`, never `==` on the bytes, which can stop at the first
  byte that differs.
- For storing passwords: PBKDF2 with 600,000 rounds of HMAC-SHA-256 (or 210,000 of HMAC-SHA-512) and a random salt
  of 16 bytes for each password. For a new system a function that also needs memory, such as Argon2 or scrypt, is
  better.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `hmac-rattle`. If there is none, clone `https://github.com/jiayaoqijia/hmac-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "hmac_rattle")
   local_path_override(module_name = "hmac_rattle", path = "../hmac-rattle")
   ```

3. Add `"@hmac_rattle//hmac"`, `"@hmac_rattle//sha2"` and, for PBKDF2, `"@hmac_rattle//pbkdf2"` to the `deps` of the
   target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use hmac::{Hmac, Mac};
use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
use sha2::{Sha256, Sha512};

let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap();  // never fails: HMAC takes any key
mac.update(header);                                           // &[u8], arrays, &str, Vec<u8> and references
mac.update(body);
let copy = mac.clone();                                       // goes on by itself
let tag: [u8; 32] = mac.finalize().into_bytes();

let ok = Hmac::<Sha512>::new_from_slice(key).unwrap().chain_update(message).verify_slice(received).is_ok();
let short_ok = copy.verify_truncated_left(&received[..16]).is_ok();  // the first 16 bytes of the tag

let mut out = [0u8; 48];
pbkdf2_hmac::<Sha256>(password, salt, 600_000, &mut out);
let key: [u8; 32] = pbkdf2_hmac_array::<Sha512, 32>(password, salt, 210_000);
```

- **`use hmac::Mac` is needed.** All methods come from that trait. `new_from_slice` is part of it here; in the crate
  it comes from `KeyInit`.
- A tag is a `[u8; N]` (28, 32, 48 or 64) inside `CtOutput`; `into_bytes()` gives it.
- `verify_slice` wants all of the tag; `verify_truncated_left` wants 1 to all of its first bytes. Both give
  `Result<(), MacError>`.
- PBKDF2 takes `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224` and `Sha512_256` as `D`.
- `HmacReset`, `SimpleHmac`, `verify_truncated_right`, other hash functions, `pbkdf2::<PRF>` and `Params` are missing.

## Prove with it

A contract sees a MAC by the key and the text that it has got. `Rattle.hmac.specs` has the words:

| Word | Meaning |
|:--|:--|
| `hmac H B key text` | The tag of RFC 2104 with the hash function `H` (`sha256` and the others) and blocks of `B` bytes (64 for SHA-224 and SHA-256, 128 for the others) |
| `keyed256 iv H B key text`, `keyed512 …` | `Hmac<D>` after the key and the text, in whatever pieces it came |
| `sha224` … `sha512_256`, `iv224` … `iv512_256` | The hash functions and their initial values |
| `accepts_left size tag right` | What `verify_truncated_left` accepts |

`Rattle.pbkdf2.specs` has `pbkdf2 R h P S c dkLen`, the key of RFC 8018 with the pseudorandom function `R` that gives
`h` bytes, and `prf_of H B`, which is HMAC with `H`. `longest h` is the longest key that the RFC allows.

| After | The fact is |
|:--|:--|
| `Hmac::<Sha256>::new_from_slice(key)` | `result ≡ Ok (keyed256 iv256 sha256 64 key.now [])` |
| `mac.update(bytes)` | If it was `keyed256 iv256 sha256 64 key text`, it is the same with `text ++ bytes` |
| `mac.finalize()` | If it was `… key text`, `result ≡ hmac sha256 64 key text` |
| `mac.verify_slice(tag)` | `result ≡ cond (text_eq tag.now (hmac sha256 64 key text)) (Ok tt) (Err tt)` |
| `pbkdf2_hmac_array::<Sha256, N>(p, s, c)` | If `N ≤ longest 32`, `result ≡ pbkdf2 (prf_of sha256 64) 32 p.now s.now c N` |

`text_eq` is in `Rattle.core.specs.Traits.Cmp`, and `text_eq-eq` of `Rattle.core.specs.Lemmas.Text.Pattern` turns it
into `≡`. So a function that signs a message in two parts has a contract such as this one:

```rattle
ghost { from Rattle.hmac.specs use hmac, sha256 };

#[total]
pub fn sign(key: &[u8], header: &[u8], body: &[u8]) -> [u8; 32]
    ensures { result ≡ hmac sha256 64 key.now (header.now ++ body.now) }
{
    let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap();
    mac.update(header);
    mac.update(body);
    mac.finalize().into_bytes()
}
```

The standard library's own tactic proves it, with `append_assoc` in the rule set for three pieces or more, as
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does. For a loop that adds many pieces, let the invariant
say that the MAC is `keyed256 iv256 sha256 64 key` of the bytes so far.

Nothing here gives `a ≡ b` from `hmac H B k a ≡ hmac H B k b`, or says that a tag can't be forged. Those are
security claims, which no proof covers.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program
that contains the library can then not be distributed.

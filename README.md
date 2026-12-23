<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">hmac-rattle</h1>

<p align="center">
  <strong>HMAC and PBKDF2 over SHA-2, proved equal to RFC 2104 and RFC 8018 for every key, text and count</strong>
  <br />
  The Rust crates <a href="https://github.com/RustCrypto/MACs/tree/master/hmac"><code>hmac</code></a> and <a href="https://github.com/RustCrypto/password-hashes/tree/master/pbkdf2"><code>pbkdf2</code></a> of RustCrypto, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20hmac%200.13.0%20and%20pbkdf2%200.13.0-12%2C120%20cases-blue" alt="tested against hmac 0.13.0 and pbkdf2 0.13.0: 12,120 cases" /></a>
  <a href="#benchmarks"><img src="https://img.shields.io/badge/SHA--NI-not%20used-orange" alt="SHA-NI: not used" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/MACs/tree/master/hmac"><img src="https://img.shields.io/badge/port%20of-hmac%20and%20pbkdf2-dea584?logo=rust&amp;logoColor=white" alt="port of: hmac and pbkdf2" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** `Hmac<D>` for the six hash functions of SHA-2 gives the tag that RFC 2104 and FIPS 198-1 define, for
> every key length (keys longer than a block are hashed first) and however the text is cut into pieces;
> `verify_slice` accepts exactly the right tag, and `verify_truncated_left` exactly 1 to all of its first bytes; the
> comparison of tags is the copied `subtle`'s, with no branch on their bytes. `pbkdf2_hmac::<D>` and
> `pbkdf2_hmac_array` give the key that RFC 8018 defines, for every password, salt, count and length up to
> (2^32 - 1) blocks. No function panics or fails to end. **Only tested:** that they give the crates' results, in 12,120
> cases, and 226 published tags (RFC 4231, Wycheproof) and 12 published keys. **Missing:** SHA-NI and the crate's AVX2
> path for SHA-512, so HMAC-SHA-512 [took](#benchmarks) 1.1 to 1.25 times as long as the crate (HMAC-SHA-256 0.8
> times, on a machine without SHA-NI); `HmacReset`, `SimpleHmac`, other hash functions, `pbkdf2::<PRF>`, `Params` and
> the password-hash formats. **Limits:** nothing is proved about time, and no key is erased from memory; above
> (2^32 - 1) blocks, where the RFC stops, the numbers of the blocks wrap, so ask for less.

This library computes HMAC tags and PBKDF2 keys with the interfaces of the Rust crates: a text may come at once or in
pieces, and a tag is checked without a branch on its bytes.

```rust
use hmac::{Hmac, Mac};
use pbkdf2::pbkdf2_hmac_array;
use sha2::{Sha256, Sha512};

// A tag of a message that comes in two parts
let mut mac = Hmac::<Sha256>::new_from_slice(b"key").unwrap();
mac.update(b"The quick brown fox ");
mac.update(b"jumps over the lazy dog");
let tag: [u8; 32] = mac.finalize().into_bytes();
assert!(tag[..4] == [0xf7, 0xbc, 0x83, 0xf4]);

// Checking a tag that came with a message, with no branch on its bytes
let checker = Hmac::<Sha256>::new_from_slice(b"key").unwrap();
assert!(checker.chain_update(b"The quick brown fox jumps over the lazy dog").verify_slice(&tag).is_ok());
let long: [u8; 64] = Hmac::<Sha512>::new_from_slice(b"key").unwrap().chain_update(b"message").finalize().into_bytes();

// A key for a password
let key: [u8; 32] = pbkdf2_hmac_array::<Sha256, 32>(b"password", b"salt", 600_000);
```

| Claim | Basis |
|:--|:--|
| A tag is the one that [RFC 2104](https://www.rfc-editor.org/rfc/rfc2104) and [FIPS 198-1](https://csrc.nist.gov/pubs/fips/198-1/final) define, with SHA-2 as [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) defines it, for every key and every way to cut the text | **Proved** |
| `verify_slice` and `verify_truncated_left` accept exactly the right tags | **Proved** |
| The source compares tags with no branch, early end or address that depends on their bytes | **Proved** of the copied `subtle`, and holds for the source only |
| A key of PBKDF2 is the one that [RFC 8018](https://www.rfc-editor.org/rfc/rfc8018) defines | **Proved**, up to the RFC's longest key |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crates in 12,120 cases, and 238 published tags and keys | **Tested** |
| It is as fast as the Rust crates | **Not with SHA-512** (1.1 to 1.25 times slower), nor with SHA-NI; see [Benchmarks](#benchmarks) |
| The time of a call doesn't depend on the key or the text | **No claim** of the compiled code |

**Where it comes from.** The hash functions are the proved SHA-256 and SHA-512 of
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/00ddabe19060a1f93ac50181524127a73b81368f/crypto),
by the same author, with the interface of the crate `sha2` from
[sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle), copied into [`sha2`](sha2), [`sha256`](sha256) and [`sha512`](sha512). The comparison of tags is
[subtle-rattle](https://github.com/jiayaoqijia/subtle-rattle)'s, copied into [`subtle`](subtle). The definition of HMAC
is openssl-rattle's `crypto/hmac_sha2`, and that of PBKDF2 is
[scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle)'s, made to work with any hash function. What is new is
the crates' interfaces in [`hmac`](hmac) and [`pbkdf2`](pbkdf2), with their proofs.
[HACL*](https://github.com/hacl-star/hacl-star) has a verified HMAC in C, with its specification in F*.

## Features

- **The interface of `hmac` 0.13.0**: `Hmac<D>` for `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224` and
  `Sha512_256`, with `new_from_slice`, `update`, `chain_update`, `finalize`, `verify_slice`,
  `verify_truncated_left` and `output_size` of the trait `Mac`, and `Clone` and `Debug`.
- **The interface of `pbkdf2` 0.13.0**: `pbkdf2_hmac::<D>` and `pbkdf2_hmac_array::<D, N>` for the same six.
- **Proved from short definitions**, with the section numbers of the standards.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/hmac-rattle.git
cd hmac-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crates, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/hmac.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/hmac.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "hmac_rattle")
local_path_override(module_name = "hmac_rattle", path = "../hmac-rattle")
```

and depend on the libraries in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@hmac_rattle//hmac",
        "@hmac_rattle//pbkdf2",
        "@hmac_rattle//sha2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on short
definitions: HMAC in [`hmac/specs/Fips.antt`](hmac/specs/Fips.antt), PBKDF2 in
[`pbkdf2/specs/Rfc.antt`](pbkdf2/specs/Rfc.antt), and SHA-2 in [`sha256/specs/Fips.antt`](sha256/specs/Fips.antt) and
[`sha512/specs/Fips.antt`](sha512/specs/Fips.antt).

```
-- FIPS 198-1, section 4: K0 is the key, hashed if it is longer than a block, and filled with zeros
key0 H B key = filled B (cond (leb (length key) B) key (H key))
mac H k0 text = H (each_xor 0x5c k0 ++ H (each_xor 0x36 k0 ++ text))
hmac H B key text = mac H (key0 H B key) text

-- RFC 8018, section 5.2: U_1 = PRF (P, S || INT (i)), U_j = PRF (P, U_(j - 1)), F = U_1 xor ... xor U_c
u R P S i (suc j) = R P (u R P S i j)
f R P S (suc (suc c)) i = xor (f R P S (suc c) i) (u R P S i (suc (suc c)))
pbkdf2 R h P S c dkLen = take dkLen (blocks R P S c (block_count h dkLen))
```

```mermaid
flowchart LR
    src["<b>hmac/src, pbkdf2/src</b><br/>the crates' interfaces"] --> rattle["<b>rattle</b><br/>the compiler"]
    copied["<b>sha2, sha256, sha512, subtle</b><br/>copied, proved"] --> rattle
    specs["<b>specs</b><br/>RFC 2104, RFC 8018 as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a MAC by the key and the text that it has got: `keyed key text` is the MAC after them, in whatever
pieces the text came. For `Hmac<D>` that is the pair of hashers of [`hmac/specs/State.antt`](hmac/specs/State.antt):
the inner one after K0 xor ipad and the text, and the outer one after K0 xor opad.

| Function | Promise |
|:--|:--|
| `new_from_slice` | `Ok (keyed key [])`, for a key of any length |
| `update`, `chain_update` | From `keyed key text` it becomes `keyed key (text ++ data)` |
| `finalize` | From `keyed key text` it gives `hmac H B key text` |
| `verify_slice` | `Ok` just when the tag is all of `hmac H B key text`, else `Err` |
| `verify_truncated_left` | `Ok` just when the tag has 1 to `output_size` bytes and they start `hmac H B key text`, else `Err` |
| `clone` | The same MAC |
| `output_size` | 28, 32, 48, 64, 28 or 32 |
| `pbkdf2_hmac`, `pbkdf2_hmac_array` | Up to (2^32 - 1) blocks, the key `pbkdf2 (prf_of H B) hLen password salt rounds len` of RFC 8018; for longer keys, which the RFC refuses, blocks whose numbers wrap |

`H` is the hash function of FIPS 180-4 and `B` its block, 64 or 128 bytes. A count of 0 gives what a count of 1
gives, as in the crate; the RFC has no count of 0.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definitions with the standards, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch, early end or address that depends on the bytes of a
key, a text, a password or a tag, only on their lengths and the count: that holds for the source, and the time of the
compiled code is neither proved nor measured. The compiler behind Rattle, rustc, can add branches that the source
lacks. Whether a tag was right is told by the result, as in the crate. No key or password is overwritten when it goes
away. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, counted with the specifications and lemmas as proofs:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `hmac`, new | 395 | 124 | 443 |
| `pbkdf2`, new over scrypt-rattle's | 251 | 112 | 854 |
| `sha2`, copied | 449 | 125 | 266 |
| `sha256`, copied | 213 | 148 | 939 |
| `sha512`, copied | 276 | 182 | 1,086 |
| `subtle`, copied | 319 | 46 | 519 |

The code for the six hash functions is the same but for the names and the sizes, and so are their proofs. The
proofs of `hmac` show that a pair of `sha2`'s hashers, started with the key's two pads, is the definition's HMAC, and
those of `pbkdf2` follow scrypt-rattle's for SHA-256, with the length of a block as a number for each size.

## Design

```mermaid
flowchart LR
    key["key"] --> k0["<b>K0</b><br/>hashed if long,<br/>filled with zeros"]
    k0 -- "xor 0x36" --> inner["inner hasher"]
    k0 -- "xor 0x5c" --> outer["outer hasher"]
    text["pieces of<br/>the text"] --> inner
    inner -- "finalize" --> outer
    outer --> tag["tag"]
    tag --> verify["<b>verify</b><br/>subtle's ct_eq"]
    tag --> prf["<b>PBKDF2</b><br/>U_1 xor … xor U_c"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class k0,inner,outer,prf step
    class tag,verify done
```

As in the crate and in OpenSSL, a key is turned into two started hashers once, and the text goes into the inner one,
so a MAC can be cloned after the key and used for many texts. PBKDF2 makes the MAC of the password once and clones it
for each U. The hashers are those of `sha2`, so HMAC is as fast as the hash function under it.

## API

| Part | Available |
|:--|:--|
| `Mac` | `new_from_slice`, `update`, `update_bytes`, `chain_update`, `finalize`, `verify_slice`, `verify_truncated_left`, `output_size` |
| `Hmac<D>` for the six hash functions of `sha2` | `Mac`, `Clone`, `Debug` |
| `CtOutput` | `new`, `into_bytes` |
| `MacError`, `InvalidLength` | `Debug`, `Display` |
| `pbkdf2` | `pbkdf2_hmac::<D>`, `pbkdf2_hmac_array::<D, N>`, the trait `EagerHash` for the six hash functions |
| `sha2` | The whole of [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle) |

### What is missing

- `HmacReset`, `SimpleHmac`, `SimpleHmacReset`, `verify`, `verify_reset`, `verify_slice_reset`,
  `verify_truncated_right`, `finalize_reset`, `reset`, `new` from a fixed key, and the `block_api` of `hmac`.
- HMAC with other hash functions than SHA-2's.
- `pbkdf2::<PRF>` for any MAC, `pbkdf2_array`, `pbkdf2_hmac_with_params`, `Algorithm`, `Params`, and the
  password-hash formats (PHC, MCF).
- Paths with SHA-NI and AVX2, the features `zeroize` and `no_std`.

### What differs

- A tag is a `[u8; N]` inside `CtOutput`, where the crate has an `Array` of the crate `hybrid-array`. Code that uses
  `&tag[..]` works with both.
- `new_from_slice` is a method of `Mac` here; in the crate it comes from `KeyInit`. HMAC takes keys of every length,
  so neither ever gives `InvalidLength`.
- `EagerHash` here is a trait of `pbkdf2`, with the proved derivation for each hash function; the crate's is a trait of
  `digest` for any hash function.
- `Debug` of `Hmac<Sha256>` prints `Hmac<Sha256> { ... }`.

## Use it with an AI model

[`skills/hmac-rattle`](skills/hmac-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/hmac-rattle
/plugin install hmac-rattle@hmac-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/hmac-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that checks the HMAC-SHA-256 tag of a request whose header and body come apart, and prove that it
> accepts just the tag of their concatenation.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`hmac`](hmac) | `Mac`, `Hmac<D>`, the pads, with their contracts, the definition of HMAC and the proofs |
| [`pbkdf2`](pbkdf2) | `pbkdf2_hmac`, with the definition of PBKDF2, its lemmas and the proofs |
| [`sha2`](sha2), [`sha256`](sha256), [`sha512`](sha512) | SHA-2 with its definitions and proofs, copied from sha2-rattle |
| [`subtle`](subtle) | The comparison without branches, copied from subtle-rattle |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crates |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and checks published tags and keys |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 12,120 cases for the six hash functions, and compares each with what the Rust crates
`hmac` 0.13.0 and `pbkdf2` 0.13.0 give. A quarter of them make a tag at once and with `chain_update`, with
`output_size`. A quarter give the text in up to eight random pieces, with copies of the MAC that go on in another way.
A quarter check tags with `verify_slice` and `verify_truncated_left`: the right one, ones with one bit changed, a byte
too short or too long, empty, and cut short at a random place. A quarter derive keys of 0 to 300 bytes with
`pbkdf2_hmac` in 0 to 40 rounds, and one of 40 bytes with `pbkdf2_hmac_array`. The texts have 0 to 400 bytes, some
around 64 KiB and 1 MiB, and 100 random lengths; the keys and salts have 0 to 299 bytes, so they are shorter than a
block, as long, and longer.

The same program checks 226 published tags, those of the crate's own tests: the examples of RFC 4231 for HMAC with
SHA-224, SHA-256, SHA-384 and SHA-512, and the Wycheproof tests for the last three, many with tags cut short. And 12
keys of PBKDF2: the crate's tests for SHA-256 and SHA-512, one of them with 600,000 rounds, and section 11 of RFC 7914.

<details>
<summary><b>Twenty-six planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and
each left a goal open:

| | Bug | Goal that stayed open |
|--:|:--|:--|
| 1 | `new_from_slice` of `Hmac<Sha256>` hashes a key of exactly 64 bytes | The tag after `new_from_slice` |
| 2 | `new_from_slice` of `Hmac<Sha512>` has 0x35 for the inner pad | The same |
| 3 | `new_from_slice` of `Hmac<Sha384>` hashes a long key with SHA-512 | The same |
| 4 | `update` of `Hmac<Sha224>` goes into the outer hasher | `update` appends to the text |
| 5 | `finalize` of `Hmac<Sha256>` drops the last byte of the inner hash | `finalize` gives the tag |
| 6 | `finalize` of `Hmac<Sha512_224>` adds a byte to the outer text | The same |
| 7 | `verify_slice` accepts the tags that differ | The comparison's result |
| 8 | `verify_truncated_left` accepts an empty tag | What it accepts |
| 9 | `verify_truncated_left` refuses the whole tag | The same |
| 10 | `verify_slice` of `Hmac<Sha512>` always fails | `verify_slice`'s result |
| 11 | `output_size` of `Hmac<Sha384>` says 64 | `output_size` |
| 12 | The pad of a 64-byte block leaves its last byte | The pad's bytes |
| 13 | A short key for a 128-byte block is filled with ones | K0 |
| 14 | `clone` of `Hmac<Sha224>` copies the inner hasher twice | `clone` gives the same MAC |
| 15 | `pbkdf2_hmac` swaps the password and the salt | The key of RFC 8018 |
| 16 | `pbkdf2_hmac_array` gives zeros | The same |
| 17 | The exclusive or of the U is an or | The loop's invariant |
| 18 | The blocks are numbered from 0 | The number of a block |
| 19 | A block for SHA-512 has its number little-endian | The first U |
| 20 | A block for SHA-384 does one round less | F |
| 21 | A block for SHA-224 keeps only the last U | The loop's invariant |
| 22 | A block for SHA-256 hashes the sum and not the last U | The same |
| 23 | The key for SHA-256 skips a last part of one byte | The key's length and bytes |
| 24 | The key for SHA-512/224 counts blocks of 32 bytes | An `omega` step, which fails at 28 bytes |
| 25 | The key for SHA-512/256 skips the first block | The loop's first state |
| 26 | The key for SHA-384 has the salt as the HMAC's key | The key of RFC 8018 |

</details>

## Benchmarks

The lower the better. `Rust` is `hmac` 0.13.0 and `pbkdf2` 0.13.0 over `sha2` 0.11.3, built by rustc 1.97 with LTO,
and the last column has AVX2 for the whole program. The crate chooses its backend when it runs: on this machine,
which has no SHA instructions, that is its portable code for SHA-256 and its AVX2 code for SHA-512.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `Hmac<Sha256>::new_from_slice`, key of 32 bytes | 0.66 µs | 0.80 µs | 0.80 µs |
| `Hmac<Sha256>`, tag of 64 bytes | 0.98 µs | 1.21 µs | 1.20 µs |
| `Hmac<Sha256>`, tag of 1 MiB | 5.03 ms | 6.26 ms | 6.27 ms |
| `Hmac<Sha256>`, `verify_slice` after 64 bytes | 1.04 µs | 1.22 µs | 1.22 µs |
| `Hmac<Sha512>::new_from_slice`, key of 32 bytes | 0.85 µs | 0.76 µs | 0.75 µs |
| `Hmac<Sha512>`, tag of 64 bytes | 0.85 µs | 0.79 µs | 0.78 µs |
| `Hmac<Sha512>`, tag of 1 MiB | 3.20 ms | 2.57 ms | 2.57 ms |
| PBKDF2-HMAC-SHA-256, 1,000 rounds, 32 bytes | 0.66 ms | 0.81 ms | 0.81 ms |
| PBKDF2-HMAC-SHA-512, 1,000 rounds, 64 bytes | 0.86 ms | 0.76 ms | 0.76 ms |

**With SHA-256 this takes 0.8 times as long as the crates' portable code, and with SHA-512 1.1 to 1.25 times as long
as their AVX2 code.** On a processor with SHA-NI the crates' SHA-256 is several times faster, and this library isn't.
These are the best of 3 runs of 9, on a shared cloud machine (Intel Xeon at 2.2 GHz) that was busy with other work, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should I use it instead of the crates?

Only if you want the proofs. The crates are faster with SHA-NI and with SHA-512, have been used for years, and work
with any hash function.

### Is HMAC secure?

HMAC with SHA-2 has no known practical attack, if the key is secret and random. The proofs say that the code computes
the standards, not that they are secure. A tag should be checked with `verify_slice`, not by comparing bytes with
`==`, which can stop at the first byte that differs.

### How many rounds should PBKDF2 have?

OWASP advises 600,000 for HMAC-SHA-256 and 210,000 for HMAC-SHA-512, the counts of the crate's defaults. PBKDF2 is
cheap to run on many processors at once; for new systems, a function that also needs much memory, such as Argon2 or
scrypt, is better.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use the crates there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `hmac/src` and `pbkdf2/src` and the definitions in their `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //hmac:hmac.dev` and `bazel run //pbkdf2:pbkdf2.dev` are
faster than a build and list the goals that are open, but they give no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/hmac-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

hmac-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The packages `sha2`, `sha256`, `sha512` and `subtle` come from sha2-rattle and subtle-rattle, and the definitions of
HMAC and PBKDF2 from openssl-rattle and scrypt-rattle, by the same author. Parts follow OpenSSL, under the Apache
License 2.0. The interfaces follow the Rust crates `hmac`, `pbkdf2`, `digest` and `sha2` of the RustCrypto developers,
under MIT or Apache-2.0, and `subtle` of dalek-cryptography, under BSD-3-Clause. [THIRD_PARTY.md](THIRD_PARTY.md) has
the details.

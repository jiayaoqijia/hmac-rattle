# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Hmac<D>`, for each of `Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224` and `Sha512_256`, gives the tag that
RFC 2104 and FIPS 198-1 define**, as [`hmac/specs/Fips.antt`](hmac/specs/Fips.antt) writes it down, with the hash
functions of [`sha256/specs/Fips.antt`](sha256/specs/Fips.antt) and [`sha512/specs/Fips.antt`](sha512/specs/Fips.antt).
This holds for every key, of every length, and every text, however it is cut into pieces, with copies. The contracts
are in [`hmac/src/mac.rt`](hmac/src/mac.rt).

**`verify_slice` gives `Ok` just when the tag is the whole right tag, and `verify_truncated_left` just when the tag
has 1 to `output_size` bytes that start the right one.** The bytes are compared by the copied `subtle`, whose source
has no branch on them.

**`pbkdf2_hmac` and `pbkdf2_hmac_array` give the key that RFC 8018 defines**, as
[`pbkdf2/specs/Rfc.antt`](pbkdf2/specs/Rfc.antt) writes it down, for every password, salt, count and length up to
(2^32 - 1) blocks of the hash function's output. The RFC refuses longer keys; here the 32-bit
number of the block wraps, and [`pbkdf2/specs/Crate.antt`](pbkdf2/specs/Crate.antt) says what that
gives. A count of 0 gives what 1 gives, as in the crate.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are HMAC and PBKDF2 secure? | Nothing is proved. The proofs are about the standards and not about security |
| Does the time depend on the key, the text, the password or the tag? | Nothing is claimed of the compiled code. The source has no branch, early end or address that depends on their bytes, only on their lengths and the count: that holds for the source, and the time of the compiled code is neither proved nor measured. rustc can add branches that the source lacks |
| Does anything of a key stay in memory? | Yes, it may. Nothing is overwritten when a MAC or a key goes away |
| What does `{:?}` print? | `Hmac<Sha256> { ... }`, with nothing of the key |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. It is slower than the crate with SHA-512 |
| Does it behave as the Rust crates do? | 12,120 cases give the same results. The contracts say nothing of the crates |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions of HMAC, PBKDF2 and SHA-2.** HMAC takes 20 lines and PBKDF2 50, with the section numbers of the
  standards. If one copied a standard wrongly, the code would compute something else, and the proofs would hold.
  Against that, the vector test compares the code with the Rust crates and with published tags and keys.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.

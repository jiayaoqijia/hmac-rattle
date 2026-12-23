# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit
on `main` gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/hmac-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, a tag that RFC 2104 doesn't give, or a key that RFC 8018 doesn't give.
- A check that accepts a wrong tag, or refuses the right one.
- A branch, early end or address in the source that depends on the bytes of a key, a password or a tag.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks. The source has no branch, early end or address that
  depends on secret bytes, but that holds for the source only, and the compiler behind Rattle, rustc, can add branches
  that the source lacks. The lengths of the key, the text and the tag, and the count of rounds, decide the steps.
- Keys and passwords stay in memory after they go away.
- A program can end because it has no stack or heap left.
- Above (2^32 - 1) blocks, PBKDF2's blocks come again. The RFC refuses such keys.

[RustSec](https://rustsec.org) lists no advisory for the Rust crates `hmac` and `pbkdf2`, and one for `sha2`,
RUSTSEC-2021-0100: its AVX2 backend in version 0.9.7 alone gave wrong digests. Version 0.11.3, which this library
follows, isn't affected, and this library has no AVX2 code (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).

# The same claim with Stwo

> I know a secret that gives 10202 after three steps of x -> x^2 + 1, in M31.

The secret is 3. These exercises prove and verify that with the `stwo` crates, version 2.3.0, and follow Chapters 15 to 18 of "STARKs by Hand". Each one can be solved on its own: ready code is in `runner-stwo/src/lib.rs`, which also holds a full solution.

The verifier you end with pins the preprocessed column, binds the output and the settings into the transcript, uses its own settings and rejects tampered proofs. The settings reach 100 bits by the proven bound of Chapter 18.

The proof does not hide the secret. Stwo has no zero-knowledge (Chapter 18, "Assuming it is private").

Stwo needs the nightly pinned in `runner-stwo/rust-toolchain.toml`. rustup installs it, and the first build takes a few minutes.

```sh
cargo run -r --bin starklings watch stwo1
```

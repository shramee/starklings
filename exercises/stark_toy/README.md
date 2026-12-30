# Build your STARK

A prover and a verifier for one small claim, written from scratch with no STARK library:

> I know a secret that gives 17 after three steps of x -> x^2 + 1, modulo 97.

The secret is 3. The numbers, hashes and dice are those of Chapters 9 to 12 of "STARKs by Hand". Each exercise can be solved on its own: the steps it builds on are ready in `runner-stark/src/toy.rs`, which also holds a full solution, so look there only when you want one.

This STARK is a toy. The field and the number of queries are tiny, so a cheater can find a lucky proof by trying, and the proof gives the secret away. Never use it to protect anything.

```sh
cargo run -r --bin starklings watch toy1
```

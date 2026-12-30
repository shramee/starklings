# STARK intro

The pieces a STARK is made of, one per exercise: arithmetic modulo 97, polynomials, domains, constraints as divisions, Merkle trees, Fiat-Shamir and folding.

Each exercise names its chapter of "STARKs by Hand". They use the book's numbers, and each one can be solved on its own: ready code comes from `runner-stark/`.

The parameters are tiny so that you can check every number by hand. Nothing here is secure.

```sh
cargo run -r --bin starklings watch --stark
```

//! SHA-256 Merkle trees over pairs of values, byte for byte as in Chapter 10.

use sha2::{Digest, Sha256};

/// A leaf holds f(x) and f(-x), which folding always needs together.
pub type Pair = (u64, u64);

/// All layers, leaf hashes first, the root last.
pub type Tree = Vec<Vec<String>>;

/// Joins the parts with `|` and returns the SHA-256 of the text as 64 hex characters.
pub fn h(parts: &[&str]) -> String {
    Sha256::digest(parts.join("|").as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The text a leaf is hashed as, such as `(81, 74)`.
pub fn leaf_text(pair: Pair) -> String {
    format!("({}, {})", pair.0, pair.1)
}

pub fn leaf_hash(pair: Pair) -> String {
    h(&["leaf", &leaf_text(pair)])
}

pub fn node_hash(left: &str, right: &str) -> String {
    h(&["node", left, right])
}

/// Pair i holds the values at spots i and i + half the table.
pub fn pairs(values: &[u64]) -> Vec<Pair> {
    let half = values.len() / 2;
    (0..half).map(|i| (values[i], values[i + half])).collect()
}

pub fn merkle_tree(leaves: &[Pair]) -> Tree {
    let mut layers: Tree = vec![leaves.iter().map(|&leaf| leaf_hash(leaf)).collect()];
    while layers[layers.len() - 1].len() > 1 {
        let next = layers[layers.len() - 1]
            .chunks(2)
            .map(|two| node_hash(&two[0], &two[1]))
            .collect();
        layers.push(next);
    }
    layers
}

pub fn root(tree: &Tree) -> String {
    tree[tree.len() - 1][0].clone()
}

/// The sibling hashes of leaf `i`, from the bottom up.
pub fn merkle_open(tree: &Tree, mut i: usize) -> Vec<String> {
    let mut path = Vec::new();
    for layer in &tree[..tree.len() - 1] {
        path.push(layer[i ^ 1].clone());
        i /= 2;
    }
    path
}

pub fn merkle_check(root: &str, mut i: usize, leaf: Pair, path: &[String]) -> bool {
    let mut node = leaf_hash(leaf);
    for sibling in path {
        node = if i % 2 == 0 {
            node_hash(&node, sibling)
        } else {
            node_hash(sibling, &node)
        };
        i /= 2;
    }
    node == root
}

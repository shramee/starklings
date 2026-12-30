// merkle1: commit
//
// Goal: hash a table into one root that fixes every value in it.
// Book: Chapter 5, and "The bytes that get hashed" in Chapter 10.

// `leaf_hash(pair)` and `node_hash(left, right)` return hex strings.
use stark_kit::merkle::{leaf_hash, node_hash, pairs, Pair};

/// Hash every leaf, then hash neighbours in pairs until one hash is left.
/// The number of leaves is a power of two.
fn merkle_root(leaves: &[Pair]) -> String {
    // `layer.chunks(2)` walks over the pairs of neighbours.
    let mut layer: Vec<String> = leaves.iter().map(|&leaf| leaf_hash(leaf)).collect();
    while layer.len() > 1 {
        layer = layer.chunks(2).map(|c| node_hash(&c[0], &c[1])).collect();
    }
    layer.remove(0)
}

// Don't change the tests
const T: [u64; 16] = [81, 85, 14, 12, 81, 29, 14, 2, 74, 34, 32, 18, 89, 80, 71, 2];

#[test]
fn the_root_of_t_from_the_book() {
    assert_eq!(
        merkle_root(&pairs(&T)),
        "8b4ccb64e18adaef7f544258830f2ad541167d41a4c4a89259e07bc3b42ff843"
    );
}

#[test]
fn changing_one_value_changes_the_root() {
    let mut other = T;
    other[11] += 1;
    assert_ne!(merkle_root(&pairs(&T)), merkle_root(&pairs(&other)));
}

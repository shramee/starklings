// merkle2: open one leaf and check it
//
// Goal: reveal one leaf with the sibling hash at each level, and check it
// against the root alone.
// Book: Chapter 5, Locking in the answers.

use stark_kit::merkle::{leaf_hash, merkle_tree, node_hash, pairs, root, Pair, Tree};

/// The sibling hashes of leaf `i`, from the bottom up.
/// `tree[0]` holds the leaf hashes and the last layer holds the root.
fn merkle_open(tree: &Tree, i: usize) -> Vec<String> {
    // The sibling of position i is i ^ 1. The parent's position is i / 2.
    // The root has no sibling.
    (0..tree.len() - 1)
        .map(|level| tree[level][(i >> level) ^ 1].clone())
        .collect()
}

/// Hashes upward from the leaf and compares the result with the root.
fn merkle_check(root: &str, i: usize, leaf: Pair, path: &[String]) -> bool {
    // An even position is a left child: node_hash(left, right).
    let mut node = leaf_hash(leaf);
    for (level, sibling) in path.iter().enumerate() {
        node = if (i >> level) % 2 == 0 {
            node_hash(&node, sibling)
        } else {
            node_hash(sibling, &node)
        };
    }
    node == root
}

// Don't change the tests
const T: [u64; 16] = [81, 85, 14, 12, 81, 29, 14, 2, 74, 34, 32, 18, 89, 80, 71, 2];

#[test]
fn every_leaf_opens() {
    let leaves = pairs(&T);
    let tree = merkle_tree(&leaves);
    for (i, &leaf) in leaves.iter().enumerate() {
        let path = merkle_open(&tree, i);
        assert_eq!(path.len(), 3);
        assert!(merkle_check(&root(&tree), i, leaf, &path), "leaf {i}");
    }
}

#[test]
fn lies_fail() {
    let leaves = pairs(&T);
    let tree = merkle_tree(&leaves);
    let path = merkle_open(&tree, 3);
    assert!(
        !merkle_check(&root(&tree), 3, (12, 19), &path),
        "wrong value"
    );
    assert!(
        !merkle_check(&root(&tree), 2, leaves[3], &path),
        "wrong spot"
    );
    let other = merkle_open(&tree, 4);
    assert!(
        !merkle_check(&root(&tree), 3, leaves[3], &other),
        "wrong path"
    );
}

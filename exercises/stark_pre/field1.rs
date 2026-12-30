// field1: arithmetic modulo 97
//
// Goal: add, subtract and multiply so that every result stays in 0..97.
// Book: "Before you start", Refresher: arithmetic modulo a prime.
//
// Fill in the three functions. The values they get are already in 0..97.

// I AM NOT DONE

const P: u64 = 97;

fn add(a: u64, b: u64) -> u64 {
    todo!()
}

fn sub(a: u64, b: u64) -> u64 {
    // `u64` has no negative numbers: 3 - 5 must give 95.
    todo!()
}

fn mul(a: u64, b: u64) -> u64 {
    todo!()
}

// Don't change the tests
#[test]
fn the_refresher_values() {
    assert_eq!(add(60, 50), 13);
    assert_eq!(mul(60, 50), 90);
    assert_eq!(sub(3, 5), 95);
}

#[test]
fn stays_in_the_field() {
    for a in 0..P {
        for b in 0..P {
            assert!(add(a, b) < P && sub(a, b) < P && mul(a, b) < P);
            assert_eq!(add(sub(a, b), b), a);
        }
    }
}

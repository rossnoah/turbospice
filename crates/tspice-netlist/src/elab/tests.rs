use super::*;

#[test]
fn smoke() {
    let n = crate::parse_str("t\nV1 a 0 1\nR1 a 0 1k\n.op\n", "t.cir");
    let r = elaborate(&n, &ElabOptions::default()).unwrap();
    assert_eq!(r.circuits.len(), 1);
}

//@ [!lean] skip
//! The mutable closure environment gives back a symbolic shared projection.
//! Its loan must not try to end the given-back level twice.
#![feature(register_tool)]
#![register_tool(verify)]

fn apply<'a, 'b, F: FnMut(&'a &'b [u8]) -> bool>(mut f: F, buf: &'a &'b [u8]) -> bool {
    f(buf)
}

pub fn same_len<const N: usize>(input: &[&[u8]; N], buf: &&[u8]) -> bool {
    apply(|other| other.len() == input[0].len(), buf)
}

#[verify::test]
pub fn check_lengths() {
    let a: &[u8] = &[2u8];
    let b: &[u8] = &[7u8, 8];
    assert!(same_len(&[a, b], &a));
    assert!(!same_len(&[a, b], &b));
}

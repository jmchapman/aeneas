//@ [!lean] skip
//! Indexing a shared array of slices introduces temporary shared references
//! on the back edge. The input and aliases must survive the join.
#![feature(register_tool)]
#![register_tool(verify)]

pub fn indexed(x: &[&[u8]; 2], n: usize) -> usize {
    let mut sum = 0;
    for i in 0..n {
        sum += x[i].len();
    }
    sum
}

pub fn destructured(x: &[&[u8]; 2], n: usize) -> usize {
    let mut sum = 0;
    for i in 0..n {
        let [a, b] = *x;
        sum += a.len() + b.len() + i;
    }
    sum
}

#[verify::test]
pub fn check_lengths() {
    let empty: [u8; 0] = [];
    let short = [10u8];
    let long = [20u8, 21, 22];
    assert_eq!(indexed(&[&short, &long], 0), 0);
    assert_eq!(indexed(&[&short, &long], 1), 1);
    assert_eq!(indexed(&[&long, &short], 1), 3);
    assert_eq!(indexed(&[&short, &long], 2), 4);
    assert_eq!(indexed(&[&empty, &short], 2), 1);
    assert_eq!(indexed(&[&long, &long], 2), 6);
    assert_eq!(destructured(&[&short, &long], 0), 0);
    assert_eq!(destructured(&[&long, &short], 3), 15);
    assert_eq!(destructured(&[&empty, &short], 2), 3);
    assert_eq!(destructured(&[&long, &long], 2), 13);
}

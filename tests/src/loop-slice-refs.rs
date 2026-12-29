//@ [!lean] skip
//! Iterating a shared slice of references yields a temporary shared
//! reference to each element. The iterator and any aliases stay live.
#![feature(register_tool)]
#![register_tool(verify)]

pub fn sum_lengths(rows: &[&[u8]]) -> usize {
    let mut total = 0;
    for row in rows {
        total += row.len();
    }
    total
}

pub fn length(row: &&[u8]) -> usize {
    row.len()
}

pub fn ordered_lengths(rows: &[&[u8]]) -> usize {
    let mut total = 0;
    for row in rows {
        total = 10 * total + length(row);
    }
    total
}

#[verify::test]
pub fn check() {
    let a: &[u8] = &[1, 2];
    let b: &[u8] = &[3];
    let empty: &[u8] = &[];
    let rows = [a, empty, a, b];
    assert!(sum_lengths(&[]) == 0);
    assert!(sum_lengths(&rows) == 5);
    assert!(ordered_lengths(&rows) == 2021);
    assert!(a.len() == 2);
}

//@ [!lean] skip
#![no_std]
#![feature(register_tool)]
#![register_tool(verify)]

pub fn fill_one(rows: &mut [[u8; 2]]) {
    for j in 0..rows[0].len() {
        rows[0][j] = 0;
    }
}

pub fn clear_from(rows: &mut [[u8; 2]], start: usize) {
    for j in start..rows[0].len() {
        rows[0][j] = 0;
    }
}

pub fn fill_all(rows: &mut [[u8; 2]]) {
    for i in 0..rows.len() {
        for j in 0..rows[i].len() {
            rows[i][j] = 0;
        }
    }
}

pub fn fill_all_fixed_bound(rows: &mut [[u8; 2]]) {
    for i in 0..rows.len() {
        for j in 0..2 {
            rows[i][j] = 0;
        }
    }
}

pub fn fill_other_with_live_shared(read: &[u8; 2], write: &mut [u8; 2]) -> u8 {
    let first = &read[0];
    for j in 0..read.len() {
        write[j] = 0;
    }
    *first
}

#[verify::test]
pub fn test_fill_one() {
    let mut rows = [[1, 2], [3, 4]];
    fill_one(&mut rows);
    assert_eq!(rows, [[0, 0], [3, 4]]);
}

#[verify::test]
pub fn test_clear_from() {
    let mut rows = [[3, 5], [9, 13]];
    clear_from(&mut rows, 2);
    assert_eq!(rows, [[3, 5], [9, 13]]);
    clear_from(&mut rows, 1);
    assert_eq!(rows, [[3, 0], [9, 13]]);
}

#[verify::test]
pub fn test_live_shared() {
    let read = [7, 8];
    let mut write = [1, 2];
    assert_eq!(fill_other_with_live_shared(&read, &mut write), 7);
    assert_eq!(read, [7, 8]);
    assert_eq!(write, [0, 0]);
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_only_the_first_row() {
        let mut rows = [[1, 2], [3, 4]];
        fill_one(&mut rows);
        assert_eq!(rows, [[0, 0], [3, 4]]);
    }

    #[test]
    #[should_panic]
    fn empty_input_panics() {
        fill_one(&mut []);
    }

    #[test]
    #[should_panic]
    fn empty_zero_trip_still_panics() {
        clear_from(&mut [], 2);
    }

    #[test]
    fn zero_trip_and_partial_clear() {
        let mut rows = [[3, 5], [9, 13]];
        clear_from(&mut rows, 2);
        assert_eq!(rows, [[3, 5], [9, 13]]);
        clear_from(&mut rows, 1);
        assert_eq!(rows, [[3, 0], [9, 13]]);
    }

    #[test]
    fn nested_loop_clears_every_row() {
        let mut rows = [[1, 2], [3, 4]];
        fill_all(&mut rows);
        assert_eq!(rows, [[0, 0], [0, 0]]);
    }

    #[test]
    fn fixed_bound_control() {
        let mut rows = [[1, 2], [3, 4]];
        fill_all_fixed_bound(&mut rows);
        assert_eq!(rows, [[0, 0], [0, 0]]);
    }

    #[test]
    fn shared_borrow_stays_live() {
        let read = [7, 8];
        let mut write = [1, 2];
        assert_eq!(fill_other_with_live_shared(&read, &mut write), 7);
        assert_eq!(read, [7, 8]);
        assert_eq!(write, [0, 0]);
    }
}

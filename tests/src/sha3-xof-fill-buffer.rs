//@ [!lean] skip
//! Regression test for loop joins with temporary shared borrows.
//! Minimal repro of the buffered-XOF `fill_buffer` pattern from libcrux-sha3
//! (`KeccakXofState::fill_buffer`, crates/algorithms/sha3/src/generic_keccak/xof.rs
//! in libcrux at 5669b5db): a mutable borrow of `self.buf[i][self.buf_len..]`
//! — a nested borrow under `&mut self` — passed to `copy_from_slice`.
//!
//! The pinned Aeneas (e70d34e + a4314ad8 + fix/nested-borrow-mu 3f58e065)
//! fails with "Found a case of unsupported nested borrows" at the loop.
#![feature(register_tool)]
#![register_tool(aeneas)]

const RATE: usize = 8;
const LANES: usize = 2;

pub struct Buf {
    pub buf: [[u8; RATE]; LANES],
    pub buf_len: usize,
}

impl Buf {
    pub fn fill_buffer(&mut self, inputs: &[&[u8]; LANES]) -> usize {
        let input_len = inputs[0].len();
        if self.buf_len != 0 && input_len >= RATE - self.buf_len {
            let consumed = RATE - self.buf_len;
            for i in 0..LANES {
                self.buf[i][self.buf_len..].copy_from_slice(&inputs[i][..consumed]);
            }
            self.buf_len = RATE;
            consumed
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill_buffer() {
        let mut b = Buf {
            buf: [[0; RATE]; LANES],
            buf_len: 3,
        };
        let i0 = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let i1 = [9u8, 10, 11, 12, 13, 14, 15, 16];
        let inputs = [&i0[..], &i1[..]];
        let consumed = b.fill_buffer(&inputs);
        assert_eq!(consumed, RATE - 3);
        assert_eq!(b.buf[0][3..], [1, 2, 3, 4, 5]);
        assert_eq!(b.buf[1][3..], [9, 10, 11, 12, 13]);
        assert_eq!(b.buf_len, RATE);
    }
}

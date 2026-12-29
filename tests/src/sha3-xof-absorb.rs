//@ [!lean] skip
//! Regression test for loop joins with temporary shared borrows.
//! Minimal repro of the buffered-XOF `absorb` pattern from libcrux-sha3
//! (`KeccakXofState::absorb`, crates/algorithms/sha3/src/generic_keccak/xof.rs
//! in libcrux at 5669b5db): a mutable borrow of
//! `self.buf[i][self.buf_len..self.buf_len + remainder]` — where *both* range
//! endpoints read `self.buf_len`, a field of the same `&mut self` being
//! reborrowed — passed to `copy_from_slice`.
//!
//! The pinned Aeneas (e70d34e + a4314ad8 + fix/nested-borrow-mu 3f58e065)
//! fails with "Could not match the contexts" at the loop.
#![feature(register_tool)]
#![register_tool(aeneas)]

const RATE: usize = 8;
const LANES: usize = 2;

pub struct Buf {
    pub buf: [[u8; RATE]; LANES],
    pub buf_len: usize,
}

impl Buf {
    pub fn absorb(&mut self, inputs: &[&[u8]; LANES]) {
        // Stub of absorb_full: compute the remainder directly, leaving the
        // buffer empty, so that only the copy loop below can fail.
        let input_len = inputs[0].len();
        let remainder = input_len % RATE;
        self.buf_len = 0;

        if remainder > 0 {
            for i in 0..LANES {
                self.buf[i][self.buf_len..self.buf_len + remainder]
                    .copy_from_slice(&inputs[i][input_len - remainder..input_len]);
            }
            self.buf_len += remainder;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_absorb() {
        let mut b = Buf {
            buf: [[0; RATE]; LANES],
            buf_len: 0,
        };
        let i0 = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        let i1 = [9u8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];
        let inputs = [&i0[..], &i1[..]];
        b.absorb(&inputs);
        assert_eq!(b.buf[0][0..3], [9, 10, 11]);
        assert_eq!(b.buf[1][0..3], [17, 18, 19]);
        assert_eq!(b.buf_len, 3);
    }
}

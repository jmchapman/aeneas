//@ [!lean] skip
//! Regression test for loop joins with temporary shared borrows.
//! Minimal repro of the buffered-XOF `absorb_full` pattern from libcrux-sha3
//! (`KeccakXofState::absorb_full`, crates/algorithms/sha3/src/generic_keccak/xof.rs
//! in libcrux at 5669b5db): `buf_to_slices(&self.buf)` reborrows the field
//! `buf: [[u8; RATE]; LANES]` of `&mut self` as an array of shared slices
//! `[&[u8]; LANES]`, which is then passed by shared reference to `load_block`
//! — nested borrows under a shared borrow, below `&mut self`.
//!
//! The pinned Aeneas (e70d34e + a4314ad8 + fix/nested-borrow-mu 3f58e065)
//! fails with "Found a case of unsupported nested borrows".
#![feature(register_tool)]
#![register_tool(aeneas)]

const RATE: usize = 8;
const LANES: usize = 2;

pub struct Inner {
    pub st: [u64; 25],
}

impl Inner {
    #[inline(never)]
    pub fn load_block(&mut self, block: &[&[u8]; LANES], start: usize) {
        for i in 0..LANES {
            for j in 0..RATE {
                self.st[(start + j) % 25] ^= block[i][j] as u64;
            }
        }
    }

    #[inline(never)]
    pub fn permute(&mut self) {
        self.st[0] = self.st[0].rotate_left(1);
    }
}

pub struct Buf {
    pub inner: Inner,
    pub buf: [[u8; RATE]; LANES],
    pub buf_len: usize,
}

fn buf_to_slices(buf: &[[u8; RATE]; LANES]) -> [&[u8]; LANES] {
    core::array::from_fn(|i| buf[i].as_slice())
}

impl Buf {
    pub fn absorb_full(&mut self, inputs: &[&[u8]; LANES]) -> usize {
        // Stub of fill_buffer: only the branch that makes the buffer full.
        let consumed = if self.buf_len != 0 {
            self.buf_len = RATE;
            self.buf_len
        } else {
            0
        };

        if self.buf_len == RATE {
            // Convert self.buf to the right type for load_block.
            let borrowed = buf_to_slices(&self.buf);
            self.inner.load_block(&borrowed, 0);
            self.inner.permute();
            self.buf_len = 0;
        }

        let input_to_consume = inputs[0].len() - consumed;
        let num_blocks = input_to_consume / RATE;
        for i in 0..num_blocks {
            let start = i * RATE + consumed;
            self.inner.load_block(inputs, start);
            self.inner.permute();
        }
        input_to_consume % RATE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_absorb_full() {
        let mut b = Buf {
            inner: Inner { st: [0; 25] },
            buf: [[0; RATE]; LANES],
            buf_len: 3,
        };
        let i0 = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let i1 = [9u8, 10, 11, 12, 13, 14, 15, 16];
        let inputs = [&i0[..], &i1[..]];
        let remainder = b.absorb_full(&inputs);
        assert_eq!(remainder, 0);
        assert_eq!(b.buf_len, 0);
    }
}

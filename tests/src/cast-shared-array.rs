//@ [!lean] skip
//! A shared thin pointer cast does not imply a read. In particular, a
//! pointer to an empty slice can still be cast and returned to the caller.

pub fn blocks(p: *const u8) -> *const [u8; 64] {
    p as *const [u8; 64]
}

pub fn bytes(p: *const [u8; 64]) -> *const u8 {
    p as *const u8
}

pub fn round_trip(p: *const u8) -> *const u8 {
    bytes(blocks(p))
}

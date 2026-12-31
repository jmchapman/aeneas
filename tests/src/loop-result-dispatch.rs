//@ [!lean] skip
//! Return from inside a nested loop. The receiver writes back both on a
//! hit and after a complete scan. The callback is an ordinary Rust fn pointer.

#![feature(register_tool)]
#![register_tool(verify)]

pub struct Table {
    pub read: fn(&[u8], u8, u8) -> u8,
}

pub fn scan(table: &Table, bytes: &[u8], visits: &mut u8) -> Option<u8> {
    let mut i = 0u8;
    while i < 2 {
        let mut j = 0u8;
        while j < 2 {
            *visits = visits.wrapping_add(1);
            let value = (table.read)(bytes, i, j);
            if value != 0 {
                return Some(value);
            }
            j += 1;
        }
        *visits = visits.wrapping_add(10);
        i += 1;
    }
    None
}

pub fn select(bytes: &[u8], _: u8, _: u8) -> u8 {
    bytes[0]
}

pub fn first(bytes: &[u8], visits: &mut u8) -> Option<u8> {
    scan(&Table { read: select }, bytes, visits)
}

#[verify::test]
pub fn check() {
    let mut visits = 250;
    match first(&[7], &mut visits) {
        Some(x) => assert!(x == 7),
        None => panic!(),
    }
    assert!(visits == 251);
    if let Some(_) = first(&[0], &mut visits) {
        panic!()
    }
    assert!(visits == 19);
}

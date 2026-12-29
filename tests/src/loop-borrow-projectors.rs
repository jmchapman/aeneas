//@ [!lean] skip
//! A closure borrows a loop counter and a shared reference. Passing it
//! through an enum keeps the returned value symbolic until it is consumed.
//! Exercise the join on both a back edge and an early return.
#![feature(register_tool)]
#![register_tool(verify)]

pub enum Action<F> {
    Apply(F),
    Skip,
}

pub fn wrap<F>(f: F) -> Action<F> {
    Action::Apply(f)
}

pub fn run<F: Fn(u32) -> u32>(action: Action<F>) -> u32 {
    match action {
        Action::Apply(f) => f(1),
        Action::Skip => 0,
    }
}

pub fn accumulate(x: &u32, mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += run(wrap(|i| *x + n + i));
        n -= 1;
    }
    sum
}

pub fn last(x: &u32, n: u32) -> u32 {
    for k in 0..n {
        if k + 1 == n {
            return run(wrap(|i| *x + k + i));
        }
    }
    0
}

#[verify::test]
pub fn check() {
    assert!(accumulate(&3, 0) == 0);
    assert!(accumulate(&3, 2) == 11);
    assert!(last(&3, 0) == 0);
    assert!(last(&3, 2) == 5);
}

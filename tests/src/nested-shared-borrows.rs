//@ [!lean] skip
//! Tests for nested borrows appearing *below a shared borrow*.
//!
//! Regression tests for:
//! - https://github.com/AeneasVerif/aeneas/issues/1099
//! - https://github.com/AeneasVerif/aeneas/issues/1170
//! - https://github.com/AeneasVerif/aeneas/issues/1393
#![feature(register_tool)]
#![register_tool(verify)]

// ============================================================
// Issue #1099: `&&u8` (shared borrow of a shared borrow) + `?`
// ============================================================

fn do_option() -> Option<()> {
    Some(())
}

/// A shared borrow of a shared borrow (`&&u8`) with an intermediate `?`.
pub fn double_ref_option(_arg: &&u8) -> Option<()> {
    do_option()?;
    Some(())
}

fn do_result() -> Result<(), ()> {
    Ok(())
}

/// Same as above, but with `Result` instead of `Option`.
pub fn double_ref_result(_arg: &&u8) -> Result<(), ()> {
    do_result()?;
    Ok(())
}

// ============================================================
// Issue #1170: `&self` on a struct storing a reference + `?`
// ============================================================

pub struct S<'a> {
    pub r: &'a u8,
}

fn f(x: u8) -> Result<u8, ()> {
    Ok(x)
}

impl<'a> S<'a> {
    /// `&self` borrows a value (`S<'a>`) whose type contains a reference, and
    /// the intermediate call `f(x)?` binds a result used afterwards.
    pub fn method_try(&self, x: u8) -> Result<u8, ()> {
        let y = f(x)?;
        Ok(y)
    }
}

#[verify::test]
pub fn shared_reborrow_same_tuple() {
    let y = (0, 0);
    let mut x = ((1, 2), &y);
    x.1 = &x.0;
    let xr = &x;
    let x11r = &(*(*xr).1).1;
    assert!(*x11r == 2);
    assert!(xr.0 .0 == 1);
    assert!(xr.1 .0 == 1);
}

#[verify::test]
pub fn shared_reborrow_same_box() {
    let y = (0, 0);
    let mut x = Box::new(((1, 2), &y));
    x.1 = &x.0;
    let xr = &x;
    let x11r = &(*(*xr).1).1;
    assert!(*x11r == 2);
    assert!(xr.0 .0 == 1);
}

#[verify::test]
pub fn shared_reborrow_inside_mut_borrow() {
    let y = (0, 0);
    let mut x = ((1, 2), &y);
    let xm = &mut x;
    xm.1 = &xm.0;
    let xr = &xm;
    let x11r = &(*(**xr).1).1;
    assert!(*x11r == 2);
    assert!(xr.0 .0 == 1);
    // Break the self-reference before ending the enclosing mutable borrow.
    xm.1 = &y;
}

pub fn shared_reborrow_from_input<'a>(x: &'a ((u32, u32), &'a (u32, u32))) -> &'a u32 {
    &(*x.1).1
}

#[verify::test]
pub fn shared_reborrow_from_input_test() {
    let y = (0, 0);
    let mut x = ((1, 2), &y);
    x.1 = &x.0;
    let r = shared_reborrow_from_input(&x);
    assert!(*r == 2);
}

// ============================================================
// Matching a shared borrow of an `Option` containing borrows
//
// This mirrors the shape of libcrux ML-DSA's
// `derive_message_representative` (ml_dsa_generic.rs): an `if let Some(...)`
// on a shared borrow of an `Option` of a struct storing a reference, where
// the arm reads through the nested reference and the state after the `if`
// is joined with the (implicit) empty else branch.
// ============================================================

pub struct DomainSeparationContext<'a> {
    pub context: &'a [u8],
    pub pre_hash_oid: Option<[u8; 2]>,
}

/// Match on a shared borrow of an `Option` containing borrows, then join.
pub fn use_nested_option_context(
    dsc: &Option<DomainSeparationContext<'_>>,
    vk_hash: &[u8],
    message: &[u8],
) -> u32 {
    let mut acc = vk_hash.len() as u32;
    if let Some(dsc) = dsc {
        acc += dsc.pre_hash_oid.is_some() as u32;
        acc += dsc.context.len() as u32;
        if let Some(oid) = &dsc.pre_hash_oid {
            acc += oid[0] as u32;
        }
    }
    acc + message.len() as u32
}

/// Match on a shared borrow of an `Option` containing borrows, without a join
/// (both arms return).
pub fn nested_option_is_some(c: &Option<DomainSeparationContext<'_>>) -> bool {
    match c {
        Some(c) => c.pre_hash_oid.is_some(),
        None => false,
    }
}

#[verify::test]
pub fn test_use_nested_option_context_some() {
    let vk_hash = [1u8, 2, 3];
    let context = [4u8, 5, 6, 7];
    let message = [8u8, 9];
    let dsc = Some(DomainSeparationContext {
        context: &context,
        pre_hash_oid: Some([10, 11]),
    });
    // 3 (vk hash) + 1 (oid present) + 4 (context len) + 10 (oid[0]) + 2 (message)
    assert_eq!(use_nested_option_context(&dsc, &vk_hash, &message), 20);
}

#[verify::test]
pub fn test_use_nested_option_context_none() {
    let vk_hash = [1u8];
    let message = [2u8, 3, 4];
    let dsc: Option<DomainSeparationContext> = None;
    // 1 (vk hash) + 3 (message)
    assert_eq!(use_nested_option_context(&dsc, &vk_hash, &message), 4);
}

#[verify::test]
pub fn test_nested_option_is_some() {
    let context = [1u8, 2, 3];
    let with_oid = Some(DomainSeparationContext {
        context: &context,
        pre_hash_oid: Some([4, 5]),
    });
    let without_oid = Some(DomainSeparationContext {
        context: &context,
        pre_hash_oid: None,
    });
    let none: Option<DomainSeparationContext> = None;
    assert!(nested_option_is_some(&with_oid));
    assert!(!nested_option_is_some(&without_oid));
    assert!(!nested_option_is_some(&none));
}

// Loop on a structure holding a reference to a slice
pub struct RefSlice<'a> {
    pub s: &'a [u8],
}

pub fn xor_slice(rs: &RefSlice<'_>) -> u8 {
    let mut result = 0;
    for x in rs.s {
        result ^= x;
    }
    result
}

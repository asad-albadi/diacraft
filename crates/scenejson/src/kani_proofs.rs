//! Checked bitmap allocation arithmetic, without constructing an image.
#[kani::proof]
fn base64_allocation_bound_never_wraps() {
    let n: usize = kani::any();
    let bound = crate::model::images::base64_bound(n);
    assert_eq!(bound, Some((n / 4) * 3));
    assert!(bound.is_some_and(|v| v <= n));
}

//! Checked bitmap allocation arithmetic, without constructing an image.
#[kani::proof]
fn base64_allocation_bound_never_wraps() {
    let n: usize = kani::any();
    let bound = crate::model::images::base64_bound(n);
    assert_eq!(bound, Some((n / 4) * 3));
    assert!(bound.is_some_and(|v| v <= n));
}

#[kani::proof]
fn charged_counters_never_overflow_or_overspend() {
    let used: u64 = kani::any();
    let amount: u64 = kani::any();
    let limit: u64 = kani::any();
    if let Some(total) = crate::work::grant(used, amount, limit) {
        assert!(total >= used && total <= limit);
        assert_eq!(total - used, amount);
    } else if let Some(total) = used.checked_add(amount) {
        assert!(total > limit);
    }
}
#[kani::proof]
fn bounded_source_displacement_maps_to_finite_paper() {
    let delta: f64 = kani::any();
    kani::assume(delta.is_finite() && delta.abs() <= 2_000_000.);
    let p = crate::geom::page_axis(delta);
    assert!(p.is_finite());
    assert!(p.abs() < 21000.);
}

#[kani::proof]
fn bounded_file_probes_pay_their_comparison_and_lookup_work() {
    let key: usize = kani::any();
    let entries: usize = kani::any();
    kani::assume(key <= 1538 && entries <= 100_000);
    let limits = crate::Limits::default();
    let mut b = crate::work::Budget::new(&limits, crate::Form::Scene);
    assert!(b.lookup(key, entries).is_ok());
    let levels = u64::from(usize::BITS - entries.leading_zeros());
    assert_eq!(b.report.work.lookups, 1);
    assert_eq!(b.report.work.comparisons, key as u64 * levels * 4);
    assert_eq!(b.report.work.total, b.report.work.comparisons + 1);
    assert_eq!(b.report.work.peak_live_bytes, 0);
}

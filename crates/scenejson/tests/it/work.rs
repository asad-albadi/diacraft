use super::support::*;
use diacraft_scenejson::{Limits, ReadWork, read_counted};
#[test]
fn counted_failures_reset_the_supplied_counters() {
    let mut w = ReadWork { total: 99999, ..Default::default() };
    assert!(read_counted(b"broken", &Limits::default(), &mut w).is_err());
    assert_ne!(w.total, 99999);
    assert_eq!(w.bytes, 6);
}
#[test]
fn counters_cover_lexing_and_relationship_maps() {
    let mut w = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut w).unwrap();
    assert!(w.tokens > 0);
    assert!(w.lookups > 0);
    assert!(w.comparisons > 0);
}
#[test]
fn work_and_memory_stop_before_an_unfunded_allocation() {
    let bytes = encoded(&[rect("a", 0., 0., 96., 96.)]);
    let mut w = ReadWork::default();
    read_counted(&bytes, &Limits::default(), &mut w).unwrap();
    let (total, peak) = (w.total, w.peak_live_bytes);
    for l in [Limits { max_work: total - 1, ..Default::default() }, Limits { max_live_bytes: peak - 1, ..Default::default() }] {
        let mut w = ReadWork::default();
        let e = read_counted(&bytes, &l, &mut w).err().unwrap();
        assert!(e.words.contains("limit"));
        assert!(w.total <= l.max_work);
        assert!(w.peak_live_bytes <= l.max_live_bytes);
    }
}
#[test]
fn ignored_file_keys_pay_for_reference_lookups() {
    let mut v: serde_json::Value = serde_json::from_slice(&encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    v["files"] = serde_json::json!({"unused":{"dataURL":"not decoded"}});
    let mut a = ReadWork::default();
    read_counted(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits::default(), &mut a).unwrap();
    let mut b = ReadWork::default();
    read_counted(&serde_json::to_vec(&v).unwrap(), &Limits::default(), &mut b).unwrap();
    assert!(b.lookups > a.lookups);
}

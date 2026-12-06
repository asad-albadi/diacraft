use super::images::*;
use diacraft_scenejson::{Limits, ReadWork, read_counted};
#[test]
fn huge_declared_pixels_refused_before_decode() {
    let mut p = png();
    p[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    p[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let mut w = ReadWork::default();
    let Err(e) = read_counted(&scene(&[image("a", "pic")], &p, "image/png"), &Limits::default(), &mut w) else {
        panic!("huge pixels admitted");
    };
    assert!(e.to_string().contains("pixel"), "{e}");
    assert!(w.peak_live_bytes < 1_000_000);
}

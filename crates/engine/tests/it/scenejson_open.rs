use crate::{native_common::Dir, run, session_with_history, snapshot};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::json;
#[test]
fn opens_clean_without_source() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let path = dir.write("test.json", &input);
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(r["file"]["variant"], "excalidraw");
    assert_eq!(r["file"]["form"], "scene");
    assert_eq!(r["file"]["new_from_import"], true);
    assert_eq!(r["history"], json!({"undo":0,"redo":0}));
    assert!(s.source().is_none());
    assert!(!s.is_dirty());
    assert_eq!(std::fs::read(path).unwrap(), input);
    let e = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(e.contains("file.save_as"), "{e}");
}
#[test]
fn read_failure_restores_previous_snapshot() {
    let mut s = session_with_history();
    let dir = Dir::new();
    let mut e = rect("a", 0., 0., 96., 48.);
    e["width"] = json!(-1);
    let path = dir.write("bad.json", &encoded(&[e]));
    let before = snapshot(&s);
    let e = s.execute("file.open", &json!({"path":path})).unwrap_err().to_string();
    assert!(e.contains("scenejson_bad_number"), "{e}");
    assert_eq!(snapshot(&s), before);
}
#[test]
fn save_as_never_targets_import_source() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let path = dir.write("test.excalidraw", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    run(&mut s, "file.save_as", json!({"path":dir.path("out.diacraft")}));
    assert_eq!(std::fs::read(path).unwrap(), input);
}

#[test]
fn damaged_recognized_json_keeps_its_reader_refusal() {
    let dir = Dir::new();
    let mut s = session_with_history();
    let before = snapshot(&s);
    let path = dir.write("broken.json", br#"{"type":"excalidraw","version":2,"elements":["#);
    let e = s.execute("file.open", &json!({"path":path})).unwrap_err().to_string();
    assert!(e.contains("scenejson_malformed"), "{e}");
    assert_eq!(snapshot(&s), before);
}

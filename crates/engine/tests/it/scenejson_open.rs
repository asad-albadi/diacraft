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

#[test]
fn grouped_scene_moves_undoes_reopens_and_ungroups_in_native_coordinates() {
    use diacraft_doc::{ShapeList, ShapeType};
    use std::collections::BTreeMap;
    fn number(s: &diacraft_doc::Sheet, n: &str) -> f64 {
        s.cells.get(n).unwrap().value.as_ref().unwrap().number().unwrap()
    }
    fn walk(shapes: &ShapeList, x: f64, y: f64, out: &mut BTreeMap<u32, (f64, f64)>) {
        for s in shapes {
            let px = x + number(&s.sheet, "PinX");
            let py = y + number(&s.sheet, "PinY");
            if s.kind == ShapeType::Group {
                walk(&s.children, px - number(&s.sheet, "LocPinX"), py - number(&s.sheet, "LocPinY"), out);
            } else {
                out.insert(s.id, (px, py));
            }
        }
    }
    fn positions(s: &Session) -> BTreeMap<u32, (f64, f64)> {
        let mut p = BTreeMap::new();
        walk(&s.document().unwrap().pages.get(0).unwrap().shapes, 0., 0., &mut p);
        p
    }
    let dir = Dir::new();
    let mut a = rect("a", 0., 0., 96., 48.);
    let mut b = rect("b", 96., 0., 96., 48.);
    a["groupIds"] = json!(["g", "outer"]);
    b["groupIds"] = json!(["g", "outer"]);
    let mut c = rect("c", 240., 96., 96., 48.);
    c["groupIds"] = json!(["outer"]);
    let path = dir.write("groups.json", &encoded(&[a, b, c]));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let before = positions(&s);
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id, 5);
    run(&mut s, "shape.move", json!({"ids":[5],"dx":1.,"dy":0.5}));
    let moved = positions(&s);
    for (id, (x, y)) in &before {
        assert_eq!(moved[id], (x + 1., y + 0.5));
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(positions(&s), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(positions(&s), moved);
    let saved = dir.path("groups.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path":saved}));
    assert_eq!(positions(&reopened), moved);
    run(&mut reopened, "shape.ungroup", json!({"ids":[5]}));
    assert_eq!(positions(&reopened), moved);
    assert_eq!(reopened.document().unwrap().pages.get(0).unwrap().shapes.len(), 2);
    run(&mut reopened, "shape.ungroup", json!({"ids":[4]}));
    assert_eq!(positions(&reopened), moved);
    assert_eq!(reopened.document().unwrap().pages.get(0).unwrap().shapes.len(), 3);
}

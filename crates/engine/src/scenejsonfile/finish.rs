//! Recalculate native cells without routing supplied paths.
use super::room::Room;
use diacraft_doc::Document;
use diacraft_scenejson::{ErrorKind, ImportError, Noted, Report};
fn short() -> ImportError {
    ImportError {
        kind: ErrorKind::OutOfMemory,
        class: "scenejson_out_of_memory",
        words: "there is not enough memory to finish the scene drawing".to_owned(),
    }
}
pub(super) fn finish(doc: &mut Document, report: &mut Report, available: u64) -> Result<(), ImportError> {
    let room = Room::new(doc, available).ok_or_else(short)?;
    let done = room.enter(|| diacraft_calc::commit(doc, &Default::default(), crate::measure::eval_options()));
    if done.memory_exhausted || !room.accepted(doc) {
        return Err(short());
    }
    if done.budget_exhausted || done.skipped > 0 || done.refused > 0 {
        return Err(ImportError {
            kind: ErrorKind::TooComplex,
            class: "scenejson_finish_incomplete",
            words: "the scene drawing could not be fully calculated within its work limit".to_owned(),
        });
    }
    let fonts = crate::measure::measure_fonts().unwrap_or_else(|| std::sync::Arc::new(diacraft_fonts::FontDb::bundled()));
    // At most ten built-in source font names enter the table; no scan or network fetch occurs here.
    for font in doc.fonts.iter() {
        if !fonts.has_family(&font.name_u) {
            let n = report.notes.entry("scenejson_font_substituted".to_owned()).or_insert_with(|| Noted { count: 0, cases: Vec::new() });
            n.count = n.count.saturating_add(1);
            if n.cases.len() < 5 {
                n.cases.push(crate::shown(&font.name_u, 120));
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    #[test]
    fn finish_respects_process_reservation() {
        let bytes = diacraft_testkit::scenejson::encoded(&[diacraft_testkit::scenejson::rect("a", 0., 0., 96., 48.)]);
        let mut read = diacraft_scenejson::read(&bytes, &Default::default()).unwrap();
        let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
        let e = finish(&mut read.doc, &mut read.report, model).unwrap_err();
        assert_eq!(e.class, "scenejson_out_of_memory");
        assert!(e.words.contains("memory"));
    }
}

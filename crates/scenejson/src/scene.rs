//! Temporary typed source records; retained only while constructing cells.
use crate::setting::Setting;
use crate::{ErrorKind, ImportError, json, work::Budget};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize)]
pub(crate) struct Element {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub angle: f64,
    #[serde(default, rename = "isDeleted")]
    pub deleted: bool,
    #[serde(default, rename = "groupIds")]
    pub groups: Vec<String>,
    #[serde(default, rename = "strokeColor")]
    pub stroke: Setting,
    #[serde(default, rename = "backgroundColor")]
    pub background: Setting,
    #[serde(default, rename = "strokeWidth")]
    pub stroke_width: Setting,
    #[serde(default, rename = "strokeStyle")]
    pub stroke_style: Setting,
    #[serde(default, rename = "fillStyle")]
    pub fill_style: Setting,
    #[serde(default, rename = "opacity")]
    pub opacity: Setting,
    #[serde(default, rename = "roughness")]
    pub roughness: Setting,
    #[serde(default, rename = "fontSize")]
    pub font_size: Setting,
    #[serde(default, rename = "fontFamily")]
    pub font_family: Setting,
    #[serde(default, rename = "textAlign")]
    pub text_align: Setting,
    #[serde(default, rename = "verticalAlign")]
    pub vertical_align: Setting,
    #[serde(default, rename = "lineHeight")]
    pub line_height: Setting,
    #[serde(default)]
    pub locked: bool,
    #[serde(default, rename = "text")]
    pub text: Option<String>,
    #[serde(default, rename = "originalText")]
    pub original_text: Option<String>,
    #[serde(default, rename = "link")]
    pub link: Option<String>,
}
pub(crate) struct Scene {
    pub elements: Vec<Element>,
}

pub(crate) fn decode(bytes: &[u8], budget: &mut Budget<'_>) -> Result<Scene, ImportError> {
    let mut elements = Vec::new();
    let mut ids = BTreeSet::new();
    json::object(bytes, |key, range| {
        if key != "elements" {
            return Ok(());
        }
        json::array(bytes.get(range).ok_or_else(ImportError::malformed)?, |raw| {
            if elements.len() >= budget.limits.max_elements.min(100_000) {
                return Err(ImportError::limit());
            }
            budget.charge(u64::try_from(raw.len()).map_err(|_| ImportError::limit())?, 1536)?;
            json::object(raw, |key, span| {
                if key == "groupIds" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |id| {
                        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
                        if count > budget.limits.max_group_depth.min(64)
                            || id.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2)
                        {
                            return Err(ImportError::limit());
                        }
                        budget.charge(u64::try_from(id.len()).map_err(|_| ImportError::limit())?, 512)
                    })?;
                }
                let max = if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 };
                if matches!(key, "id" | "type") && span.len() > max.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                let cap = if matches!(key, "text" | "originalText" | "link") {
                    budget.limits.max_label_bytes.min(1 << 20)
                } else if matches!(
                    key,
                    "strokeColor"
                        | "backgroundColor"
                        | "strokeWidth"
                        | "strokeStyle"
                        | "fillStyle"
                        | "opacity"
                        | "roughness"
                        | "fontSize"
                        | "fontFamily"
                        | "textAlign"
                        | "verticalAlign"
                        | "lineHeight"
                ) {
                    256
                } else {
                    return Ok(());
                };
                if span.len() > cap.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                Ok(())
            })?;
            let mut e: Element = serde_json::from_slice(raw).map_err(|_| ImportError::malformed())?;
            if e.id.is_empty() || e.id.len() > budget.limits.max_id_bytes.min(256) || e.kind.len() > 256 {
                return Err(ImportError::limit());
            }
            if e.groups.iter().any(|g| g.is_empty() || g.len() > budget.limits.max_id_bytes.min(256)) {
                return Err(ImportError::new(
                    ErrorKind::InvalidReference,
                    "scenejson_group_invalid",
                    "the scene contains an empty or oversized group ID",
                ));
            }
            if !ids.insert(e.id.clone()) {
                return Err(ImportError::new(ErrorKind::DuplicateId, "scenejson_duplicate_id", "the scene contains a duplicate element ID"));
            }
            for n in [e.x, e.y, e.width, e.height] {
                if !n.is_finite() || n.abs() > budget.limits.max_coord.min(1_000_000.0) {
                    return Err(bad_number());
                }
            }
            if e.width < 0.0 || e.height < 0.0 || !e.angle.is_finite() {
                return Err(bad_number());
            }
            e.angle %= std::f64::consts::TAU;
            if !e.deleted && !matches!(e.kind.as_str(), "line" | "arrow" | "freedraw") && (e.width == 0.0 || e.height == 0.0) {
                e.width = e.width.max(1.0);
                e.height = e.height.max(1.0);
                budget.note("degenerate_shape", &e.id)?;
            }
            elements.try_reserve(1).map_err(|_| memory())?;
            elements.push(e);
            budget.report.work.elements += 1;
            Ok(())
        })
    })?;
    Ok(Scene { elements })
}
pub(crate) fn bad_number() -> ImportError {
    ImportError::new(ErrorKind::InvalidNumber, "scenejson_bad_number", "the scene has a nonfinite, negative-sized or out-of-range coordinate")
}
pub(crate) fn memory() -> ImportError {
    ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "there is not enough memory to import the scene")
}

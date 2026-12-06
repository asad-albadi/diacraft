//! Precharged live memory and deterministic work for a read.
use crate::report::{Noted, Report};
use crate::{ErrorKind, Form, ImportError, Limits};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadWork {
    pub bytes: u64,
    pub tokens: u64,
    pub elements: u64,
    pub points: u64,
    pub lookups: u64,
    pub comparisons: u64,
    pub model_bytes: u64,
    pub peak_live_bytes: u64,
    pub total: u64,
}
pub(crate) struct Budget<'a> {
    pub limits: &'a Limits,
    pub report: Report,
    live: u64,
}
impl<'a> Budget<'a> {
    pub fn new(limits: &'a Limits, form: Form) -> Self {
        Self { limits, report: Report { form, notes: Default::default(), work: Default::default() }, live: 0 }
    }
    pub fn charge(&mut self, work: u64, bytes: u64) -> Result<(), ImportError> {
        self.report.work.total = self.report.work.total.checked_add(work).ok_or_else(ImportError::limit)?;
        if self.report.work.total > self.limits.max_work.min(250_000_000) {
            return Err(ImportError::limit());
        }
        self.live = self.live.checked_add(bytes).ok_or_else(ImportError::limit)?;
        self.report.work.peak_live_bytes = self.report.work.peak_live_bytes.max(self.live);
        if self.live > self.limits.max_live_bytes.min(512 << 20) {
            return Err(ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "the scene exceeds the live memory limit"));
        }
        Ok(())
    }
    pub fn model(&mut self, bytes: u64) -> Result<(), ImportError> {
        self.charge(1, bytes)?;
        self.report.work.model_bytes = self.report.work.model_bytes.checked_add(bytes).ok_or_else(ImportError::limit)?;
        Ok(())
    }
    pub fn note(&mut self, suffix: &str, example: &str) -> Result<(), ImportError> {
        let class = format!("scenejson_{suffix}");
        if !self.report.notes.contains_key(&class) {
            if self.report.notes.len() >= self.limits.max_classes.min(128) {
                return Err(ImportError::limit());
            }
            self.charge(1, 4096)?;
            self.report.notes.insert(class.clone(), Noted::default());
        }
        if let Some(note) = self.report.notes.get_mut(&class) {
            note.count = note.count.checked_add(1).ok_or_else(ImportError::limit)?;
            if note.cases.len() < self.limits.max_cases.min(5) {
                let case: String = example.chars().flat_map(char::escape_default).take(self.limits.max_case_chars.min(120)).collect();
                note.cases.push(case);
            }
        }
        Ok(())
    }
}

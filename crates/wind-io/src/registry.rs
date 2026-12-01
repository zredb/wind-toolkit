use crate::{FormatId, FormatReader, FormatWriter};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

#[derive(Default)]
pub struct FormatRegistry {
    readers: HashMap<FormatId, Arc<dyn FormatReader>>,
    writers: HashMap<FormatId, Arc<dyn FormatWriter>>,
}

impl FormatRegistry {
    pub fn new() -> Self { Self::default() }

    pub fn register_reader(&mut self, reader: Arc<dyn FormatReader>) {
        self.readers.insert(reader.format(), reader);
    }

    pub fn register_writer(&mut self, writer: Arc<dyn FormatWriter>) {
        self.writers.insert(writer.format(), writer);
    }

    pub fn reader(&self, id: FormatId) -> Option<Arc<dyn FormatReader>> {
        self.readers.get(&id).cloned()
    }

    pub fn writer(&self, id: FormatId) -> Option<Arc<dyn FormatWriter>> {
        self.writers.get(&id).cloned()
    }

    pub fn candidate_readers_for_path(&self, path: &Path) -> Vec<Arc<dyn FormatReader>> {
        crate::formats::detect_by_extension(path)
            .into_iter()
            .filter_map(|info| self.reader(info.id))
            .collect()
    }
}

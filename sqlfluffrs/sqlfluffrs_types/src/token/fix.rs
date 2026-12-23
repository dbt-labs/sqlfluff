use crate::slice::Slice;

#[derive(Debug, Clone)]
pub struct SourceFix {
    edit: String,
    source_slice: Slice,
    #[allow(dead_code)]
    templated_slice: Slice,
}

impl SourceFix {
    pub fn new(edit: String, source_slice: Slice, templated_slice: Slice) -> Self {
        Self {
            edit,
            source_slice,
            templated_slice,
        }
    }

    pub fn edit(&self) -> &str {
        &self.edit
    }

    pub fn source_slice(&self) -> Slice {
        self.source_slice
    }

    pub fn templated_slice(&self) -> Slice {
        self.templated_slice
    }
}

impl PartialEq for SourceFix {
    fn eq(&self, other: &Self) -> bool {
        self.edit == other.edit && self.source_slice == other.source_slice
    }
}

impl Eq for SourceFix {}

impl std::hash::Hash for SourceFix {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.edit.hash(state);
        self.source_slice.hash(state);
    }
}

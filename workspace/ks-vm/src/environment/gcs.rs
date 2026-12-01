use super::collection_new::CollectionSlot;

pub struct GCS {
    collections: Vec<CollectionSlot>,
    free_collection: Vec<usize>,
}

impl Default for GCS {
    fn default() -> Self {
        Self::new()
    }
}

impl GCS {
    pub fn new() -> Self {
        Self {
            collections: Vec::new(),
            free_collection: Vec::new(),
        }
    }
}

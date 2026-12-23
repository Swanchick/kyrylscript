mod collection;
mod collection_slot;
mod function;
mod stack;
mod variable;

use crate::{VMError, VMResult};

use collection_slot::CollectionSlot;

pub struct GCS {
    collections: Vec<CollectionSlot>,
    free_collections: Vec<CollectionSlot>,
}

impl GCS {
    pub fn new() -> Self {
        Self {
            collections: Vec::new(),
            free_collections: Vec::new(),
        }
    }

    pub fn collection(&self, collection_id: usize) -> VMResult<&CollectionSlot> {
        self.collections
            .get(collection_id)
            .ok_or(VMError::from(format!(
                "Cannot get collection by this ID {}",
                collection_id
            )))
    }

    pub fn collection_mut(&mut self, collection_id: usize) -> VMResult<&mut CollectionSlot> {
        self.collections
            .get_mut(collection_id)
            .ok_or(VMError::from(format!(
                "Cannot get collection by this ID {}",
                collection_id
            )))
    }
}

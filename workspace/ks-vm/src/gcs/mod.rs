mod collection;
mod collection_slot;
mod function;
mod stack;
mod variable;

pub use collection::Collection;
pub use collection_slot::CollectionSlot;
pub use stack::Stack;

use crate::{VMError, VMResult};

pub struct GCS {
    pub collections: Vec<Option<CollectionSlot>>,
    pub free_collections: Vec<usize>,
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
            )))?
            .as_ref()
            .ok_or(VMError::from(format!("Slot {} is empty", collection_id)))
    }

    pub fn collection_mut(&mut self, collection_id: usize) -> VMResult<&mut CollectionSlot> {
        self.collections
            .get_mut(collection_id)
            .ok_or(VMError::from(format!(
                "Cannot get collection by this ID {}",
                collection_id
            )))?
            .as_mut()
            .ok_or(VMError::from(format!("Slot {} is empty", collection_id)))
    }

    pub fn register(&mut self, mut slot: CollectionSlot) -> VMResult<usize> {
        slot.add_owner()?;

        let slot_id = if let Some(slot_id) = self.free_collections.pop() {
            self.collections[slot_id] = Some(slot);
            slot_id
        } else {
            self.collections.push(Some(slot));
            self.collections.len() - 1
        };

        Ok(slot_id)
    }

    pub fn free(&mut self, slot_id: usize) -> VMResult<()> {
        let owners = {
            let slot = self.collection_mut(slot_id)?;
            slot.remove_owner()?;

            slot.owners
        };

        if owners == 0 {
            self.collections[slot_id] = None;
            self.free_collections.push(slot_id);
        }

        Ok(())
    }
}

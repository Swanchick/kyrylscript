mod collection;
mod collection_slot;
mod function;
mod stack;
mod variable;

pub use collection::Collection;
pub use collection_slot::CollectionSlot;
pub use stack::Stack;
pub use variable::Variable;

use crate::{VMError, VMResult};

#[derive(Debug)]
pub struct GCS {
    pub slots: Vec<Option<CollectionSlot>>,
    pub free_slots: Vec<usize>,
}

impl GCS {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_slots: Vec::new(),
        }
    }

    pub fn collection(&self, slot_id: usize) -> VMResult<&CollectionSlot> {
        self.slots
            .get(slot_id)
            .ok_or(VMError::from(format!(
                "Cannot get slot by this ID {}",
                slot_id
            )))?
            .as_ref()
            .ok_or(VMError::from(format!("Slot {} is empty", slot_id)))
    }

    pub fn collection_mut(&mut self, slot_id: usize) -> VMResult<&mut CollectionSlot> {
        self.slots
            .get_mut(slot_id)
            .ok_or(VMError::from(format!(
                "Cannot get slot by this ID {}",
                slot_id
            )))?
            .as_mut()
            .ok_or(VMError::from(format!("Slot {} is empty", slot_id)))
    }

    pub fn register(&mut self, mut slot: CollectionSlot) -> VMResult<usize> {
        slot.add_owner()?;

        let slot_id = if let Some(slot_id) = self.free_slots.pop() {
            self.slots[slot_id] = Some(slot);
            slot_id
        } else {
            self.slots.push(Some(slot));
            self.slots.len() - 1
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
            self.slots[slot_id] = None;
            self.free_slots.push(slot_id);
        }

        Ok(())
    }

    pub fn add_owner(&mut self, variable: &Variable) -> VMResult<()> {
        if !variable.is_collection() {
            return Ok(());
        }

        let slot_id = variable.value as usize;
        let slot = self.collection_mut(slot_id)?;
        slot.add_owner()?;

        Ok(())
    }

    pub fn remove_owner(&mut self, variable: &Variable) -> VMResult<()> {
        if !variable.is_collection() {
            return Ok(());
        }

        let slot_id = variable.value as usize;
        let slot = self.collection_mut(slot_id)?;
        slot.remove_owner()?;

        Ok(())
    }
}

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

    pub fn slot(&self, slot_id: usize) -> VMResult<&CollectionSlot> {
        self.slots
            .get(slot_id)
            .ok_or(VMError::from(format!(
                "Cannot get slot by this ID {}",
                slot_id
            )))?
            .as_ref()
            .ok_or(VMError::from(format!("Slot {} is empty", slot_id)))
    }

    pub fn slot_mut(&mut self, slot_id: usize) -> VMResult<&mut CollectionSlot> {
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

    pub fn try_free(&mut self, slot_id: usize) -> VMResult<()> {
        let owners = {
            let slot = self.slot_mut(slot_id)?;
            slot.remove_owner()?;

            slot.owners
        };

        if owners == 0 {
            self.slots[slot_id] = None;
            self.free_slots.push(slot_id);
        }

        Ok(())
    }

    pub fn string(&self, slot_id: usize) -> VMResult<&str> {
        let slot = self.slot(slot_id)?;

        if let Collection::String(string) = &slot.slot {
            Ok(string)
        } else {
            Err(VMError::from(format!("Slot {} is not a string", slot_id)))
        }
    }

    pub fn stack(&self, slot_id: usize) -> VMResult<&Stack> {
        let slot = self.slot(slot_id)?;

        if let Collection::Stack(stack) = &slot.slot {
            Ok(stack)
        } else {
            Err(VMError::from(format!("Slot {} is not a stack", slot_id)))
        }
    }
}

use crate::{VMError, VMResult};

use super::collection::Collection;

#[derive(Debug, PartialEq)]
pub struct CollectionSlot {
    pub slot: Collection,
    pub owners: u32,
}

impl CollectionSlot {
    pub fn add_owner(&mut self) -> VMResult<()> {
        self.owners = self
            .owners
            .checked_add(1)
            .ok_or(VMError::from("Adding owners out of bounds"))?;

        Ok(())
    }

    pub fn remove_owner(&mut self) -> VMResult<()> {
        self.owners = self
            .owners
            .checked_sub(1)
            .ok_or(VMError::from("Substracting owners out of bounds"))?;

        Ok(())
    }
}

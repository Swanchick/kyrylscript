use super::collection::Collection;

#[derive(Debug, PartialEq)]
pub struct CollectionSlot {
    pub slot: Collection,
    pub owners: u32,
}

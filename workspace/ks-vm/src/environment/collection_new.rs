use crate::environment::StackNew;
use crate::types::Owners;

pub enum CollectionNew {
    String(Vec<u8>),
    Stack(StackNew),
}

pub struct CollectionSlot {
    pub collection: CollectionNew,
    pub owners: Owners,
}

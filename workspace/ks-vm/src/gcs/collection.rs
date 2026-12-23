use super::stack::Stack;

pub enum Collection {
    String(String),
    Collection(Stack),
}

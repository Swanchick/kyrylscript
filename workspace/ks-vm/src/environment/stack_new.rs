use super::VariableNew;

pub struct StackNew {
    pub data: Vec<VariableNew>,
}

impl StackNew {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }
}

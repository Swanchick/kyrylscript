use crate::{VMError, VMResult, gcs::GCS};

use super::variable::Variable;

#[derive(Debug, PartialEq)]
pub struct Stack {
    variables: Vec<Variable>,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Vec<Variable>> for Stack {
    fn from(variables: Vec<Variable>) -> Self {
        Self { variables }
    }
}

impl Stack {
    pub fn new() -> Self {
        Self {
            variables: Vec::new(),
        }
    }

    pub fn variable(&self, variable_id: usize) -> VMResult<&Variable> {
        self.variables.get(variable_id).ok_or(VMError::from(format!(
            "Cannot find variable by this ID {}",
            variable_id
        )))
    }

    pub fn variable_mut(&mut self, variable_id: usize) -> VMResult<&mut Variable> {
        self.variables
            .get_mut(variable_id)
            .ok_or(VMError::from(format!(
                "Cannot find variable by this ID {}",
                variable_id
            )))
    }

    pub fn push(&mut self, variable: Variable) {
        self.variables.push(variable);
    }

    pub fn pop(&mut self) -> VMResult<Variable> {
        self.variables
            .pop()
            .ok_or(VMError::from("Nothing to pop, the stack is empty"))
    }

    pub fn len(&self) -> usize {
        self.variables.len()
    }

    pub fn is_empty(&self) -> bool {
        self.variables.is_empty()
    }

    pub fn last(&self) -> VMResult<&Variable> {
        self.variables
            .last()
            .ok_or(VMError::from("The stack is empty"))
    }
}

use crate::{Operation, OperationId};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum OperationLogError {
    #[error("Operation already exists in the log")]
    DuplicateOperation,
}

#[derive(Debug, Default)]
pub struct OperationLog {
    operations: Vec<Operation>,
    known_ids: HashSet<OperationId>,
}

impl OperationLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn append(&mut self, operation: Operation) -> Result<(), OperationLogError> {
        if !self.known_ids.insert(operation.id) {
            return Err(OperationLogError::DuplicateOperation);
        }

        self.operations.push(operation);
        Ok(())
    }

    pub fn get(&self, id: &OperationId) -> Option<&Operation> {
        self.operations.iter().find(|op| &op.id == id)
    }

    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    pub fn len(&self) -> usize {
        self.operations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

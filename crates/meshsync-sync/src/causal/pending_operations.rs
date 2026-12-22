use meshsync_core::{Operation, OperationId};
use std::collections::HashMap;

/// In-memory queue for operations whose causal dependencies have not arrived.
#[derive(Debug, Default)]
pub struct PendingOperations {
    operations: HashMap<OperationId, Operation>,
}

impl PendingOperations {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, operation: Operation) -> bool {
        let id = operation.id;
        if self.operations.contains_key(&id) {
            return false;
        }

        self.operations.insert(id, operation);
        true
    }

    pub fn remove(&mut self, id: &OperationId) -> Option<Operation> {
        self.operations.remove(id)
    }

    pub fn contains(&self, id: &OperationId) -> bool {
        self.operations.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.operations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    pub fn operations(&self) -> Vec<Operation> {
        self.operations.values().cloned().collect()
    }
}

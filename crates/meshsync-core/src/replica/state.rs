use crate::{ClockRelation, Operation};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct ReplicaState {
    entries: BTreeMap<String, Vec<Operation>>,
}

impl ReplicaState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, operation: Operation) {
        let versions = self.entries.entry(operation.key.clone()).or_default();

        // Mevcut sürümlerden biri gelen işlemden daha yeniyse
        // gelen işlem artık güncel duruma katkı sağlamaz.
        let is_obsolete = versions.iter().any(|existing| {
            existing.causal_context.compare(&operation.causal_context) == ClockRelation::After
        });

        if is_obsolete {
            return;
        }

        // Gelen işlem, nedensel olarak geride bıraktığı
        // sürümleri kaldırır. Concurrent ve Equal sürümler korunur.
        versions.retain(|existing| {
            operation.causal_context.compare(&existing.causal_context) != ClockRelation::After
        });

        versions.push(operation);
    }

    pub fn versions(&self, key: &str) -> &[Operation] {
        self.entries.get(key).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn key_count(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn has_conflict(&self, key: &str) -> bool {
        self.versions(key).len() > 1
    }
}

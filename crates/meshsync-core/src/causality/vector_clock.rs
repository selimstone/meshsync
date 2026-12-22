use crate::DeviceId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockRelation {
    Before,
    After,
    Equal,
    Concurrent,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VectorClockError {
    #[error("Vector clock counter overflow for device {0}")]
    CounterOverflow(DeviceId),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorClock {
    counters: BTreeMap<DeviceId, u64>,
}

impl VectorClock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn dominates(&self, other: &Self) -> bool {
        other
            .counters
            .iter()
            .all(|(device, counter)| self.get(device) >= *counter)
    }

    pub fn missing_dependencies(&self, required: &Self) -> Vec<(DeviceId, u64, u64)> {
        required
            .counters
            .iter()
            .filter_map(|(device, required_counter)| {
                let available = self.get(device);

                if available < *required_counter {
                    Some((*device, *required_counter, available))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn tick(&mut self, device: DeviceId) -> Result<u64, VectorClockError> {
        let counter = self.counters.entry(device).or_insert(0);

        *counter = counter
            .checked_add(1)
            .ok_or(VectorClockError::CounterOverflow(device))?;

        Ok(*counter)
    }

    pub fn get(&self, device: &DeviceId) -> u64 {
        self.counters.get(device).copied().unwrap_or(0)
    }

    pub fn merge(&mut self, other: &Self) {
        for (device, other_counter) in &other.counters {
            let counter = self.counters.entry(*device).or_insert(0);

            *counter = (*counter).max(*other_counter);
        }
    }

    pub fn compare(&self, other: &Self) -> ClockRelation {
        let mut has_less = false;
        let mut has_greater = false;

        for device in self.counters.keys().chain(other.counters.keys()) {
            let left = self.get(device);
            let right = other.get(device);

            if left < right {
                has_less = true;
            } else if left > right {
                has_greater = true;
            }

            if has_less && has_greater {
                return ClockRelation::Concurrent;
            }
        }

        match (has_less, has_greater) {
            (true, false) => ClockRelation::Before,
            (false, true) => ClockRelation::After,
            (false, false) => ClockRelation::Equal,
            (true, true) => ClockRelation::Concurrent,
        }
    }

    /// Returns the causal dependencies that must exist before an operation
    /// from `device` can be applied. The operation's own event is excluded.
    pub fn dependencies_before(&self, device: DeviceId) -> Self {
        let mut dependencies = self.clone();

        if let Some(counter) = dependencies.counters.get(&device).copied() {
            if counter <= 1 {
                dependencies.counters.remove(&device);
            } else {
                dependencies.counters.insert(device, counter - 1);
            }
        }

        dependencies
    }
    pub fn is_empty(&self) -> bool {
        self.counters.is_empty()
    }

    pub fn device_count(&self) -> usize {
        self.counters.len()
    }
}

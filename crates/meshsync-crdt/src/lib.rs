pub use meshsync_core::DeviceId;
use meshsync_core::{VectorClock, VectorClockError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Common errors produced by CRDT operations.
#[derive(Debug, Error)]
pub enum CrdtError {
    #[error("Counter overflow for device {0}")]
    CounterOverflow(DeviceId),

    #[error("Vector clock error: {0}")]
    Clock(#[from] VectorClockError),

    #[error("CRDT value overflow")]
    ValueOverflow,
}

fn checked_sum(mut values: impl Iterator<Item = u64>) -> Result<u64, CrdtError> {
    values.try_fold(0u64, |total, value| {
        total.checked_add(value).ok_or(CrdtError::ValueOverflow)
    })
}

/// Grow-only counter.
///
/// Each replica maintains its own monotonically increasing component.
/// Merge takes the maximum component for every device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GCounter {
    components: BTreeMap<DeviceId, u64>,
}

impl GCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment(&mut self, device: DeviceId) -> Result<u64, CrdtError> {
        let current = self.components.get(&device).copied().unwrap_or(0);
        let next = current
            .checked_add(1)
            .ok_or(CrdtError::CounterOverflow(device))?;

        self.components.insert(device, next);
        Ok(next)
    }

    pub fn value(&self) -> Result<u64, CrdtError> {
        checked_sum(self.components.values().copied())
    }

    pub fn component(&self, device: &DeviceId) -> u64 {
        self.components.get(device).copied().unwrap_or(0)
    }

    pub fn merge(&mut self, other: &Self) {
        for (device, value) in &other.components {
            let current = self.components.entry(*device).or_insert(0);
            *current = (*current).max(*value);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.components.values().all(|value| *value == 0)
    }
}

/// Positive-negative counter.
///
/// Positive and negative components are independently grow-only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PNCounter {
    positive: GCounter,
    negative: GCounter,
}

impl PNCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment(&mut self, device: DeviceId) -> Result<(), CrdtError> {
        self.positive.increment(device)?;
        Ok(())
    }

    pub fn decrement(&mut self, device: DeviceId) -> Result<(), CrdtError> {
        self.negative.increment(device)?;
        Ok(())
    }

    pub fn value(&self) -> Result<i128, CrdtError> {
        let positive = self
            .positive
            .components
            .values()
            .try_fold(0i128, |total, value| {
                total
                    .checked_add(i128::from(*value))
                    .ok_or(CrdtError::ValueOverflow)
            })?;

        let negative = self
            .negative
            .components
            .values()
            .try_fold(0i128, |total, value| {
                total
                    .checked_add(i128::from(*value))
                    .ok_or(CrdtError::ValueOverflow)
            })?;

        positive
            .checked_sub(negative)
            .ok_or(CrdtError::ValueOverflow)
    }

    pub fn merge(&mut self, other: &Self) {
        self.positive.merge(&other.positive);
        self.negative.merge(&other.negative);
    }
}

/// Unique operation identifier used by OR-Set additions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Dot {
    device: DeviceId,
    counter: u64,
}

/// Observed-remove set.
///
/// A removal only removes additions that were observed by that replica.
/// Concurrent additions survive a removal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ORSet<T: Ord> {
    additions: BTreeMap<T, BTreeSet<Dot>>,
    removed: BTreeSet<Dot>,
    counters: BTreeMap<DeviceId, u64>,
}

impl<T: Ord> Default for ORSet<T> {
    fn default() -> Self {
        Self {
            additions: BTreeMap::new(),
            removed: BTreeSet::new(),
            counters: BTreeMap::new(),
        }
    }
}

impl<T: Ord + Clone> ORSet<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, value: T, device: DeviceId) -> Result<(), CrdtError> {
        let current = self.counters.get(&device).copied().unwrap_or(0);
        let next = current
            .checked_add(1)
            .ok_or(CrdtError::CounterOverflow(device))?;

        self.counters.insert(device, next);

        self.additions.entry(value).or_default().insert(Dot {
            device,
            counter: next,
        });

        Ok(())
    }

    pub fn remove(&mut self, value: &T) {
        if let Some(dots) = self.additions.get(value) {
            self.removed.extend(dots.iter().copied());
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        self.additions
            .get(value)
            .is_some_and(|dots| dots.iter().any(|dot| !self.removed.contains(dot)))
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.additions.iter().filter_map(move |(value, dots)| {
            dots.iter()
                .any(|dot| !self.removed.contains(dot))
                .then_some(value)
        })
    }

    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    pub fn merge(&mut self, other: &Self) {
        for (value, dots) in &other.additions {
            self.additions
                .entry(value.clone())
                .or_default()
                .extend(dots.iter().copied());
        }

        self.removed.extend(other.removed.iter().copied());

        for (device, counter) in &other.counters {
            let current = self.counters.entry(*device).or_insert(0);
            *current = (*current).max(*counter);
        }
    }
}

/// Last-writer-wins register.
///
/// Timestamp is compared first; DeviceId provides a deterministic
/// tie-breaker when timestamps are equal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct LwwVersion<T> {
    value: T,
    timestamp: u64,
    device: DeviceId,
}

impl<T> LwwVersion<T> {
    fn key(&self) -> (u64, DeviceId) {
        (self.timestamp, self.device)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LWWRegister<T> {
    version: Option<LwwVersion<T>>,
}

impl<T> Default for LWWRegister<T> {
    fn default() -> Self {
        Self { version: None }
    }
}

impl<T: Clone> LWWRegister<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, value: T, timestamp: u64, device: DeviceId) {
        let incoming = LwwVersion {
            value,
            timestamp,
            device,
        };

        let should_replace = self
            .version
            .as_ref()
            .is_none_or(|current| incoming.key() > current.key());

        if should_replace {
            self.version = Some(incoming);
        }
    }

    pub fn value(&self) -> Option<&T> {
        self.version.as_ref().map(|version| &version.value)
    }

    pub fn timestamp(&self) -> Option<u64> {
        self.version.as_ref().map(|version| version.timestamp)
    }

    pub fn merge(&mut self, other: &Self) {
        if let Some(incoming) = &other.version {
            let should_replace = self
                .version
                .as_ref()
                .is_none_or(|current| incoming.key() > current.key());

            if should_replace {
                self.version = Some(incoming.clone());
            }
        }
    }
}

/// A single causally identified value in a multi-value register.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct MVVersion<T> {
    dot: Dot,
    context: VectorClock,
    value: T,
}

/// Multi-value register.
///
/// Causally superseded values are removed.
/// Concurrent values are retained until a later write observes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MVRegister<T> {
    clock: VectorClock,
    versions: Vec<MVVersion<T>>,
}

impl<T> Default for MVRegister<T> {
    fn default() -> Self {
        Self {
            clock: VectorClock::new(),
            versions: Vec::new(),
        }
    }
}

impl<T: Clone> MVRegister<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write(&mut self, value: T, device: DeviceId) -> Result<(), CrdtError> {
        // Capture causal dependencies before creating the new event.
        let context = self.clock.clone();

        let counter = self.clock.tick(device)?;

        let version = MVVersion {
            dot: Dot { device, counter },
            context,
            value,
        };

        self.versions.push(version);
        self.prune_observed_versions();

        Ok(())
    }

    fn prune_observed_versions(&mut self) {
        let versions = self.versions.clone();

        self.versions.retain(|candidate| {
            !versions.iter().any(|other| {
                other.dot != candidate.dot
                    && other.context.get(&candidate.dot.device) >= candidate.dot.counter
            })
        });

        // Canonical ordering makes equivalent states structurally equal.
        self.versions.sort_by_key(|version| version.dot);
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.versions.iter().map(|version| &version.value)
    }

    pub fn conflict_count(&self) -> usize {
        self.versions.len()
    }

    pub fn clock(&self) -> &VectorClock {
        &self.clock
    }

    pub fn merge(&mut self, other: &Self) {
        self.clock.merge(&other.clock);

        for incoming in &other.versions {
            let exists = self
                .versions
                .iter()
                .any(|current| current.dot == incoming.dot);

            if !exists {
                self.versions.push(incoming.clone());
            }
        }

        self.prune_observed_versions();
    }
}

pub mod experimental;

/// Convenient public exports.
pub mod prelude {
    pub use crate::{CrdtError, GCounter, LWWRegister, MVRegister, ORSet, PNCounter};
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> DeviceId {
        DeviceId::new()
    }

    #[test]
    fn g_counter_increments() {
        let id = device();
        let mut counter = GCounter::new();

        counter.increment(id).unwrap();
        counter.increment(id).unwrap();

        assert_eq!(counter.value().unwrap(), 2);
    }

    #[test]
    fn g_counter_merge_is_idempotent() {
        let id = device();
        let mut a = GCounter::new();
        a.increment(id).unwrap();

        let mut b = a.clone();
        a.merge(&b);
        b.merge(&a);

        assert_eq!(a, b);
        assert_eq!(a.value().unwrap(), 1);
    }

    #[test]
    fn g_counter_merge_combines_devices() {
        let mut a = GCounter::new();
        let mut b = GCounter::new();

        a.increment(device()).unwrap();
        b.increment(device()).unwrap();

        a.merge(&b);

        assert_eq!(a.value().unwrap(), 2);
    }

    #[test]
    fn pn_counter_supports_increment_and_decrement() {
        let id = device();
        let mut counter = PNCounter::new();

        counter.increment(id).unwrap();
        counter.increment(id).unwrap();
        counter.decrement(id).unwrap();

        assert_eq!(counter.value().unwrap(), 1);
    }

    #[test]
    fn pn_counter_merge_is_idempotent() {
        let id = device();
        let mut a = PNCounter::new();
        a.increment(id).unwrap();

        let b = a.clone();
        a.merge(&b);

        assert_eq!(a, b);
        assert_eq!(a.value().unwrap(), 1);
    }

    #[test]
    fn or_set_add_and_remove() {
        let id = device();
        let mut set = ORSet::new();

        set.add("mesh".to_string(), id).unwrap();
        assert!(set.contains(&"mesh".to_string()));

        set.remove(&"mesh".to_string());
        assert!(!set.contains(&"mesh".to_string()));
    }

    #[test]
    fn or_set_preserves_concurrent_addition() {
        let mut a = ORSet::new();
        let mut b = ORSet::new();

        a.add("mesh".to_string(), device()).unwrap();

        // B starts from the empty state and adds concurrently.
        b.add("mesh".to_string(), device()).unwrap();

        a.remove(&"mesh".to_string());
        a.merge(&b);

        assert!(a.contains(&"mesh".to_string()));
    }

    #[test]
    fn or_set_merge_is_idempotent() {
        let mut a = ORSet::new();
        a.add("mesh".to_string(), device()).unwrap();

        let b = a.clone();
        a.merge(&b);

        assert_eq!(a, b);
        assert_eq!(a.len(), 1);
    }

    #[test]
    fn lww_register_uses_timestamp() {
        let mut register = LWWRegister::new();

        register.set("old", 10, device());
        register.set("new", 20, device());

        assert_eq!(register.value(), Some(&"new"));
    }

    #[test]
    fn lww_register_merge_is_commutative() {
        let mut a = LWWRegister::new();
        let mut b = LWWRegister::new();

        a.set("A", 10, device());
        b.set("B", 20, device());

        let mut left = a.clone();
        left.merge(&b);

        let mut right = b.clone();
        right.merge(&a);

        assert_eq!(left, right);
        assert_eq!(left.value(), Some(&"B"));
    }

    #[test]
    fn mv_register_keeps_concurrent_values() {
        let mut a = MVRegister::new();
        let mut b = MVRegister::new();

        a.write("A", device()).unwrap();
        b.write("B", device()).unwrap();

        a.merge(&b);

        assert_eq!(a.conflict_count(), 2);
    }

    #[test]
    fn mv_register_new_write_resolves_observed_conflicts() {
        let mut a = MVRegister::new();
        let mut b = MVRegister::new();

        let device_a = device();

        a.write("A", device_a).unwrap();
        b.write("B", device()).unwrap();

        a.merge(&b);

        assert_eq!(a.conflict_count(), 2);

        a.write("resolved", device_a).unwrap();

        assert_eq!(a.conflict_count(), 1);
        assert_eq!(a.values().next(), Some(&"resolved"));
    }

    #[test]
    fn mv_register_merge_is_idempotent() {
        let mut a = MVRegister::new();
        a.write("value", device()).unwrap();

        let b = a.clone();
        a.merge(&b);

        assert_eq!(a, b);
        assert_eq!(a.conflict_count(), 1);
    }
}

pub mod anti_entropy;
pub mod causal;
pub mod sync_engine;

pub use anti_entropy::{AntiEntropy, SyncDelta};
pub use causal::{CausalDelivery, PendingOperations};
pub use sync_engine::{SyncEngine, SyncError, SyncReport};

#[cfg(test)]
mod sync_engine_tests;

#[cfg(test)]
mod persistent_sync_tests;

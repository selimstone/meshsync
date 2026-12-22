pub mod anti_entropy;
pub mod sync_engine;

pub use anti_entropy::{AntiEntropy, SyncDelta};
pub use sync_engine::{SyncEngine, SyncError, SyncReport};
pub mod causal;
#[cfg(test)]
mod sync_engine_tests;

pub use causal::{CausalDelivery, PendingOperations};

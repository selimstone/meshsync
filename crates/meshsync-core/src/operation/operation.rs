use crate::{DeviceId, OperationId, VectorClock, VectorClockError};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    pub id: OperationId,
    pub origin: DeviceId,
    pub timestamp: u64,
    pub key: String,
    pub value: Vec<u8>,
    pub causal_context: VectorClock,
}

impl Operation {
    pub fn new(
        origin: DeviceId,
        key: impl Into<String>,
        value: impl Into<Vec<u8>>,
        clock: &mut VectorClock,
    ) -> Result<Self, VectorClockError> {
        clock.tick(origin)?;

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        Ok(Self {
            id: OperationId::new(),
            origin,
            timestamp,
            key: key.into(),
            value: value.into(),
            causal_context: clock.clone(),
        })
    }
}

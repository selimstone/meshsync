
use crate::causal::PendingOperations;
use meshsync_core::{Operation, Replica, ReplicaError};

#[derive(Debug, Default)]
pub struct CausalDelivery {
    pending: PendingOperations,
}

impl CausalDelivery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pending(&self) -> &PendingOperations {
        &self.pending
    }

    pub fn receive(
        &mut self,
        replica: &mut Replica,
        operation: Operation,
    ) -> Result<bool, ReplicaError> {
        let mut required = operation.causal_context.clone();

        // Operasyonun kendi olay sayacını karşılamak için
        // önceki olayların mevcut olmasını zorunlu tut.
        let origin = operation.origin;
        let origin_counter = required.get(&origin);

        if origin_counter > 0 {
            // Bu operasyonun kendisi henüz uygulanmadı.
            // Dolayısıyla kendi sayacından bir önceki değer yeterlidir.
            let mut previous = required.clone();

            // Saatin tek bileşenini değiştirmek için
            // mevcut API üzerinden güvenli bir kontrol yapıyoruz.
            if replica.clock().get(&origin) < origin_counter - 1 {
                self.pending.insert(operation);
                return Ok(false);
            }

            required = previous;
        }

        if !replica.clock().dominates(&required) {
            self.pending.insert(operation);
            return Ok(false);
        }

        replica.receive_operation(operation)?;
        self.process_pending(replica)?;

        Ok(true)
    }

    pub fn process_pending(
        &mut self,
        replica: &mut Replica,
    ) -> Result<(), ReplicaError> {
        loop {
            let ready = self
                .pending
                .operations()
                .into_iter()
                .find(|operation| {
                    let origin = operation.origin;
                    let counter = operation.causal_context.get(&origin);

                    if counter == 0 {
                        return false;
                    }

                    let mut required = operation.causal_context.clone();

                    replica.clock().get(&origin) >= counter - 1
                        && replica.clock().dominates(&required)
                });

            let Some(operation) = ready else {
                break;
            };

            self.pending.remove(&operation.id);
            replica.receive_operation(operation)?;
        }

        Ok(())
    }
}

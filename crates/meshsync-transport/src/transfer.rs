use crate::connection::QuicConnection;
use crate::error::{Result, TransportError};
use crate::protocol::WireMessage;
use meshsync_core::OperationId;
use meshsync_storage::{SqliteStorage, StorageError};

pub const MAX_OPERATIONS_PER_TRANSFER: u64 = 1_000_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransferReport {
    pub operations_processed: usize,
    pub operations_stored: usize,
    pub duplicates_skipped: usize,
}

/// Sends the source SQLite operation log to the connected peer.
/// The receiver must concurrently call `receive_store` on the same QUIC connection.
pub async fn send_store(
    connection: &QuicConnection,
    source: &SqliteStorage,
) -> Result<TransferReport> {
    let operations = source.list_operations()?;
    let operation_count = operations.len() as u64;
    if operation_count > MAX_OPERATIONS_PER_TRANSFER {
        return Err(TransportError::TransferLimitExceeded {
            actual: operation_count,
            maximum: MAX_OPERATIONS_PER_TRANSFER,
        });
    }

    let transfer_id = OperationId::new().to_string();
    connection
        .send_message(&WireMessage::TransferStart {
            transfer_id: transfer_id.clone(),
            operation_count,
        })
        .await?;

    let mut report = TransferReport::default();
    for operation in operations {
        let operation_id = operation.id.to_string();
        connection
            .send_message(&WireMessage::Operation(operation))
            .await?;

        match connection.receive_message().await? {
            WireMessage::OperationAck {
                transfer_id: ack_transfer_id,
                operation_id: ack_operation_id,
                duplicate,
            } if ack_transfer_id == transfer_id && ack_operation_id == operation_id => {
                report.operations_processed += 1;
                if duplicate {
                    report.duplicates_skipped += 1;
                } else {
                    report.operations_stored += 1;
                }
            }
            WireMessage::TransferError {
                transfer_id: error_transfer_id,
                reason,
            } if error_transfer_id == transfer_id => {
                return Err(TransportError::RemoteRejected(reason));
            }
            other => {
                return Err(TransportError::UnexpectedMessage(format!(
                    "expected operation acknowledgement, received {other:?}"
                )));
            }
        }
    }

    connection
        .send_message(&WireMessage::TransferComplete { transfer_id })
        .await?;
    Ok(report)
}

/// Receives a SQLite operation-log transfer and persists each accepted operation.
/// Duplicate operation IDs are acknowledged but never written a second time.
pub async fn receive_store(
    connection: &QuicConnection,
    target: &mut SqliteStorage,
) -> Result<TransferReport> {
    let (transfer_id, operation_count) = match connection.receive_message().await? {
        WireMessage::TransferStart {
            transfer_id,
            operation_count,
        } => (transfer_id, operation_count),
        other => {
            return Err(TransportError::UnexpectedMessage(format!(
                "expected transfer start, received {other:?}"
            )));
        }
    };

    if operation_count > MAX_OPERATIONS_PER_TRANSFER {
        let reason = format!(
            "transfer operation limit exceeded: {operation_count} > {MAX_OPERATIONS_PER_TRANSFER}"
        );
        let _ = connection
            .send_message(&WireMessage::TransferError {
                transfer_id,
                reason: reason.clone(),
            })
            .await;
        return Err(TransportError::TransferLimitExceeded {
            actual: operation_count,
            maximum: MAX_OPERATIONS_PER_TRANSFER,
        });
    }

    let mut report = TransferReport::default();
    for _ in 0..operation_count {
        let operation = match connection.receive_message().await? {
            WireMessage::Operation(operation) => operation,
            other => {
                let reason = format!("expected operation, received {other:?}");
                let _ = connection
                    .send_message(&WireMessage::TransferError {
                        transfer_id: transfer_id.clone(),
                        reason: reason.clone(),
                    })
                    .await;
                return Err(TransportError::UnexpectedMessage(reason));
            }
        };

        let operation_id = operation.id.to_string();
        let duplicate = if target.get_operation(&operation.id)?.is_some() {
            true
        } else {
            match target.save_operation(&operation) {
                Ok(()) => false,
                Err(StorageError::DuplicateOperation(_)) => true,
                Err(error) => return Err(error.into()),
            }
        };

        report.operations_processed += 1;
        if duplicate {
            report.duplicates_skipped += 1;
        } else {
            report.operations_stored += 1;
        }

        connection
            .send_message(&WireMessage::OperationAck {
                transfer_id: transfer_id.clone(),
                operation_id,
                duplicate,
            })
            .await?;
    }

    match connection.receive_message().await? {
        WireMessage::TransferComplete {
            transfer_id: completed_id,
        } if completed_id == transfer_id => Ok(report),
        other => Err(TransportError::UnexpectedMessage(format!(
            "expected transfer completion, received {other:?}"
        ))),
    }
}

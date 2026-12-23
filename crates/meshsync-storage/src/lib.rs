use meshsync_core::{Operation, OperationId};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

const SCHEMA_VERSION: i64 = 1;

/// SQLite-backed persistent operation storage.
pub struct SqliteStorage {
    connection: Connection,
}

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Operation already exists: {0}")]
    DuplicateOperation(String),

    #[error("Unsupported database schema version: {0}")]
    UnsupportedSchemaVersion(i64),

    #[error("Invalid operation count returned by SQLite")]
    InvalidOperationCount,
}

impl SqliteStorage {
    /// Opens or creates a persistent SQLite database.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    /// Creates an in-memory SQLite database.
    pub fn in_memory() -> Result<Self, StorageError> {
        let connection = Connection::open_in_memory()?;
        Self::from_connection(connection)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, StorageError> {
        connection.busy_timeout(Duration::from_secs(5))?;

        connection.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            ",
        )?;

        Self::migrate(&mut connection)?;

        Ok(Self { connection })
    }

    fn migrate(connection: &mut Connection) -> Result<(), StorageError> {
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if version > SCHEMA_VERSION {
            return Err(StorageError::UnsupportedSchemaVersion(version));
        }

        if version == 0 {
            let transaction = connection.transaction()?;

            transaction.execute_batch(
                "
                CREATE TABLE operations (
                    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
                    id TEXT NOT NULL UNIQUE,
                    origin TEXT NOT NULL,
                    timestamp TEXT NOT NULL,
                    operation_key TEXT NOT NULL,
                    value BLOB NOT NULL,
                    causal_context TEXT NOT NULL,
                    payload TEXT NOT NULL
                );

                CREATE INDEX idx_operations_origin
                    ON operations(origin);

                CREATE INDEX idx_operations_key
                    ON operations(operation_key);

                PRAGMA user_version = 1;
                ",
            )?;

            transaction.commit()?;
        }

        Ok(())
    }

    /// Persists an operation.
    ///
    /// Returns DuplicateOperation if its ID already exists.
    pub fn save_operation(&self, operation: &Operation) -> Result<(), StorageError> {
        let id = operation.id.to_string();
        let origin = operation.origin.to_string();
        let timestamp = operation.timestamp.to_string();

        let causal_context = serde_json::to_string(&operation.causal_context)?;

        let payload = serde_json::to_string(operation)?;

        let changed = self.connection.execute(
            "
            INSERT OR IGNORE INTO operations
                (id, origin, timestamp, operation_key, value,
                 causal_context, payload)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
            params![
                id,
                origin,
                timestamp,
                operation.key,
                operation.value,
                causal_context,
                payload
            ],
        )?;

        if changed == 0 {
            return Err(StorageError::DuplicateOperation(id));
        }

        Ok(())
    }

    /// Retrieves an operation by its ID.
    pub fn get_operation(&self, id: &OperationId) -> Result<Option<Operation>, StorageError> {
        let payload: Option<String> = self
            .connection
            .query_row(
                "SELECT payload FROM operations WHERE id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .optional()?;

        payload
            .map(|json| serde_json::from_str(&json).map_err(StorageError::from))
            .transpose()
    }

    /// Returns all operations in insertion order.
    pub fn list_operations(&self) -> Result<Vec<Operation>, StorageError> {
        let mut statement = self
            .connection
            .prepare("SELECT payload FROM operations ORDER BY sequence ASC")?;

        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

        let mut operations = Vec::new();

        for row in rows {
            let payload = row?;
            let operation: Operation = serde_json::from_str(&payload)?;
            operations.push(operation);
        }

        Ok(operations)
    }

    /// Returns a bounded page of operations in insertion order.
    /// Use this for network transfers instead of loading the complete log into memory.
    pub fn list_operations_page(
        &self,
        offset: u64,
        limit: usize,
    ) -> Result<Vec<Operation>, StorageError> {
        let offset = i64::try_from(offset).map_err(|_| StorageError::InvalidOperationCount)?;
        let limit = i64::try_from(limit).map_err(|_| StorageError::InvalidOperationCount)?;
        if limit <= 0 {
            return Ok(Vec::new());
        }

        let mut statement = self
            .connection
            .prepare("SELECT payload FROM operations ORDER BY sequence ASC LIMIT ?1 OFFSET ?2")?;
        let rows = statement.query_map(params![limit, offset], |row| row.get::<_, String>(0))?;
        let mut operations = Vec::new();
        for row in rows {
            let payload = row?;
            operations.push(serde_json::from_str(&payload)?);
        }
        Ok(operations)
    }
    /// Returns the number of stored operations.
    pub fn operation_count(&self) -> Result<u64, StorageError> {
        let count: i64 =
            self.connection
                .query_row("SELECT COUNT(*) FROM operations", [], |row| row.get(0))?;

        u64::try_from(count).map_err(|_| StorageError::InvalidOperationCount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meshsync_core::{DeviceId, VectorClock};

    fn create_operation(
        device: DeviceId,
        clock: &mut VectorClock,
        key: &str,
        value: &[u8],
    ) -> Operation {
        Operation::new(device, key, value.to_vec(), clock).unwrap()
    }

    #[test]
    fn saves_and_reads_operation() {
        let storage = SqliteStorage::in_memory().unwrap();

        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = create_operation(device, &mut clock, "user/name", b"Selim");

        storage.save_operation(&operation).unwrap();

        let loaded = storage.get_operation(&operation.id).unwrap().unwrap();

        assert_eq!(loaded, operation);
    }

    #[test]
    fn rejects_duplicate_operation_ids() {
        let storage = SqliteStorage::in_memory().unwrap();

        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = create_operation(device, &mut clock, "user/name", b"Selim");

        storage.save_operation(&operation).unwrap();

        let result = storage.save_operation(&operation);

        assert!(matches!(result, Err(StorageError::DuplicateOperation(_))));

        assert_eq!(storage.operation_count().unwrap(), 1);
    }

    #[test]
    fn preserves_operations_in_insertion_order() {
        let storage = SqliteStorage::in_memory().unwrap();

        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let first = create_operation(device, &mut clock, "key/1", b"one");

        let second = create_operation(device, &mut clock, "key/2", b"two");

        storage.save_operation(&first).unwrap();
        storage.save_operation(&second).unwrap();

        let operations = storage.list_operations().unwrap();

        assert_eq!(operations.len(), 2);
        assert_eq!(operations[0], first);
        assert_eq!(operations[1], second);
    }

    #[test]
    fn preserves_data_after_database_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let database_path = directory.path().join("meshsync.db");

        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = create_operation(device, &mut clock, "user/name", b"Selim");

        {
            let storage = SqliteStorage::open(&database_path).unwrap();
            storage.save_operation(&operation).unwrap();

            assert_eq!(storage.operation_count().unwrap(), 1);
        }

        {
            let storage = SqliteStorage::open(&database_path).unwrap();

            let loaded = storage.get_operation(&operation.id).unwrap().unwrap();

            assert_eq!(loaded, operation);
            assert_eq!(storage.operation_count().unwrap(), 1);
        }
    }

    #[test]
    fn lists_operations_in_bounded_pages_without_gaps() {
        let storage = SqliteStorage::in_memory().unwrap();
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let first = create_operation(device, &mut clock, "page/1", b"one");
        let second = create_operation(device, &mut clock, "page/2", b"two");
        let third = create_operation(device, &mut clock, "page/3", b"three");
        storage.save_operation(&first).unwrap();
        storage.save_operation(&second).unwrap();
        storage.save_operation(&third).unwrap();

        assert_eq!(
            storage.list_operations_page(0, 2).unwrap(),
            vec![first, second]
        );
        assert_eq!(storage.list_operations_page(2, 2).unwrap(), vec![third]);
        assert!(storage.list_operations_page(3, 2).unwrap().is_empty());
    }
    #[test]
    fn returns_none_for_unknown_operation() {
        let storage = SqliteStorage::in_memory().unwrap();
        let unknown_id = OperationId::new();

        assert!(storage.get_operation(&unknown_id).unwrap().is_none());
    }

    #[test]
    fn handles_empty_database() {
        let storage = SqliteStorage::in_memory().unwrap();

        assert_eq!(storage.operation_count().unwrap(), 0);
        assert!(storage.list_operations().unwrap().is_empty());
    }
}

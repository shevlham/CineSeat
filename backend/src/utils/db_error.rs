//! Mengenali error MySQL tertentu (berdasarkan nomor error) untuk dipetakan ke respons API.

use sqlx::mysql::MySqlDatabaseError;

pub const ER_DUP_ENTRY: u16 = 1062;
pub const ER_ROW_IS_REFERENCED: u16 = 1451;
pub const ER_NO_REFERENCED_ROW: u16 = 1452;
pub const ER_LOCK_DEADLOCK: u16 = 1213;

pub fn mysql_errno(err: &sqlx::Error) -> Option<u16> {
    err.as_database_error()
        .and_then(|e| e.try_downcast_ref::<MySqlDatabaseError>())
        .map(MySqlDatabaseError::number)
}

/// Pelanggaran UNIQUE KEY (duplikat).
pub fn is_duplicate(err: &sqlx::Error) -> bool {
    mysql_errno(err) == Some(ER_DUP_ENTRY)
}

/// Baris masih direferensikan oleh FK lain (DELETE ditolak karena RESTRICT).
pub fn is_referenced(err: &sqlx::Error) -> bool {
    mysql_errno(err) == Some(ER_ROW_IS_REFERENCED)
}

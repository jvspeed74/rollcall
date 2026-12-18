#![expect(unused_variables, dead_code, reason = "scaffold")]

use std::path::Path;
use std::time::Duration;

use rollcall_config::paths::StoreDirectory;
use rusqlite::Connection;

use crate::error::StoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Identity {
    Empty,
    Current,
}

fn create_directory(directory: &StoreDirectory) -> Result<(), StoreError> {
    todo!()
}

fn check_header(file: &Path) -> Result<(), StoreError> {
    todo!()
}

fn open_connection(file: &Path) -> Result<Connection, StoreError> {
    todo!()
}

fn configure_connection(connection: &Connection) -> Result<(), StoreError> {
    todo!()
}

fn read_identity(connection: &mut Connection, remaining: Duration) -> Result<Identity, StoreError> {
    todo!()
}

fn create_schema(connection: &mut Connection, deadline: Duration) -> Result<(), StoreError> {
    todo!()
}

fn switch_to_live_mode(connection: &Connection, deadline: Duration) -> Result<(), StoreError> {
    todo!()
}

fn set_ordinary_durability(connection: &Connection) -> Result<(), StoreError> {
    todo!()
}

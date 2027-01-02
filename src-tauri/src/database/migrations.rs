//! Forward-only numbered schema migrations and structural verification.
//!
//! New installations initialize the latest supported schema. Existing supported
//! prior versions upgrade atomically across skipped versions inside one
//! transaction after a verified Safety Backup succeeds.
use super::{quick_check, Failure, Result};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use rusqlite_migration::{Migrations, M};

pub(crate) type SchemaObject = (&'static str, &'static str, &'static str);

pub(crate) const SCHEMA_VERSION: u32 = 1;

const DATABASE_METADATA_SQL: &str = "CREATE TABLE database_metadata (
        singleton INTEGER PRIMARY KEY CHECK(singleton = 1), database_id TEXT NOT NULL,
        database_key_id TEXT NOT NULL, recovery_key_id TEXT NOT NULL,
        encryption_format TEXT NOT NULL, recovery_format TEXT NOT NULL,
        recovery_key BLOB NOT NULL CHECK(length(recovery_key) = 77), recovery_recipient TEXT NOT NULL CHECK(length(recovery_recipient) = 1959),
        recovery_saved INTEGER NOT NULL CHECK(recovery_saved IN (0,1)))";
const AUDIT_EVENTS_SQL: &str = "CREATE TABLE audit_events (id INTEGER PRIMARY KEY, occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        operation TEXT NOT NULL, outcome TEXT NOT NULL, actor TEXT)";
const AUDIT_NO_UPDATE_SQL: &str = "CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END";
const AUDIT_NO_DELETE_SQL: &str = "CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END";

pub(crate) const AUDIT_SCHEMA_OBJECTS: [SchemaObject; 3] = [
    ("audit_events", "table", AUDIT_EVENTS_SQL),
    ("audit_no_update", "trigger", AUDIT_NO_UPDATE_SQL),
    ("audit_no_delete", "trigger", AUDIT_NO_DELETE_SQL),
];

pub(crate) const SCHEMA_OBJECTS: [SchemaObject; 4] = [
    ("database_metadata", "table", DATABASE_METADATA_SQL),
    AUDIT_SCHEMA_OBJECTS[0],
    AUDIT_SCHEMA_OBJECTS[1],
    AUDIT_SCHEMA_OBJECTS[2],
];

pub(crate) const V1_SCHEMA_SQL: &str = concat!(
    "CREATE TABLE database_metadata (
        singleton INTEGER PRIMARY KEY CHECK(singleton = 1), database_id TEXT NOT NULL,
        database_key_id TEXT NOT NULL, recovery_key_id TEXT NOT NULL,
        encryption_format TEXT NOT NULL, recovery_format TEXT NOT NULL,
        recovery_key BLOB NOT NULL CHECK(length(recovery_key) = 77), recovery_recipient TEXT NOT NULL CHECK(length(recovery_recipient) = 1959),
        recovery_saved INTEGER NOT NULL CHECK(recovery_saved IN (0,1)));\n",
    "CREATE TABLE audit_events (id INTEGER PRIMARY KEY, occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        operation TEXT NOT NULL, outcome TEXT NOT NULL, actor TEXT);\n",
    "CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END;\n",
    "CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END"
);

const PRODUCTION_STEPS: [&str; 1] = [V1_SCHEMA_SQL];

pub(crate) struct MigrationPlan<'a> {
    pub target_version: u32,
    pub min_supported_version: u32,
    pub steps: &'a [&'a str],
    pub objects: &'a [SchemaObject],
    pub audit_objects: &'a [SchemaObject],
}

pub(crate) const PRODUCTION_PLAN: MigrationPlan<'static> = MigrationPlan {
    target_version: SCHEMA_VERSION,
    min_supported_version: 1,
    steps: &PRODUCTION_STEPS,
    objects: &SCHEMA_OBJECTS,
    audit_objects: &AUDIT_SCHEMA_OBJECTS,
};

fn validate_plan(plan: &MigrationPlan<'_>) -> Result<()> {
    if plan.target_version == 0
        || plan.min_supported_version == 0
        || plan.min_supported_version > plan.target_version
        || plan.steps.len() != plan.target_version as usize
    {
        return Err(Failure::MigrationFailed);
    }
    let migrations: Vec<M<'_>> = plan.steps.iter().copied().map(M::up).collect();
    Migrations::new(migrations)
        .validate()
        .map_err(|_| Failure::MigrationFailed)
}

pub(crate) fn foreign_key_check(db: &Connection) -> Result<()> {
    let mut statement = db
        .prepare("PRAGMA foreign_key_check")
        .map_err(|_| Failure::MigrationFailed)?;
    let mut rows = statement.query([]).map_err(|_| Failure::MigrationFailed)?;
    if rows.next().map_err(|_| Failure::MigrationFailed)?.is_some() {
        return Err(Failure::MigrationFailed);
    }
    Ok(())
}

pub(crate) fn validate_schema_object(
    db: &Connection,
    (name, kind, expected): SchemaObject,
) -> Result<()> {
    let sql: String = db
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE name=? AND type=?",
            [name, kind],
            |row| row.get(0),
        )
        .map_err(|_| Failure::SchemaUnsupported)?;
    if sql != expected {
        return Err(Failure::SchemaUnsupported);
    }
    Ok(())
}

pub(crate) fn validate_schema_objects(db: &Connection, objects: &[SchemaObject]) -> Result<()> {
    let count: u32 = db
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| Failure::SchemaUnsupported)?;
    if count as usize != objects.len() {
        return Err(Failure::SchemaUnsupported);
    }
    for &object in objects {
        validate_schema_object(db, object)?;
    }
    Ok(())
}

pub(crate) fn validate_schema(db: &Connection) -> Result<()> {
    validate_schema_objects(db, &SCHEMA_OBJECTS)
}

pub(crate) fn audit_schema_valid_for(db: &Connection, audit_objects: &[SchemaObject]) -> bool {
    audit_objects
        .iter()
        .all(|&object| validate_schema_object(db, object).is_ok())
        && matches!(
            db.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE tbl_name='audit_events' AND type='trigger'",
                [],
                |row| row.get::<_, u32>(0),
            ),
            Ok(2)
        )
}

/// Initializes an empty database (user_version 0) to the plan's target version.
pub(crate) fn run_fresh(db: &mut Connection, plan: &MigrationPlan<'_>) -> Result<()> {
    validate_plan(plan)?;
    let migrations: Vec<M<'_>> = plan.steps.iter().copied().map(M::up).collect();
    Migrations::new(migrations)
        .to_latest(db)
        .map_err(|_| Failure::MigrationFailed)?;
    foreign_key_check(db)?;
    validate_schema_objects(db, plan.objects)
}

/// Upgrades an existing database from `current_version` to `plan.target_version`
/// in a single immediate transaction across all skipped versions.
///
/// Any failure drops the transaction without committing, rolling back all DDL,
/// data changes, and `PRAGMA user_version` to `current_version`.
pub(crate) fn run_upgrade(
    db: &mut Connection,
    current_version: u32,
    plan: &MigrationPlan<'_>,
    verify_and_audit: impl FnOnce(&Transaction<'_>) -> Result<()>,
) -> Result<()> {
    validate_plan(plan)?;
    if current_version == 0
        || current_version < plan.min_supported_version
        || current_version > plan.target_version
    {
        return Err(Failure::SchemaUnsupported);
    }
    if current_version == plan.target_version {
        return Ok(());
    }
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| Failure::MigrationFailed)?;
    for version in (current_version + 1)..=plan.target_version {
        let step_sql = plan.steps[(version - 1) as usize];
        tx.execute_batch(step_sql)
            .map_err(|_| Failure::MigrationFailed)?;
        tx.pragma_update(None, "user_version", version)
            .map_err(|_| Failure::MigrationFailed)?;
    }
    foreign_key_check(&tx)?;
    quick_check(&tx).map_err(|_| Failure::MigrationFailed)?;
    validate_schema_objects(&tx, plan.objects).map_err(|_| Failure::MigrationFailed)?;
    verify_and_audit(&tx)?;
    fault_point!("migration_before_commit");
    tx.commit().map_err(|_| Failure::MigrationFailed)?;
    fault_point!("migration_after_commit");
    Ok(())
}

# Database Initializer

A Rust application that initializes a MariaDB database with tables, triggers, and initial data for Yield Sync server.

## Features

- Creates database schema with proper foreign key relationships
- Creates and changes tables through numbered migrations, each run once per database
- Sets up database triggers
- Inserts initial data for industries and sectors
- Supports MariaDB database connections

## Prerequisites

- Rust (latest stable version)
- MariaDB server running
- Database connection credentials

## Configuration

The application reads the database connection from an environment variable (a `.env` file works too):

```
APP__DATABASE__URL=mysql://user:password@host:3306
```

It exits with an error if `APP__DATABASE__URL` is not set. The `mysql://` scheme is correct for MariaDB.

## Usage

This should only execute once per commit on railway.

## How a run works

Each run, in order:

1. **Migrations** (`src/yield_sync_v1/migrations/`): each one runs once. The `schema_migration` table records which
   ones have run, so a run only applies the new ones.
2. **Triggers, procedures and views**: dropped and recreated every run, so editing one is enough.
3. **Initial data** (`initial_data.rs`): runs every run. Use `INSERT IGNORE` or `ON DUPLICATE KEY UPDATE`.

## Changing a table

Never edit a migration that has been deployed. The database has already run it and won't run it again, so the edit
would only reach new databases.

Instead, add a migration:

1. Create `src/yield_sync_v1/migrations/m0002_add_filing_unit.rs` (next number, short name) with the statements:

   ```rust
   pub static M0002_ADD_FILING_UNIT: &[&'static str] = &[
   	r#"ALTER TABLE filing ADD COLUMN IF NOT EXISTS unit VARCHAR(32) NULL"#,
   ];
   ```

2. Add it to the end of `all_migrations()` in `src/yield_sync_v1/migrations/mod.rs`:

   ```rust
   Migration {
   	name: "0002_add_filing_unit",
   	statements: M0002_ADD_FILING_UNIT.to_vec(),
   },
   ```

Write statements so they can run twice (`IF NOT EXISTS`, `IF EXISTS`). MariaDB commits each schema change as it runs,
so if statement 3 of 4 fails, the next run starts that migration again from statement 1.

Names must stay unique and in order, or the run stops with an error. Don't rename or reorder a migration once it has
been deployed.


# Database Initializer

A Rust application that initializes a MariaDB database with tables, triggers, and initial data for Yield Sync server.

## Features

- Creates database schema with proper foreign key relationships
- Keeps tables whose data can't be pulled again, and changes them only through numbered migrations
- Drops and recreates the tables whose data is pulled from outside (SEC, Massive) when their schema changes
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

## How a run works

The tables are split into two groups.

**Preserved tables** hold data that can't be pulled again: users, portfolios, positions, assets, securities,
cryptocurrencies, candles, industries and sectors. They are never dropped. Each change to them is a numbered migration
in `src/yield_sync_v1/migrations/`, and the `schema_migration` table records which ones have run, so each runs once.

**Rebuilt tables** hold data pulled from outside: the SEC filing tables, `security_profile`, `sec_submission_file_hash`,
`security_exchange_ticker` and the Massive estimates. They live in `src/yield_sync_v1/rebuilt_tables/`. Each run hashes
their `CREATE TABLE` statements and compares the hash with the one stored in `schema_fingerprint`. If it matches, they
are left alone. If it differs (or none is stored yet), they are all dropped and created again, empty, and the
synchronizers pull the data again.

Triggers, procedures, views and seed data are then applied as before.

## Changing a table

- **Preserved table:** add `migrations/m0002_<name>.rs` (next number) with the `ALTER TABLE` statements and append it
  to `all_migrations()`. Never edit a migration that has been deployed.
- **Rebuilt table:** edit its `CREATE TABLE` directly. A new rebuilt table also needs a line in `DROP_REBUILT_TABLES`,
  children before parents.

## Usage

This should only execute once per commit on railway.

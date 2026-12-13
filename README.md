# Database Initializer

A Rust application that initializes a MariaDB database with tables, triggers, and initial data for Yield Sync server.

## Features

- Creates database schema with proper foreign key relationships
- Executes SQL commands in correct order (level 0-4 tables based on dependencies)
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

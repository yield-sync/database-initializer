# Database Initializer

A Rust application that initializes a MariaDB database with tables, triggers, and initial data for Yield Sync server.

## Features

- Creates database schema with proper foreign key relationships
- Executes SQL commands in correct order (level 0-3 tables based on dependencies)
- Sets up database triggers
- Inserts initial data for industries and sectors
- Supports MariaDB database connections

## Prerequisites

- Rust (latest stable version)
- MariaDB server running
- Database connection credentials

## Configuration

The application uses environment variables for database connection:

```
DATABASE_URL=<insert value here>
```

If `DATABASE_URL` is not set, it defaults to:
```
mysql://root:password@localhost:3306
```

## Usage

This should only execute once per commit on railway.

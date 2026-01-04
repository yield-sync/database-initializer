# Database Initializer

A Rust application that initializes a MySQL database with tables, triggers, and initial data for the YieldSync v1 application.

## Features

- Creates database schema with proper foreign key relationships
- Executes SQL commands in correct order (level 0-3 tables based on dependencies)
- Sets up database triggers
- Inserts initial data for industries and sectors
- Supports MySQL database connections

## Prerequisites

- Rust (latest stable version)
- MySQL server running
- Database connection credentials

## Configuration

The application uses environment variables for database connection:

```bash
export DATABASE_URL="mysql://username:password@localhost:3306"
```

If `DATABASE_URL` is not set, it defaults to:
```
mysql://root:password@localhost:3306
```

## Usage

1. Clone the repository and navigate to the project directory
2. Set your database connection URL (optional - defaults provided)
3. Run the application:

```bash
cargo run
```

The application will:
1. Connect to your MySQL server
2. Create the `yield_sync_v1` database if it doesn't exist
3. Create all tables in proper dependency order:
   - Level 0: Base tables with no foreign keys (industry, user, etc.)
   - Level 1: Tables with foreign keys to level 0 (asset, portfolio, etc.)
   - Level 2: Tables with foreign keys to level 1 (asset_candle, cryptocurrency, etc.)
   - Level 3: Tables with foreign keys to level 2 (cryptocurrency_platform, security_earnings)
4. Create database triggers for data validation
5. Insert initial data for industries and sectors

## Database Schema

The application creates a comprehensive database schema for financial asset management including:

- **User Management**: User accounts, verification, and recovery
- **Asset Management**: Securities, cryptocurrencies, and asset data
- **Portfolio Management**: User portfolios and asset allocations
- **Market Data**: Asset candles and pricing information
- **Reference Data**: Industries, sectors, and classifications

## Error Handling

The application includes comprehensive error handling and will:
- Report connection issues
- Show progress for each step of database creation
- Stop execution if any SQL command fails
- Provide detailed error messages for troubleshooting

## Building

To build the application:

```bash
cargo build --release
```

## Dependencies

- `mysql`: MySQL database driver
- `serde`: Serialization framework
- `serde_json`: JSON serialization support

## Troubleshooting

### Common Issues

#### Connection Refused
```
Failed to get database connection: Io(Os { code: 111, kind: ConnectionRefused, message: "Connection refused" })
```
**Solution**: Ensure MySQL server is running on the specified host and port.

#### Access Denied
```
Failed to get database connection: MySqlError { ERROR 1045 (28000): Access denied for user 'root'@'localhost' (using password: YES) }
```
**Solution**: Check your username and password in the DATABASE_URL. Ensure the user has sufficient privileges.

#### Database Creation Permission
```
Failed to create database 'yield_sync_v1': MySqlError { ERROR 1044 (42000): Access denied for user 'user'@'%' to database 'yield_sync_v1' }
```
**Solution**: Ensure your MySQL user has CREATE privileges. You can grant them with:
```sql
GRANT CREATE ON *.* TO 'your_user'@'localhost';
FLUSH PRIVILEGES;
```

#### Table Already Exists
The application uses `CREATE TABLE IF NOT EXISTS` and `INSERT IGNORE` statements, so it's safe to run multiple times. Existing tables and data will not be affected.

#### Docker MySQL Setup
If using Docker, ensure the container is running and accessible:
```bash
# Start MySQL container
docker run --name mysql-db \
  -e MYSQL_ROOT_PASSWORD=rootpassword \
  -e MYSQL_DATABASE=testdb \
  -p 3306:3306 \
  -d mysql:8.0

# Check if running
docker ps

# Connect to verify
docker exec -it mysql-db mysql -u root -p
```

### Debug Mode

For more detailed error information, you can run with Rust's debug output:
```bash
RUST_LOG=debug cargo run
```

### Manual Database Verification

After running the initializer, you can verify the database was created correctly:
```sql
USE yield_sync_v1;
SHOW TABLES;
DESCRIBE user;
SELECT COUNT(*) FROM industry;
SELECT COUNT(*) FROM sector;
```

Expected results:
- 15 tables should be created
- 95+ industries should be inserted
- 14+ sectors should be inserted
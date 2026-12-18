mod database_builder;
mod yield_sync_v1;

use dotenvy::dotenv;
use mysql;
use mysql::prelude::*;
use sha2::Digest;
use sha2::Sha256;
use std::env;

use database_builder::DatabaseBuilder;
use yield_sync_v1::YieldSyncV1;

use crate::database_builder::DatabaseDefinition;


fn main() -> Result<(), Box<dyn std::error::Error>>
{
	dotenv().ok();


	let yield_sync_v1: YieldSyncV1 = DatabaseBuilder::new();


	let database_definition: DatabaseDefinition = yield_sync_v1.database_definition();

	println!("Establishing connection to database..");

	let database_url = env::var("APP__DATABASE__URL").map_err(
		|_| "APP__DATABASE__URL environment variable not set"
	)?;

	println!("Connecting to database at: {}", database_url.split('@').last().unwrap_or("unknown host"));

	let pool = mysql::Pool::new(database_url.as_str()).map_err(|e| format!("Failed to create connection pool: {}", e))?;

	let mut db_connection = pool.get_conn().map_err(|e| format!("Failed to get database connection: {}", e))?;

	println!("Building Database Name: {}", database_definition.database_name);
	println!("Migrations: {}", database_definition.migrations.len());
	println!("Rebuilt tables: {}", database_definition.rebuilt_tables.len());
	println!("Triggers: {}", database_definition.triggers.len());
	println!("Initial Data Scripts: {}", database_definition.initial_data.len());

	// Create database if it doesn't exist
	println!("Creating database: {}", database_definition.database_name);

	db_connection.query_drop(format!("CREATE DATABASE IF NOT EXISTS {}", database_definition.database_name)).map_err(
		|e| format!("Failed to create database '{}': {}", database_definition.database_name, e)
	)?;

	db_connection.query_drop(format!("USE {}", database_definition.database_name)).map_err(
		|e| format!("Failed to select database '{}': {}", database_definition.database_name, e)
	)?;


	println!("MIGRATIONS (preserved tables)..");

	for i in 1..database_definition.migrations.len()
	{
		if database_definition.migrations[i - 1].name >= database_definition.migrations[i].name
		{
			return Err(format!(
				"Migration names must be unique and in order: '{}' comes before '{}'",
				database_definition.migrations[i - 1].name,
				database_definition.migrations[i].name,
			).into());
		}
	}

	db_connection.query_drop(
		r#"
			CREATE TABLE IF NOT EXISTS schema_migration (
				name VARCHAR(255) NOT NULL PRIMARY KEY,
				applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
			)
		"#
	).map_err(
		|e| format!("Failed to create schema_migration table: {}", e)
	)?;

	let applied_migration_names: Vec<String> = db_connection.query("SELECT name FROM schema_migration").map_err(
		|e| format!("Failed to read schema_migration: {}", e)
	)?;

	for applied_migration_name in &applied_migration_names
	{
		let known: bool = database_definition.migrations.iter().any(
			|migration| migration.name == applied_migration_name.as_str()
		);

		if !known
		{
			println!(
				"\tWARNING: the database ran migration '{}', which this code doesn't have",
				applied_migration_name,
			);
		}
	}

	for migration in &database_definition.migrations
	{
		let applied: bool = applied_migration_names.iter().any(
			|applied_migration_name| applied_migration_name.as_str() == migration.name
		);

		if applied
		{
			println!("\t{}: already applied", migration.name);

			continue;
		}

		println!("\t{}: applying {} statements..", migration.name, migration.statements.len());

		for (i, sql) in migration.statements.iter().enumerate()
		{
			db_connection.query_drop(sql).map_err(
				|e| format!(
					"Migration {} failed at statement {}/{}: {}",
					migration.name,
					i + 1,
					migration.statements.len(),
					e,
				)
			)?;
		}

		db_connection.exec_drop("INSERT INTO schema_migration (name) VALUES (?)", (migration.name,)).map_err(
			|e| format!("Failed to record migration {}: {}", migration.name, e)
		)?;
	}

	println!("REBUILT TABLES (data pulled from outside)..");

	db_connection.query_drop(
		r#"
			CREATE TABLE IF NOT EXISTS schema_fingerprint (
				name VARCHAR(64) NOT NULL PRIMARY KEY,
				fingerprint CHAR(64) NOT NULL,
				updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
			)
		"#
	).map_err(
		|e| format!("Failed to create schema_fingerprint table: {}", e)
	)?;

	let mut hasher = Sha256::new();

	for sql in &database_definition.rebuilt_tables
	{
		hasher.update(sql.as_bytes());
		hasher.update(b"\0");
	}

	let fingerprint: String = format!("{:x}", hasher.finalize());

	let stored_fingerprint: Option<String> = db_connection.query_first(
		"SELECT fingerprint FROM schema_fingerprint WHERE name = 'rebuilt_tables'"
	).map_err(
		|e| format!("Failed to read schema_fingerprint: {}", e)
	)?;

	if stored_fingerprint.as_deref() == Some(fingerprint.as_str())
	{
		println!("\tunchanged, keeping data");
	}
	else
	{
		match stored_fingerprint
		{
			Some(_) => println!("\tschema changed: dropping and recreating them (data must be pulled again)"),
			None => println!("\tno fingerprint recorded yet: dropping and recreating them (data must be pulled again)"),
		}

		for sql in &database_definition.drop_rebuilt_tables
		{
			db_connection.query_drop(sql).map_err(|e| format!("Failed to run '{}': {}", sql, e))?;
		}

		for (i, sql) in database_definition.rebuilt_tables.iter().enumerate()
		{
			db_connection.query_drop(sql).map_err(
				|e| format!(
					"Failed to create rebuilt table {}/{}: {}",
					i + 1,
					database_definition.rebuilt_tables.len(),
					e,
				)
			)?;
		}

		db_connection.exec_drop(
			r#"
				INSERT INTO schema_fingerprint (name, fingerprint)
				VALUES ('rebuilt_tables', ?)
				ON DUPLICATE KEY UPDATE fingerprint = VALUES(fingerprint)
			"#,
			(&fingerprint,),
		).map_err(
			|e| format!("Failed to record schema_fingerprint: {}", e)
		)?;

		println!("\trebuilt {} tables", database_definition.rebuilt_tables.len());
	}

	// Execute triggers
	println!("TRIGGER SQL Commands..");

	for (i, sql) in database_definition.triggers.iter().enumerate()
	{
		println!("\t{}/{}", i + 1, database_definition.triggers.len());

		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to create trigger {}/{}: {}", i + 1, database_definition.triggers.len(), e)
		)?;
	}

	// Execute stored procedures
	println!("PROCEDURE SQL Commands..");

	for (i, sql) in database_definition.procedures.iter().enumerate()
	{
		println!("\t{}/{}", i + 1, database_definition.procedures.len());

		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to create procedure {}/{}: {}", i + 1, database_definition.procedures.len(), e)
		)?;
	}

	// Execute views
	println!("VIEW SQL commands..");

	// Execute view creations by level
	for (level, views) in database_definition.views.iter().enumerate()
	{
		println!("Executing level {} SQL commands..", level);

		for (i, sql) in views.iter().enumerate()
		{
			println!("\tExecuting {}/{}: ", i + 1, views.len());

			db_connection.query_drop(sql).map_err(
				|e| format!(
					"Failed to execute CREATE VIEW SQL command {}/{}: {}",
					i + 1,
					views.len(),
					e
				)
			)?;
		}
	}

	// Execute initial data scripts
	println!("Inserting initial data..");

	for (i, sql) in database_definition.initial_data.iter().enumerate()
	{
		println!("\tExecuting initial data script {}/{}", i + 1, database_definition.initial_data.len());
		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to insert initial data {}/{}: {}", i + 1, database_definition.initial_data.len(), e)
		)?;
	}

	println!("Database initialization completed.");

	return Ok(())
}

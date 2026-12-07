mod database_builder;
mod yield_sync_v1;

use dotenvy::dotenv;
use mysql;
use mysql::prelude::*;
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

	let database_url = env::var("APP__DATABASE__URL").unwrap_or_else(
		|_| "mysql://root:password@localhost:3306".to_string()
	);

	println!("Connecting to database at: {}", database_url.split('@').last().unwrap_or("unknown host"));

	let pool = mysql::Pool::new(database_url.as_str()).map_err(|e| format!("Failed to create connection pool: {}", e))?;

	let mut db_connection = pool.get_conn().map_err(|e| format!("Failed to get database connection: {}", e))?;

	let search_database_exists: Option<u8> = db_connection.exec_first(
		r#"
			SELECT 1
			FROM information_schema.schemata
			WHERE schema_name = ?
		"#,
		(&database_definition.database_name,),
	)?;

	// Some(1) means the database was found, None means it doesn't exist yet
	let database_exists: bool = search_database_exists.is_some();

	println!("Building Database Name: {}", database_definition.database_name);
	println!("Table levels: {}", database_definition.tables.len());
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


	println!("TABLE SQL Commands..");

	// Execute tables by level (respecting foreign key dependencies)
	for (level, tables) in database_definition.tables.iter().enumerate()
	{
		println!("Executing level {} SQL commands..", level);

		for (i, sql) in tables.iter().enumerate()
		{
			print!("\t{}/{}: ", i + 1, tables.len());

			match db_connection.query_drop(sql)
			{
				Ok(_) =>
				{
					println!("Created table");
				}
				Err(mysql::Error::MySqlError(ref err)) if err.code == 1050 =>
				{
					println!("skipped (already exists)");
				}
				Err(e) =>
				{
					return Err(format!(
						"Failed to create level {} table {}/{}: {}",
						level,
						i + 1,
						tables.len(),
						e
					).into());
				}
			}
		}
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

	if database_exists
	{
		println!("Skipping data migration (database already existed)");
	}
	else
	{
		println!("Database created. Running initial data migration...");

		yield_sync_v1.migrate_data()?;
	}

	return Ok(())
}

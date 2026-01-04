mod database_builder;
mod yield_sync_v1;

use dotenvy::dotenv;
use mysql::prelude::*;
use mysql::*;
use std::env;

use database_builder::DatabaseBuilder;
use yield_sync_v1::YieldSyncV1;


fn main() -> Result<(), Box<dyn std::error::Error>>
{
	dotenv().ok();


	let yield_sync_v1: YieldSyncV1 = DatabaseBuilder::new();


	let app_db = yield_sync_v1.database_definition();

	println!("Building Database Name: {}", app_db.database_name);
	println!("Table levels: {}", app_db.tables.len());
	println!("Triggers: {}", app_db.triggers.len());
	println!("Initial Data Scripts: {}", app_db.initial_data.len());


	// Get database connection details from environment variables
	let database_url = env::var("APP__DATABASE__URL").unwrap_or_else(
		|_| "mysql://root:password@localhost:3306".to_string()
	);

	println!("Connecting to database at: {}", database_url.split('@').last().unwrap_or("unknown host"));

	let pool = Pool::new(database_url.as_str()).map_err(|e| format!("Failed to create connection pool: {}", e))?;

	let mut db_connection = pool.get_conn().map_err(|e| format!("Failed to get database connection: {}", e))?;


	// Create database if it doesn't exist
	println!("Creating database: {}", app_db.database_name);

	db_connection.query_drop(format!("CREATE DATABASE IF NOT EXISTS {}", app_db.database_name)).map_err(
		|e| format!("Failed to create database '{}': {}", app_db.database_name, e)
	)?;

	db_connection.query_drop(format!("USE {}", app_db.database_name)).map_err(
		|e| format!("Failed to select database '{}': {}", app_db.database_name, e)
	)?;


	// Execute tables by level (respecting foreign key dependencies)
	for (level, tables) in app_db.tables.iter().enumerate()
	{
		println!("Creating level {} tables..", level);

		for (i, sql) in tables.iter().enumerate()
		{
			print!("\tExecuting level {} table {}/{}: ", level, i + 1, tables.len());

			match db_connection.query_drop(sql)
			{
				Ok(_) =>
				{
					println!("created");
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
	println!("Creating triggers..");

	for (i, sql) in app_db.triggers.iter().enumerate()
	{
		println!("\tExecuting trigger {}/{}", i + 1, app_db.triggers.len());

		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to create trigger {}/{}: {}", i + 1, app_db.triggers.len(), e)
		)?;
	}

	// Execute views
	println!("Creating views..");

	for (i, sql) in app_db.views.iter().enumerate()
	{
		println!("\tExecuting view {}/{}", i + 1, app_db.views.len());

		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to create view {}/{}: {}", i + 1, app_db.views.len(), e)
		)?;
	}

	// Execute initial data scripts
	println!("Inserting initial data..");

	for (i, sql) in app_db.initial_data.iter().enumerate()
	{
		println!("\tExecuting initial data script {}/{}", i + 1, app_db.initial_data.len());
		db_connection.query_drop(sql).map_err(
			|e| format!("Failed to insert initial data {}/{}: {}", i + 1, app_db.initial_data.len(), e)
		)?;
	}

	println!("Database initialization completed.");

	yield_sync_v1.migrate_data()?;

	return Ok(());
}

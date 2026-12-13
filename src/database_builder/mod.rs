pub struct Migration
{
	/// Recorded in schema_migration. Never rename or reorder a migration once it has been deployed.
	pub name: &'static str,

	/// Run in order. Write them so they can run twice (IF NOT EXISTS / IF EXISTS), since a failed migration reruns
	/// from its first statement.
	pub statements: Vec<&'static str>,
}

pub struct DatabaseDefinition
{
	// Name of the database
	pub database_name: String,

	/*
	* Schema migrations, oldest first. Each runs once per database; schema_migration records which ones have run.
	* Tables are only ever changed here, by adding a new migration at the end.
	*/
	pub migrations: Vec<Migration>,

	// Triggers are dropped and recreated on every run, AFTER migrations
	pub triggers: Vec<&'static str>,

	// Stored procedures are defined AFTER tables + triggers (they only depend on tables)
	pub procedures: Vec<&'static str>,
	// Views are defined AFTER tables + triggers created
	pub views: Vec<Vec<&'static str>>,

	// Initial data inserted AFTER tables + triggers + views created
	pub initial_data: Vec<&'static str>,
}

pub trait DatabaseBuilder
{
	/// Constructor
	fn new() -> Self;

	fn database_definition(&self) -> DatabaseDefinition;
}

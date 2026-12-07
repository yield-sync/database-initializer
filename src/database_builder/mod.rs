pub struct DatabaseDefinition
{
	// Name of the database
	pub database_name: String,

	/*
	* 2D array of tables organized by dependency level
	*
	* tables[0] = level 0 tables (no foreign keys)
	* tables[1] = level 1 tables (foreign keys to level 0)
	* tables[2] = level 2 tables (foreign keys to level 1)
	* tables[3] = level 3 tables (foreign keys to level 2)
	* ...
	*/
	pub tables: Vec<Vec<&'static str>>,

	// Triggers are defined AFTER tables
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

	fn migrate_data(&self) -> Result<(), Box<dyn std::error::Error>>;
}

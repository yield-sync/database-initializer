pub struct Migration
{
	// Unique and sortable, e.g. "0002_add_user_name". Recorded in schema_migration once applied.
	pub name: &'static str,

	pub statements: Vec<&'static str>,
}


pub struct DatabaseDefinition
{
	// Name of the database
	pub database_name: String,

	/*
	* Tables whose data can't be pulled again (users, portfolios, positions, assets, candles, ...). Never dropped;
	* changed only through migrations, each of which runs once.
	*/
	pub migrations: Vec<Migration>,

	/*
	* Tables whose data is pulled from outside (SEC filings, Massive). Created after the migrations, since they point at
	* preserved tables. When their CREATE statements change, they are all dropped and created again, empty.
	*/
	pub rebuilt_tables: Vec<&'static str>,

	// DROP statements for every rebuilt table, children first
	pub drop_rebuilt_tables: Vec<&'static str>,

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
}

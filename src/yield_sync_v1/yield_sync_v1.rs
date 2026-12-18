use std::vec;

use crate::database_builder::DatabaseBuilder;
use crate::database_builder::DatabaseDefinition;

use crate::yield_sync_v1::initial_data::INITIAL_DATA;
use crate::yield_sync_v1::migrations::all_migrations;
use crate::yield_sync_v1::rebuilt_tables::DROP_REBUILT_TABLES;
use crate::yield_sync_v1::rebuilt_tables::filing::FILING_TABLES;
use crate::yield_sync_v1::rebuilt_tables::filing_value::FILING_VALUE_TABLES;
use crate::yield_sync_v1::rebuilt_tables::sec::SEC_TABLES;
use crate::yield_sync_v1::rebuilt_tables::security::SECURITY_TABLES;
use crate::yield_sync_v1::views::level_0::VIEWS_LEVEL_0;
use crate::yield_sync_v1::views::level_1::VIEWS_LEVEL_1;
use crate::yield_sync_v1::views::level_2::VIEWS_LEVEL_2;
use crate::yield_sync_v1::triggers::TRIGGERS;
use crate::yield_sync_v1::procedures::PROCEDURES;


pub struct YieldSyncV1
{}


impl DatabaseBuilder for YieldSyncV1
{
	fn new() -> Self
	{
		Self
		{}
	}

	fn database_definition(&self) -> DatabaseDefinition
	{
		return DatabaseDefinition {
			database_name: "yield_sync_v1".to_string(),

			migrations: all_migrations(),

			// In foreign key order: filing points at security, the filing value tables point at filing
			rebuilt_tables: [
				SEC_TABLES,
				SECURITY_TABLES,
				FILING_TABLES,
				FILING_VALUE_TABLES,
			].concat(),

			drop_rebuilt_tables: DROP_REBUILT_TABLES.to_vec(),

			triggers: TRIGGERS.to_vec(),

			procedures: PROCEDURES.to_vec(),
			views: vec![
				// Level 0 views (no reliance on views)
				VIEWS_LEVEL_0.to_vec(),

				// Level 1 views (reliance on level 0 views)
				VIEWS_LEVEL_1.to_vec(),

				// Level 2 views (reliance on level 1 views)
				VIEWS_LEVEL_2.to_vec(),
			],

			initial_data: INITIAL_DATA.to_vec(),
		};
	}
}

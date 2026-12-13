use std::vec;

use crate::database_builder::DatabaseBuilder;
use crate::database_builder::DatabaseDefinition;

use crate::yield_sync_v1::initial_data::INITIAL_DATA;
use crate::yield_sync_v1::migrations::all_migrations;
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

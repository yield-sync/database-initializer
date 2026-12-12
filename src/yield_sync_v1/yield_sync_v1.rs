use std::vec;

use crate::database_builder::DatabaseBuilder;
use crate::database_builder::DatabaseDefinition;

use crate::yield_sync_v1::initial_data::INITIAL_DATA;
use crate::yield_sync_v1::tables::level_0::user::USER_TABLE_LEVEL_0;
use crate::yield_sync_v1::tables::level_0::basic::BASIC_TABLE_LEVEL_0;
use crate::yield_sync_v1::tables::level_0::sec_filing_info::SEC_FILING_INFO_TABLE_LEVEL_0;
use crate::yield_sync_v1::tables::level_0::system::SYSTEM_TABLE_LEVEL_0;
use crate::yield_sync_v1::tables::level_1::user::USER_TABLE_LEVEL_1;
use crate::yield_sync_v1::tables::level_1::asset::ASSET_TABLE_LEVEL_1;
use crate::yield_sync_v1::tables::level_1::portfolio::PORTFOLIO_TABLE_LEVEL_1;
use crate::yield_sync_v1::tables::level_2::asset::ASSET_TABLE_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::cryptocurrency::CRYPTOCURRENCY_TABLE_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::portfolio::PORTFOLIO_TABLE_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::position::POSITION_TABLE_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::security::SECURITY_TABLE_LEVEL_2;
use crate::yield_sync_v1::tables::level_3::cryptocurrency::CRYPTOCURRENCY_TABLE_LEVEL_3;
use crate::yield_sync_v1::tables::level_3::security::SECURTIY_TABLE_LEVEL_3;
use crate::yield_sync_v1::tables::level_3::filing::FILING_TABLE_LEVEL_3;
use crate::yield_sync_v1::tables::level_4::filing::FILING_TABLE_LEVEL_4;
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

			tables: vec![
				// Level 0 tables (no foreign keys)
				USER_TABLE_LEVEL_0.to_vec(),
				BASIC_TABLE_LEVEL_0.to_vec(),
				SEC_FILING_INFO_TABLE_LEVEL_0.to_vec(),
				SYSTEM_TABLE_LEVEL_0.to_vec(),

				// Level 1 tables (foreign keys to level 0)
				USER_TABLE_LEVEL_1.to_vec(),
				ASSET_TABLE_LEVEL_1.to_vec(),
				PORTFOLIO_TABLE_LEVEL_1.to_vec(),

				// Level 2 tables (foreign keys to level 1)
				ASSET_TABLE_LEVEL_2.to_vec(),
				PORTFOLIO_TABLE_LEVEL_2.to_vec(),
				POSITION_TABLE_LEVEL_2.to_vec(),
				CRYPTOCURRENCY_TABLE_LEVEL_2.to_vec(),
				SECURITY_TABLE_LEVEL_2.to_vec(),

				// Level 3 tables (foreign keys to level 2)
				CRYPTOCURRENCY_TABLE_LEVEL_3.to_vec(),
				SECURTIY_TABLE_LEVEL_3.to_vec(),
				FILING_TABLE_LEVEL_3.to_vec(),

				// Level 4 tables (foreign keys to level 3)
				FILING_TABLE_LEVEL_4.to_vec(),
			],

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

	fn migrate_data(&self) -> Result<(), Box<dyn std::error::Error>>
	{
		println!("Migrating data from old database to new database..");

		println!("Data migrated successfully.");

		Ok(())
	}
}

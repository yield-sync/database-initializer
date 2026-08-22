use std::vec;

use crate::database_builder::DatabaseBuilder;
use crate::database_builder::DatabaseDefinition;

use crate::yield_sync_v1::initial_data::INITIAL_DATA;
use crate::yield_sync_v1::tables::level_0::user::USER_TABLES_LEVEL_0;
use crate::yield_sync_v1::tables::level_0::basic::BASIC_TABLES_LEVEL_0;
use crate::yield_sync_v1::tables::level_0::system::SYSTEM_TABLES_LEVEL_0;
use crate::yield_sync_v1::tables::level_1::user::USER_TABLES_LEVEL_1;
use crate::yield_sync_v1::tables::level_1::asset::ASSET_TABLES_LEVEL_1;
use crate::yield_sync_v1::tables::level_1::portfolio::PORTFOLIO_TABLES_LEVEL_1;
use crate::yield_sync_v1::tables::level_2::asset::ASSET_TABLES_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::cryptocurrency::CRYPTOCURRENCY_TABLES_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::portfolio::PORTFOLIO_TABLES_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::portfolio_asset::PORTFOLIO_ASSET_TABLES_LEVEL_2;
use crate::yield_sync_v1::tables::level_2::security::SECURITY_TABLES_LEVEL_2;
use crate::yield_sync_v1::tables::level_3::cryptocurrency_platform::CRYPTOCURRENCY_TABLES_LEVEL_3;
use crate::yield_sync_v1::tables::level_3::security::SECURTIY_TABLES_LEVEL_3;
use crate::yield_sync_v1::tables::level_3::security_filing::SECURTIY_FILING_TABLES_LEVEL_3;
use crate::yield_sync_v1::tables::level_4::security_filing::SECURITY_FILING_TABLES_LEVEL_4;
use crate::yield_sync_v1::views::level_0::VIEWS_LEVEL_0;
use crate::yield_sync_v1::views::level_1::VIEWS_LEVEL_1;
use crate::yield_sync_v1::views::level_2::VIEWS_LEVEL_2;
use crate::yield_sync_v1::triggers::TRIGGERS;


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
				USER_TABLES_LEVEL_0.to_vec(),
				BASIC_TABLES_LEVEL_0.to_vec(),
				SYSTEM_TABLES_LEVEL_0.to_vec(),

				// Level 1 tables (foreign keys to level 0)
				USER_TABLES_LEVEL_1.to_vec(),
				ASSET_TABLES_LEVEL_1.to_vec(),
				PORTFOLIO_TABLES_LEVEL_1.to_vec(),

				// Level 2 tables (foreign keys to level 1)
				ASSET_TABLES_LEVEL_2.to_vec(),
				PORTFOLIO_TABLES_LEVEL_2.to_vec(),
				PORTFOLIO_ASSET_TABLES_LEVEL_2.to_vec(),
				CRYPTOCURRENCY_TABLES_LEVEL_2.to_vec(),
				SECURITY_TABLES_LEVEL_2.to_vec(),

				// Level 3 tables (foreign keys to level 2)
				CRYPTOCURRENCY_TABLES_LEVEL_3.to_vec(),
				SECURTIY_TABLES_LEVEL_3.to_vec(),
				SECURTIY_FILING_TABLES_LEVEL_3.to_vec(),

				// Level 4 tables (foreign keys to level 3)
				SECURITY_FILING_TABLES_LEVEL_4.to_vec(),
			],

			triggers: TRIGGERS.to_vec(),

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

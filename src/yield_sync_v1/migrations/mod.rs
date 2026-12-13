pub mod m0001_initial_tables;

use crate::database_builder::Migration;

use m0001_initial_tables::level_0::basic::BASIC_TABLE_LEVEL_0;
use m0001_initial_tables::level_0::sec_filing_info::SEC_FILING_INFO_TABLE_LEVEL_0;
use m0001_initial_tables::level_0::system::SYSTEM_TABLE_LEVEL_0;
use m0001_initial_tables::level_0::user::USER_TABLE_LEVEL_0;
use m0001_initial_tables::level_1::asset::ASSET_TABLE_LEVEL_1;
use m0001_initial_tables::level_1::portfolio::PORTFOLIO_TABLE_LEVEL_1;
use m0001_initial_tables::level_1::user::USER_TABLE_LEVEL_1;
use m0001_initial_tables::level_2::asset::ASSET_TABLE_LEVEL_2;
use m0001_initial_tables::level_2::cryptocurrency::CRYPTOCURRENCY_TABLE_LEVEL_2;
use m0001_initial_tables::level_2::portfolio::PORTFOLIO_TABLE_LEVEL_2;
use m0001_initial_tables::level_2::position::POSITION_TABLE_LEVEL_2;
use m0001_initial_tables::level_2::security::SECURITY_TABLE_LEVEL_2;
use m0001_initial_tables::level_3::cryptocurrency::CRYPTOCURRENCY_TABLE_LEVEL_3;
use m0001_initial_tables::level_3::filing::FILING_TABLE_LEVEL_3;
use m0001_initial_tables::level_3::security::SECURITY_TABLE_LEVEL_3;
use m0001_initial_tables::level_4::filing::FILING_TABLE_LEVEL_4;


/**
* Every schema migration, oldest first.
*
* To change a table, add a new migration at the end (e.g. `m0002_add_filing_unit.rs` with a `M0002_ADD_FILING_UNIT`
* static) and never edit one that has been deployed. A deployed database already ran it and won't run it again.
*/
pub fn all_migrations() -> Vec<Migration>
{
	return vec![
		/*
		* The tables as they were before migrations existed, created in foreign key order (level 0 has no foreign
		* keys, level 1 references level 0, ...). Every statement is CREATE TABLE IF NOT EXISTS, so on a database that
		* already has these tables it changes nothing and is just recorded.
		*/
		Migration {
			name: "0001_initial_tables",
			statements: [
				USER_TABLE_LEVEL_0,
				BASIC_TABLE_LEVEL_0,
				SEC_FILING_INFO_TABLE_LEVEL_0,
				SYSTEM_TABLE_LEVEL_0,
				USER_TABLE_LEVEL_1,
				ASSET_TABLE_LEVEL_1,
				PORTFOLIO_TABLE_LEVEL_1,
				ASSET_TABLE_LEVEL_2,
				PORTFOLIO_TABLE_LEVEL_2,
				POSITION_TABLE_LEVEL_2,
				CRYPTOCURRENCY_TABLE_LEVEL_2,
				SECURITY_TABLE_LEVEL_2,
				CRYPTOCURRENCY_TABLE_LEVEL_3,
				SECURITY_TABLE_LEVEL_3,
				FILING_TABLE_LEVEL_3,
				FILING_TABLE_LEVEL_4,
			].concat(),
		},
	];
}

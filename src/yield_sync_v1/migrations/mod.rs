pub mod m0001_initial_tables;
pub mod m0002_move_sec_profile_out_of_security;

use crate::database_builder::Migration;

use m0001_initial_tables::level_0::basic::BASIC_TABLE_LEVEL_0;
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
use m0002_move_sec_profile_out_of_security::M0002_MOVE_SEC_PROFILE_OUT_OF_SECURITY;


/**
* Migrations for the preserved tables (data that can't be pulled again), oldest first.
*
* To change a preserved table, add a new migration at the end (e.g. `m0002_add_user_name.rs`) and never edit one that
* has been deployed: a deployed database already ran it and won't run it again.
*/
pub fn all_migrations() -> Vec<Migration>
{
	return vec![
		Migration {
			name: "0001_initial_tables",
			statements: [
				USER_TABLE_LEVEL_0,
				BASIC_TABLE_LEVEL_0,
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
			].concat(),
		},
		Migration {
			name: "0002_move_sec_profile_out_of_security",
			statements: M0002_MOVE_SEC_PROFILE_OUT_OF_SECURITY.to_vec(),
		},
	];
}

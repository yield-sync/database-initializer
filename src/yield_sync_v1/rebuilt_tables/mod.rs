pub mod sec;
pub mod security;
pub mod filing;
pub mod filing_value;


/**
* Every rebuilt table, children before parents, so each DROP runs before the table it points at is dropped.
*
* Adding a rebuilt table means adding it here too. A table missing from this list is never dropped, and its plain
* CREATE TABLE then fails with "table already exists" on the next rebuild.
*/
pub static DROP_REBUILT_TABLES: &[&'static str] = &[
	"DROP TABLE IF EXISTS filing_earnings_per_share_basic;",
	"DROP TABLE IF EXISTS filing_assets;",
	"DROP TABLE IF EXISTS filing_common_stock_shares_outstanding;",
	"DROP TABLE IF EXISTS filing_entity_common_stock_shares_outstanding;",
	"DROP TABLE IF EXISTS filing_liabilities;",
	"DROP TABLE IF EXISTS filing_revenue_from_contract_with_customer;",
	"DROP TABLE IF EXISTS filing;",
	"DROP TABLE IF EXISTS security_profile;",
	"DROP TABLE IF EXISTS security_exchange_ticker;",
	"DROP TABLE IF EXISTS security_estimated_earnings_and_revenue;",
	"DROP TABLE IF EXISTS sec_filing_info;",
	"DROP TABLE IF EXISTS sec_submission_file_hash;",
];

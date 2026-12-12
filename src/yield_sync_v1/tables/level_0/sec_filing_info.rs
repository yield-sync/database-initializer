pub static SEC_FILING_INFO_TABLE_LEVEL_0: &[&'static str; 2] = &[
	r#"
		CREATE TABLE IF NOT EXISTS sec_filing_info (
			table_name VARCHAR(64) NOT NULL,
			column_name VARCHAR(64) NOT NULL,
			taxonomy VARCHAR(16) NOT NULL,
			tag VARCHAR(255) NOT NULL,
			unit VARCHAR(32) NOT NULL,
			PRIMARY KEY (table_name, column_name),
			UNIQUE KEY uq_sec_tag (taxonomy, tag, unit)
		)
	"#,
	r#"
		INSERT INTO sec_filing_info (
			table_name,
			column_name,
			taxonomy,
			tag,
			unit
		)
		VALUES
			('filing_assets', 'val', 'us-gaap', 'Assets', 'USD'),
			('filing_liabilities', 'val', 'us-gaap', 'Liabilities', 'USD'),
			('filing_common_stock_shares_outstanding', 'val', 'us-gaap', 'CommonStockSharesOutstanding', 'shares'),
			(
				'filing_entity_common_stock_shares_outstanding',
				'val',
				'dei',
				'EntityCommonStockSharesOutstanding',
				'shares'
			),
			('filing_earnings_per_share_basic', 'earnings_per_share', 'us-gaap', 'EarningsPerShareBasic', 'USD/shares'),
			(
				'filing_revenue_from_contract_with_customer',
				'excluding_assessed_tax',
				'us-gaap',
				'RevenueFromContractWithCustomerExcludingAssessedTax',
				'USD'
			),
			(
				'filing_revenue_from_contract_with_customer',
				'including_assessed_tax',
				'us-gaap',
				'RevenueFromContractWithCustomerIncludingAssessedTax',
				'USD'
			)
		ON DUPLICATE KEY UPDATE
			taxonomy = VALUES(taxonomy),
			tag = VALUES(tag),
			unit = VALUES(unit)
	"#,
];

pub static VIEWS_LEVEL_2: &[&'static str; 2] = &[
	/*
	* Aggregated data for what is a "stock"
	*/
	r#"DROP VIEW IF EXISTS v_stock;"#,
	r#"
		CREATE VIEW v_stock AS
			SELECT
				sxt.*,
				sxt.ticker AS symbol,

				vas.*,
				vas.business_street1 AS address,
				vas.business_city AS city,
				vas.business_state AS state,
				vas.business_zip AS zip,
				vas.business_country AS country,
				vas.updated_at AS refreshed_on,

				-- Legacy-compatible placeholders
				NULL AS is_etf,

				COALESCE(
					vscsol.shares_outstanding,
					vsecsol.shares_outstanding
				) AS share_class_shares_outstanding,

				-- Not implemented yet
				NULL AS weighted_shares_outstanding

			FROM v_asset_security vas

			LEFT JOIN
				security_exchange_ticker sxt
			ON
				vas.cik = sxt.security_cik

			LEFT JOIN
				v_security_common_shares_outstanding_latest vscsol
			ON
				vscsol.security_cik = vas.cik

			LEFT JOIN
				v_security_entity_common_shares_outstanding_latest vsecsol
			ON
				vsecsol.security_cik = vas.cik

			ORDER BY vas.cik, sxt.ticker
		;
	"#
];

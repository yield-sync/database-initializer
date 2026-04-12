pub static VIEWS_LEVEL_0: &[&'static str] = &[
	/*
	* Asset Security (Combined tables asset and security)
	*/
	r#"
		CREATE OR REPLACE VIEW v_asset_security AS
			SELECT
				a.name,
				a.industry,
				a.sector,
				a.updated_at,
				s.*
			FROM security s
			LEFT JOIN asset a
			ON s.asset_id = a.id
		;
	"#,

	/*
	* Asset Cryptocurrency (Combined tables asset and cryptocurrency)
	*/
	r#"
		CREATE OR REPLACE VIEW v_asset_cryptocurrency AS
			SELECT
				a.name,
				a.industry,
				a.sector,
				a.updated_at,
				c.*
			FROM cryptocurrency c
			LEFT JOIN asset a
			ON c.asset_id = a.id
		;
	"#,

	/*
	* v_security_estimated_and_actual_earnings_and_revenue
	* Computed value
	*/
	r#"
		CREATE OR REPLACE VIEW v_security_estimated_and_actual_earnings_and_revenue AS
			SELECT
				s.cik AS security_cik,
				sf.accession_number,
				sf.report_date AS actual_report_date,
				fepsb.earnings_per_share AS actual_eps,
				frfcwc.including_assessed_tax AS actual_revenue_including_tax,
				frfcwc.excluding_assessed_tax AS actual_revenue_excluding_tax,
				seear.report_date AS estimated_report_date,
				seear.eps_estimated AS estimated_eps,
				seear.revenue_estimated AS estimated_revenue
			FROM security s

			LEFT JOIN
				security_filing sf
			ON
				s.cik = sf.security_cik

			LEFT JOIN
				filing_earnings_per_share_basic fepsb
			ON
				sf.accession_number = fepsb.security_filing_accession_number

			LEFT JOIN
				filing_revenue_from_contract_with_customer frfcwc
			ON
				sf.accession_number = frfcwc.security_filing_accession_number

			LEFT JOIN
				security_estimated_earnings_and_revenue seear
			ON
				s.cik = seear.security_cik
			AND
				sf.report_date = seear.report_date
		;
	"#,

	/*
	* Security Assets - Assets that the security has on its books
	*
	* Left join is done on security_filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"
		CREATE OR REPLACE VIEW v_security_assets AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fa.end,
				fa.fp,
				fa.fy,
				fa.val AS assets

			FROM filing_assets fa

			LEFT JOIN
				security_filing sf
			ON
				fa.security_filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security common shares outstanding - This is from filings reported
	*
	* Left join is done on security_filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"
		CREATE OR REPLACE VIEW v_security_common_shares_outstanding AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fcsso.end,
				fcsso.val AS shares_outstanding

			FROM filing_common_stock_shares_outstanding fcsso

			LEFT JOIN
				security_filing sf
			ON
				fcsso.security_filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security entity common shares outstanding (from filings)
	*
	* Left join is done on security_filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"
		CREATE OR REPLACE VIEW v_security_entity_common_shares_outstanding AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fecsso.end,
				fecsso.val AS shares_outstanding

			FROM filing_entity_common_stock_shares_outstanding fecsso

			LEFT JOIN
				security_filing sf
			ON
				fecsso.security_filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* v_candle_1m
	*/
	"CREATE OR REPLACE VIEW v_candle_1m AS SELECT * FROM asset_candle WHERE timeframe = 1;",

	/*
	* v_candle_3m
	*/
	"CREATE OR REPLACE VIEW v_candle_3m AS SELECT * FROM asset_candle WHERE timeframe = 3;",

	/*
	* v_candle_5m
	*/
	"CREATE OR REPLACE VIEW v_candle_5m AS SELECT * FROM asset_candle WHERE timeframe = 5;",

	/*
	* v_candle_15m
	*/
	"CREATE OR REPLACE VIEW v_candle_15m AS SELECT * FROM asset_candle WHERE timeframe = 15;",

	/*
	* v_candle_60m
	*/
	"CREATE OR REPLACE VIEW v_candle_60m AS SELECT * FROM asset_candle WHERE timeframe = 60;",

	/*
	* v_candle_1440m
	*/
	"CREATE OR REPLACE VIEW v_candle_1440m AS SELECT * FROM asset_candle WHERE timeframe = 1440;",
];

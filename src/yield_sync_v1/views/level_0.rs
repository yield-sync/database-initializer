pub static VIEWS_LEVEL_0: &[&'static str] = &[
	/*
	* Asset Security (Combined tables asset and security)
	*/
	r#"DROP VIEW IF EXISTS v_asset_security;"#,
	r#"
		CREATE VIEW v_asset_security AS
			SELECT
				a.name,
				a.industry,
				a.sector,
				a.updated_at,
				s.*,
				sp.sic,
				sp.ein,
				sp.entity_type,
				sp.website,
				sp.phone,
				sp.description,
				sp.business_street1,
				sp.business_street2,
				sp.business_city,
				sp.business_state,
				sp.business_country,
				sp.business_zip,
				sp.mailing_street1,
				sp.mailing_street2,
				sp.mailing_city,
				sp.mailing_state,
				sp.mailing_country,
				sp.mailing_zip
			FROM security s
			LEFT JOIN asset a
			ON s.asset_id = a.id
			LEFT JOIN security_profile sp
			ON sp.security_cik = s.cik
		;
	"#,

	/*
	* Asset Cryptocurrency (Combined tables asset and cryptocurrency)
	*/
	r#"DROP VIEW IF EXISTS v_asset_cryptocurrency;"#,
	r#"
		CREATE VIEW v_asset_cryptocurrency AS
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
	r#"DROP VIEW IF EXISTS v_security_estimated_and_actual_earnings_and_revenue;"#,
	r#"
		CREATE VIEW v_security_estimated_and_actual_earnings_and_revenue AS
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
				filing sf
			ON
				s.cik = sf.security_cik

			LEFT JOIN
				filing_earnings_per_share_basic fepsb
			ON
				sf.accession_number = fepsb.filing_accession_number

			LEFT JOIN
				filing_revenue_from_contract_with_customer frfcwc
			ON
				sf.accession_number = frfcwc.filing_accession_number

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
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_assets;"#,
	r#"
		CREATE VIEW v_security_assets AS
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
				filing sf
			ON
				fa.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security common shares outstanding - This is from filings reported
	*
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_common_shares_outstanding;"#,
	r#"
		CREATE VIEW v_security_common_shares_outstanding AS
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
				filing sf
			ON
				fcsso.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security entity common shares outstanding (from filings)
	*
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding;"#,
	r#"
		CREATE VIEW v_security_entity_common_shares_outstanding AS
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
				filing sf
			ON
				fecsso.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* v_candle_1m
	*/
	"DROP VIEW IF EXISTS v_candle_1m;",
	"CREATE VIEW v_candle_1m AS SELECT * FROM asset_candle WHERE timeframe = 1;",

	/*
	* v_candle_3m
	*/
	"DROP VIEW IF EXISTS v_candle_3m;",
	"CREATE VIEW v_candle_3m AS SELECT * FROM asset_candle WHERE timeframe = 3;",

	/*
	* v_candle_5m
	*/
	"DROP VIEW IF EXISTS v_candle_5m;",
	"CREATE VIEW v_candle_5m AS SELECT * FROM asset_candle WHERE timeframe = 5;",

	/*
	* v_candle_15m
	*/
	"DROP VIEW IF EXISTS v_candle_15m;",
	"CREATE VIEW v_candle_15m AS SELECT * FROM asset_candle WHERE timeframe = 15;",

	/*
	* v_candle_60m
	*/
	"DROP VIEW IF EXISTS v_candle_60m;",
	"CREATE VIEW v_candle_60m AS SELECT * FROM asset_candle WHERE timeframe = 60;",

	/*
	* v_candle_1440m
	*/
	"DROP VIEW IF EXISTS v_candle_1440m;",
	"CREATE VIEW v_candle_1440m AS SELECT * FROM asset_candle WHERE timeframe = 1440;",

	/*
	* Position (a portfolio position with its asset, security or cryptocurrency, and one primary ticker)
	*
	* @dev A security can have several tickers (BRK-A, BRK-B). The primary ticker is the first by ticker then exchange,
	* so each position is one row. ROW_NUMBER instead of LATERAL so it also runs on MariaDB.
	* Filter with WHERE portfolio_id = ? and ORDER BY percent_allocation DESC, id.
	*/
	r#"DROP VIEW IF EXISTS v_position_detail;"#,
	r#"
		CREATE VIEW v_position_detail AS
			SELECT
				p.id,
				p.portfolio_id,
				p.asset_id,
				p.balance,
				p.percent_allocation,
				p.sector_override,
				p.created,

				a.type AS asset_type,
				a.name,
				a.sector,
				a.industry,
				COALESCE(p.sector_override, a.sector) AS effective_sector,

				s.cik,
				s.price_on_refresh AS price,
				primary_ticker.exchange,

				c.coingecko_id,

				COALESCE(primary_ticker.ticker, c.symbol) AS symbol
			FROM `position` p
			JOIN asset a ON a.id = p.asset_id
			LEFT JOIN security s ON s.asset_id = a.id
			LEFT JOIN cryptocurrency c ON c.asset_id = a.id
			LEFT JOIN (
				SELECT
					sxt.security_cik,
					sxt.ticker,
					sxt.exchange,
					ROW_NUMBER() OVER (PARTITION BY sxt.security_cik ORDER BY sxt.ticker, sxt.exchange) AS rn
				FROM security_exchange_ticker sxt
			) primary_ticker ON primary_ticker.security_cik = s.cik AND primary_ticker.rn = 1
		;
	"#,
];

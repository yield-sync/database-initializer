pub static VIEWS_LEVEL_2: &[&'static str] = &[
	/*
	* Aggregated data for what is a "stock"
	*/
	r#"
		CREATE OR REPLACE VIEW v_stock AS
			SELECT
				s.cik,

				st.ticker AS symbol,
				st.exchange,

				a.industry,
				a.sector,
				a.name,

				-- Company info
				s.business_street1 AS address,
				s.ceo,
				s.business_city AS city,
				s.business_state AS state,
				s.business_zip AS zip,
				s.business_country AS country,
				s.phone,
				s.website,
				s.description,

				-- Employees / IPO
				s.full_time_employees,
				s.ipo_date,

				-- Legacy-compatible placeholders
				NULL AS is_etf,

				-- Pricing
				s.price_on_refresh,

				-- Shares outstanding
				COALESCE(
					vscsol.shares_outstanding,
					vsecsol.shares_outstanding
				) AS share_class_shares_outstanding,

				-- Not implemented yet
				NULL AS weighted_shares_outstanding,

				-- Timestamp equivalent
				a.updated_at AS refreshed_on

			FROM security s

			JOIN asset a
				ON s.asset_id = a.id

			LEFT JOIN
				v_security_common_shares_outstanding_latest vscsol
			ON
				vscsol.security_cik = s.cik

			LEFT JOIN
				v_security_entity_common_shares_outstanding_latest vsecsol
			ON
				vsecsol.security_cik = s.cik

			LEFT JOIN
				security_exchange_ticker st
			ON
				s.cik = st.security_cik

			ORDER BY s.cik, st.ticker
		;
	"#
];

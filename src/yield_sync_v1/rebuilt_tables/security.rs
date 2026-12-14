pub static SECURITY_TABLES: &[&'static str] = &[
	// security_profile: the SEC submissions data for a security (codes, contact info, addresses)
	r#"
		CREATE TABLE security_profile (
			security_cik VARCHAR(12) NOT NULL PRIMARY KEY,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,
			sic VARCHAR(12) NULL DEFAULT NULL,
			ein VARCHAR(12) NULL DEFAULT NULL,
			entity_type VARCHAR(255) NULL DEFAULT NULL,
			website VARCHAR(255) NULL DEFAULT NULL,
			phone VARCHAR(255) NULL DEFAULT NULL,
			description TEXT NULL DEFAULT NULL,
			-- Business Address
			business_street1 VARCHAR(255) NULL DEFAULT NULL,
			business_street2 VARCHAR(255) NULL DEFAULT NULL,
			business_city VARCHAR(255) NULL DEFAULT NULL,
			business_state VARCHAR(255) NULL DEFAULT NULL,
			business_country VARCHAR(255) NULL DEFAULT NULL,
			business_zip VARCHAR(255) NULL DEFAULT NULL,
			-- Mailing Address
			mailing_street1 VARCHAR(255) NULL DEFAULT NULL,
			mailing_street2 VARCHAR(255) NULL DEFAULT NULL,
			mailing_city VARCHAR(255) NULL DEFAULT NULL,
			mailing_state VARCHAR(255) NULL DEFAULT NULL,
			mailing_country VARCHAR(255) NULL DEFAULT NULL,
			mailing_zip VARCHAR(255) NULL DEFAULT NULL,
			-- Indexes
			INDEX idx_entity_type (entity_type)
		);
	"#,

	// security_exchange_ticker
	r#"
		CREATE TABLE security_exchange_ticker (
			security_cik VARCHAR(12) NOT NULL,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

			exchange VARCHAR(10) NOT NULL,

			ticker VARCHAR(10) NOT NULL,

			UNIQUE KEY uniq_exchange_ticker (exchange, ticker)
		);
	"#,

	/*
	* security_estimated_earnings_and_revenue
	*
	* This data is not provided by the SEC. This must be retrived from a third-party source.
	*
	* @notice Example Massive Inc. API response:
		{
			 "symbol": "NVDA",
			 "date": "2025-05-28",
			 "epsActual": 0.81,
			 "epsEstimated": 0.737,
			 "revenueActual": 44062000000,
			 "revenueEstimated": 43334160366,
			 "lastUpdated": "2025-08-22"
		}
	*/

	r#"
		CREATE TABLE security_estimated_earnings_and_revenue (
			security_cik VARCHAR(12) NOT NULL,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

			report_date DATE NOT NULL,

			eps_estimated DECIMAL(12,6) DEFAULT NULL,

			revenue_estimated BIGINT DEFAULT NULL,

			UNIQUE KEY security_cik_report_date (security_cik, report_date)
		);
	"#,
];

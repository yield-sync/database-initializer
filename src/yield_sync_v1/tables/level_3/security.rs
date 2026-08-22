pub static SECURTIY_TABLES_LEVEL_3: &[&'static str] = &[
	// security_exchange_ticker
	r#"
		CREATE TABLE IF NOT EXISTS security_exchange_ticker (
			security_cik VARCHAR(12) NOT NULL,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

			id INT PRIMARY KEY AUTO_INCREMENT,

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
		CREATE TABLE IF NOT EXISTS security_estimated_earnings_and_revenue (
			security_cik VARCHAR(12) NOT NULL,

			report_date DATE NOT NULL,

			eps_estimated DECIMAL(12,6) DEFAULT NULL,

			revenue_estimated BIGINT DEFAULT NULL,

			PRIMARY KEY (security_cik, report_date),

			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE
		);
	"#,
];

pub static TABLES_LEVEL_3: &[&'static str] = &[
	// cryptocurrency_platform
	r#"
		CREATE TABLE IF NOT EXISTS cryptocurrency_platform (
			cryptocurrency_id VARCHAR(255) NOT NULL,
			FOREIGN KEY (cryptocurrency_id) REFERENCES cryptocurrency(coingecko_id) ON DELETE CASCADE,

			id INT PRIMARY KEY AUTO_INCREMENT,

			platform VARCHAR(50) NOT NULL,
			address VARCHAR(100) NOT NULL
		);
	"#,

	// security_exchange_ticker
	r#"
		CREATE TABLE IF NOT EXISTS security_exchange_ticker (
			id INT PRIMARY KEY AUTO_INCREMENT,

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
		CREATE TABLE IF NOT EXISTS security_estimated_earnings_and_revenue (
			security_cik VARCHAR(12) NOT NULL,

			report_date DATE NOT NULL,

			eps_estimated DECIMAL(12,6) DEFAULT NULL,

			revenue_estimated BIGINT DEFAULT NULL,

			PRIMARY KEY (security_cik, report_date),

			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE
		);
	"#,

	// security_filing
	r#"
		CREATE TABLE IF NOT EXISTS security_filing (
			accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

			security_cik VARCHAR(12) NOT NULL,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

			form VARCHAR(32) NOT NULL,

			filing_date DATE NOT NULL,

			report_date DATE NULL,

			acceptance DATETIME NOT NULL,

			-- Indexes
			INDEX idx_filing_form (form),
			INDEX idx_filing_filing_date (filing_date),
			INDEX idx_filing_report_date (report_date),
			INDEX idx_filing_cik_report_date (security_cik, report_date)
		);
	"#,
];

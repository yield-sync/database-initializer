pub static SECURTIY_FILING_TABLES_LEVEL_3: &[&'static str] = &[
	// security_filing
	r#"
		CREATE TABLE IF NOT EXISTS security_filing (
			security_cik VARCHAR(12) NOT NULL,
			FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

			accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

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

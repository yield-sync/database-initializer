pub static SEC_FILING_INFO_TABLE_LEVEL_0: &[&'static str] = &[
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
];

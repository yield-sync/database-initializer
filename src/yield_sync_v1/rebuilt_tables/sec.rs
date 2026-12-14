pub static SEC_TABLES: &[&'static str] = &[
	// sec_filing_info
	r#"
		CREATE TABLE sec_filing_info (
			table_name VARCHAR(64) NOT NULL,
			column_name VARCHAR(64) NOT NULL,
			taxonomy VARCHAR(16) NOT NULL,
			tag VARCHAR(255) NOT NULL,
			unit VARCHAR(32) NOT NULL,
			PRIMARY KEY (table_name, column_name),
			UNIQUE KEY uq_sec_tag (taxonomy, tag, unit)
		)
	"#,

	/*
	* sec_submission_file_hash
	*
	* Which SEC submission files the synchronizer has already read. Rebuilt with the rest of the SEC tables so a wipe
	* makes the synchronizer pull everything again.
	*/
	r#"
		CREATE TABLE sec_submission_file_hash (
			id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
			submission_file_name VARCHAR(255) NOT NULL UNIQUE,
			hash BINARY(64) NOT NULL
		) ENGINE=InnoDB;
	"#,
];

pub static SYSTEM_TABLE_LEVEL_0: &[&'static str; 2] = &[
	// query_cryptocurrency
	r#"
		CREATE TABLE IF NOT EXISTS query_cryptocurrency (
			id INT AUTO_INCREMENT PRIMARY KEY,
			last_updated DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
			query VARCHAR(20) NOT NULL UNIQUE
		);
	"#,

	// sec_submission_file_hash
	r#"
		CREATE TABLE IF NOT EXISTS sec_submission_file_hash (
			id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
			submission_file_name VARCHAR(255) NOT NULL UNIQUE,
			hash BINARY(64) NOT NULL
		) ENGINE=InnoDB;
	"#,
];

pub static TABLES_LEVEL_0: &[&'static str] = &[
	// sec_submission_file_hash
	r#"
		CREATE TABLE sec_submission_file_hash (
			id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
			submission_file_name VARCHAR(1024) NOT NULL UNIQUE,
			hash BINARY(64) NOT NULL
		) ENGINE=InnoDB;
	"#,

	// industry
	r#"
		CREATE TABLE IF NOT EXISTS industry (industry VARCHAR(255) NOT NULL PRIMARY KEY);
	"#,

	// query_cryptocurrency
	r#"
		CREATE TABLE IF NOT EXISTS query_cryptocurrency (
			id INT AUTO_INCREMENT PRIMARY KEY,
			last_updated DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
			query VARCHAR(20) NOT NULL UNIQUE
		);
	"#,

	// sector
	r#"
		CREATE TABLE IF NOT EXISTS sector (sector VARCHAR(255) NOT NULL PRIMARY KEY);
	"#,

	// user
	r#"
		CREATE TABLE IF NOT EXISTS user (
			id INT AUTO_INCREMENT PRIMARY KEY,

			admin TINYINT(1) NOT NULL DEFAULT 0,
			verified TINYINT(1) NOT NULL DEFAULT 0,

			email VARCHAR(255) NOT NULL UNIQUE,
			password VARCHAR(255) NOT NULL,

			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
		);
	"#,
];

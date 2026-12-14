pub static SYSTEM_TABLE_LEVEL_0: &[&'static str] = &[
	// query_cryptocurrency
	r#"
		CREATE TABLE IF NOT EXISTS query_cryptocurrency (
			id INT AUTO_INCREMENT PRIMARY KEY,
			last_updated DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
			query VARCHAR(20) NOT NULL UNIQUE
		);
	"#,
];

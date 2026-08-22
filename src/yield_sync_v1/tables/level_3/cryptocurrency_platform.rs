pub static CRYPTOCURRENCY_TABLES_LEVEL_3: &[&'static str] = &[
	// cryptocurrency_platform
	r#"
		CREATE TABLE IF NOT EXISTS cryptocurrency_platform (
			FOREIGN KEY (cryptocurrency_id) REFERENCES cryptocurrency(coingecko_id) ON DELETE CASCADE,

			id INT PRIMARY KEY AUTO_INCREMENT,

			cryptocurrency_id VARCHAR(255) NOT NULL,

			platform VARCHAR(50) NOT NULL,
			address VARCHAR(100) NOT NULL
		);
	"#,
];

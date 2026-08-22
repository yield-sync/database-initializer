pub static PLATFORM_TABLE_LEVEL_3: &[&'static str] = &[
	// cryptocurrency_platform
	r#"
		CREATE TABLE IF NOT EXISTS platform (
			cryptocurrency_id VARCHAR(255) NOT NULL,
			FOREIGN KEY (cryptocurrency_id) REFERENCES cryptocurrency(coingecko_id) ON DELETE CASCADE,

			id INT PRIMARY KEY AUTO_INCREMENT,

			platform VARCHAR(50) NOT NULL,
			address VARCHAR(100) NOT NULL
		);
	"#,
];

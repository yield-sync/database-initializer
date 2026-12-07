pub static CRYPTOCURRENCY_TABLE_LEVEL_3: &[&'static str; 1] = &[
	// cryptocurrency_platform
	r#"
		CREATE TABLE IF NOT EXISTS cryptocurrency_platform (
			cryptocurrency_id VARCHAR(255) NOT NULL,
			FOREIGN KEY (cryptocurrency_id) REFERENCES cryptocurrency(coingecko_id) ON DELETE CASCADE,

			platform VARCHAR(50) NOT NULL,
			address VARCHAR(100) NOT NULL
		);
	"#,
];

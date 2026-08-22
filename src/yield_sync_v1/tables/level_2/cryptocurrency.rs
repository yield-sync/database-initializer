pub static CRYPTOCURRENCY_TABLES_LEVEL_2: &[&'static str] = &[
	// cryptocurrency
	r#"
		CREATE TABLE IF NOT EXISTS cryptocurrency (
			asset_id INT NOT NULL UNIQUE,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			coingecko_id VARCHAR(255) NOT NULL PRIMARY KEY,

			symbol VARCHAR(50) NOT NULL,

			-- Indexes
			INDEX idx_cryptocurrency_symbol (symbol)
		);
	"#,
];

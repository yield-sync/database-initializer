pub static ASSET_TABLE_LEVEL_1: &[&'static str; 1] = &[
	// asset
	r#"
		CREATE TABLE IF NOT EXISTS asset (
			industry VARCHAR(255) NOT NULL,
			FOREIGN KEY (industry) REFERENCES industry(industry) ON DELETE CASCADE,

			sector VARCHAR(255) NOT NULL,
			FOREIGN KEY (sector) REFERENCES sector(sector) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			name VARCHAR(255) NOT NULL,
			type VARCHAR(20) NOT NULL CHECK (type IN ('security', 'cryptocurrency')),

			updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
		);
	"#,
];

pub static POSITION_TABLE_LEVEL_2: &[&'static str; 1] = &[
	// position
	r#"
		CREATE TABLE IF NOT EXISTS position (
			asset_id INT NOT NULL,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			portfolio_id INT NOT NULL,
			FOREIGN KEY (portfolio_id) REFERENCES portfolio(id) ON DELETE CASCADE,

			sector_override VARCHAR(255) DEFAULT NULL,
			FOREIGN KEY (sector_override) REFERENCES sector(sector) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			percent_allocation DECIMAL(5,2) NOT NULL DEFAULT 0.00 CHECK (
				percent_allocation BETWEEN 0.00 AND 100.00
			),
			balance DECIMAL(20,8) NOT NULL DEFAULT 0 CHECK (balance >= 0),
			created DATETIME DEFAULT CURRENT_TIMESTAMP,

			-- Indexes
			INDEX idx_position_portfolio_id (portfolio_id),
			INDEX idx_position_asset_id (asset_id),
			INDEX idx_position_sector_override (sector_override),

			-- Constraints
			UNIQUE (portfolio_id, asset_id)
		);
	"#,
];

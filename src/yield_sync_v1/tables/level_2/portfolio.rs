pub static PORTFOLIO_TABLES_LEVEL_2: &[&'static str] = &[
	// portfolio_allocation_sector
	r#"
		CREATE TABLE IF NOT EXISTS portfolio_allocation_sector (
			portfolio_id INT NOT NULL,
			FOREIGN KEY (portfolio_id) REFERENCES portfolio(id) ON DELETE CASCADE,

			sector VARCHAR(255) NOT NULL,
			FOREIGN KEY (sector) REFERENCES sector(sector) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			percent_allocation DECIMAL(5,2) NOT NULL DEFAULT 0.00 CHECK (
				percent_allocation BETWEEN 0.00 AND 100.00
			),

			-- Constraints
			UNIQUE KEY unique_portfolio_sector (portfolio_id, sector)
		);
	"#,
];

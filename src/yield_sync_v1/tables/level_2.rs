pub static TABLES_LEVEL_2: &[&'static str] = &[
	// asset_candle
	r#"
		CREATE TABLE IF NOT EXISTS asset_candle (
			id INT AUTO_INCREMENT PRIMARY KEY,

			asset_id INT NOT NULL,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			timeframe SMALLINT NOT NULL, -- minutes: 1, 3, 5, 15, 60, 1440

			open DECIMAL(20,8) NOT NULL,
			close DECIMAL(20,8) NOT NULL,
			high DECIMAL(20,8) NOT NULL,
			low DECIMAL(20,8) NOT NULL,
			volume BIGINT NOT NULL,
			start DATETIME NOT NULL,
			end DATETIME NOT NULL,
			unix_ms_start BIGINT NOT NULL,
			unix_ms_end BIGINT NOT NULL,


			-- Constraints
			UNIQUE KEY unique_asset_candle (asset_id, timeframe, unix_ms_start),
			INDEX idx_symbol_timeframe_time (asset_id, timeframe, unix_ms_start)
		);
	"#,

	// cryptocurrency
	r#"
		CREATE TABLE IF NOT EXISTS cryptocurrency (
			coingecko_id VARCHAR(255) NOT NULL PRIMARY KEY,

			asset_id INT NOT NULL UNIQUE,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			industry VARCHAR(255) NOT NULL,
			FOREIGN KEY (industry) REFERENCES industry(industry) ON DELETE CASCADE,

			sector VARCHAR(255) NOT NULL,
			FOREIGN KEY (sector) REFERENCES sector(sector) ON DELETE CASCADE,

			symbol VARCHAR(50) NOT NULL,
			name VARCHAR(100) NOT NULL,

			-- Indexes
			INDEX idx_cryptocurrency_symbol (symbol),
			INDEX idx_cryptocurrency_industry (industry),
			INDEX idx_cryptocurrency_sector (sector)
		);
	"#,

	// portfolio_asset
	r#"
		CREATE TABLE IF NOT EXISTS portfolio_asset (
			id INT AUTO_INCREMENT PRIMARY KEY,

			asset_id INT NOT NULL,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			portfolio_id INT NOT NULL,
			FOREIGN KEY (portfolio_id) REFERENCES portfolio(id) ON DELETE CASCADE,

			sector_override VARCHAR(255) DEFAULT NULL,
			FOREIGN KEY (sector_override) REFERENCES sector(sector) ON DELETE CASCADE,

			percent_allocation DECIMAL(5,2) NOT NULL DEFAULT 0.00 CHECK (
				percent_allocation BETWEEN 0.00 AND 100.00
			),
			balance DECIMAL(20,8) NOT NULL DEFAULT 0 CHECK (balance >= 0),
			created DATETIME DEFAULT CURRENT_TIMESTAMP,

			-- Indexes
			INDEX idx_portfolio_asset_portfolio_id (portfolio_id),
			INDEX idx_portfolio_asset_asset_id (asset_id),
			INDEX idx_portfolio_asset_sector_override (sector_override),

			-- Constraints
			UNIQUE (portfolio_id, asset_id)
		);
	"#,

	// portfolio_allocation_sector
	r#"
		CREATE TABLE IF NOT EXISTS portfolio_allocation_sector (
			id INT AUTO_INCREMENT PRIMARY KEY,

			portfolio_id INT NOT NULL,
			FOREIGN KEY (portfolio_id) REFERENCES portfolio(id) ON DELETE CASCADE,

			sector VARCHAR(255) NOT NULL,
			FOREIGN KEY (sector) REFERENCES sector(sector) ON DELETE CASCADE,

			percent_allocation DECIMAL(5,2) NOT NULL DEFAULT 0.00 CHECK (
				percent_allocation BETWEEN 0.00 AND 100.00
			),

			-- Constraints
			UNIQUE KEY unique_portfolio_sector (portfolio_id, sector)
		);
	"#,

	// security
	r#"
		CREATE TABLE IF NOT EXISTS security (
			cik VARCHAR(12) NOT NULL PRIMARY KEY,

			asset_id INT NOT NULL UNIQUE,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			-- SEC Info
			sic VARCHAR(12) NULL DEFAULT NULL,
			ein VARCHAR(12) NULL DEFAULT NULL,
			entity_type VARCHAR(255) NULL DEFAULT NULL,
			ipo_date DATE,

			-- Company Info
			ceo VARCHAR(255) NULL DEFAULT NULL,
			full_time_employees INT NOT NULL DEFAULT 0,
			website VARCHAR(255) NULL DEFAULT NULL,
			phone VARCHAR(255) NULL DEFAULT NULL,
			description TEXT NULL DEFAULT NULL,

			-- -- Business Address
			business_street1 VARCHAR(255) NULL DEFAULT NULL,
			business_street2 VARCHAR(255) NULL DEFAULT NULL,
			business_city VARCHAR(255) NULL DEFAULT NULL,
			business_state VARCHAR(255) NULL DEFAULT NULL,
			business_country VARCHAR(255) NULL DEFAULT NULL,
			business_zip VARCHAR(255) NULL DEFAULT NULL,

			-- -- Mailing Address
			mailing_street1 VARCHAR(255) NULL DEFAULT NULL,
			mailing_street2 VARCHAR(255) NULL DEFAULT NULL,
			mailing_city VARCHAR(255) NULL DEFAULT NULL,
			mailing_state VARCHAR(255) NULL DEFAULT NULL,
			mailing_country VARCHAR(255) NULL DEFAULT NULL,
			mailing_zip VARCHAR(255) NULL DEFAULT NULL,

			-- Internal Info
			price_on_refresh DECIMAL(12, 6) NOT NULL DEFAULT 0,

			-- Indexes
			INDEX idx_cik (cik),
			INDEX idx_asset_id (asset_id),
			INDEX idx_industry (entity_type)
		);
	"#,
];

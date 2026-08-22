pub static ASSET_TABLES_LEVEL_2: &[&'static str] = &[
	// asset_candle
	r#"
		CREATE TABLE IF NOT EXISTS asset_candle (
			asset_id INT NOT NULL,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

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
];

pub static SECURITY_TABLE_LEVEL_2: &[&'static str; 1] = &[
	// security
	r#"
		CREATE TABLE IF NOT EXISTS security (
			asset_id INT NOT NULL UNIQUE,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			cik VARCHAR(12) NOT NULL PRIMARY KEY,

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

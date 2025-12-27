#[derive(Debug, Serialize, Deserialize)]
pub struct SQLCommands
{
	pub independant_tables: Vec<&'static str>,
	pub dependent_tables: Vec<&'static str>,
	pub triggers: Vec<&'static str>,
	pub initial_data: Vec<&'static str>,
}

pub const SQL_COMMANDS: SQLCommands = SQLCommands
{
	independant_tables: vec![
		// industry
		r#"
			CREATE TABLE IF NOT EXISTS industry (
				industry VARCHAR(255) NOT NULL UNIQUE PRIMARY KEY
			);
		"#,
		// instrument
		r#"
			CREATE TABLE IF NOT EXISTS instrument (
				id INT AUTO_INCREMENT PRIMARY KEY,

				name VARCHAR(255) NOT NULL,

				type VARCHAR(10) NOT NULL CHECK (type IN ('security', 'cryptocurrency')),

				industry VARCHAR(255) NOT NULL,
				sector VARCHAR(255) NOT NULL,

				updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

				UNIQUE KEY unique_security_id (id)
			);
		"#,
		// query_cryptocurrency
		r#"
			CREATE TABLE IF NOT EXISTS query_cryptocurrency (
				id INT AUTO_INCREMENT PRIMARY KEY,
				query VARCHAR(10) NOT NULL,
				last_updated DATETIME NOT NULL,
				UNIQUE KEY unique_query (query)
			);
		"#,
		// sector
		r#"
			CREATE TABLE IF NOT EXISTS sector (
				sector VARCHAR(255) NOT NULL UNIQUE PRIMARY KEY
			);
		"#,
	],
	dependent_tables: vec![
		// instrument_candle
		r#"
			CREATE TABLE IF NOT EXISTS instrument_candle (
				id BIGINT AUTO_INCREMENT PRIMARY KEY,
				instrument_id INT NOT NULL,
				timeframe SMALLINT NOT NULL, -- minutes: 1, 3, 5, 15, 60, 1440
				open DOUBLE NOT NULL,
				close DOUBLE NOT NULL,
				high DOUBLE NOT NULL,
				low DOUBLE NOT NULL,
				volume BIGINT NOT NULL,
				start DATETIME NOT NULL,
				end DATETIME NOT NULL,
				unix_ms_start BIGINT NOT NULL,
				unix_ms_end BIGINT NOT NULL,

				FOREIGN KEY (instrument_id) REFERENCES instrument(id) ON DELETE CASCADE,

				UNIQUE KEY unique_instrument_candle (instrument_id, timeframe, unix_ms_start),
				INDEX idx_symbol_timeframe_time (instrument_id, timeframe, unix_ms_start)
			);
		"#,
	],
	triggers: vec![],
	initial_data: vec![
		// Sectors
		r#"
			INSERT IGNORE INTO sector
				(sector)
			VALUES
				-- Default Sectors
				('Basic Materials'),
				('Cash'),
				('Communication Services'),
				('Consumer Cyclical'),
				('Consumer Defensive'),
				('Energy'),
				('Financial Services'),
				('Healthcare'),
				('Industrials'),
				('Macro'),
				('Real Estate'),
				('Technology'),
				('Utilities'),
				('Other')
			;
		"#,
		// Sectors Custom
		r#"
			INSERT IGNORE INTO sector
				(sector)
			VALUES
				('Decentralized Exchange'),
				('Decentralized Exchange Derivatives'),
				('Decentralized Infrastructure'),
				('Decentralized Insurance'),
				('Decentralized Lending'),
				('Decentralized Macro'),
				('Layer Bridge'),
				('Layer 1'),
				('Layer 2'),
				('Liquid Staked Derivatives'),
				('Oracle'),
				('Synthetic Assets')
			;
		"#,
		// Industries
		r#"
			INSERT IGNORE INTO industry
				(industry)
			VALUES
				('Steel'),
				('Silver'),
				('Other Precious Metals'),
				('Gold'),
				('Copper'),
				('Aluminum'),
				('Paper, Lumber & Forest Products'),
				('Industrial Materials'),
				('Construction Materials'),
				('Chemicals - Specialty'),
				('Chemicals'),
				('Agricultural Inputs'),
				('Telecommunications Services'),
				('Internet Content & Information'),
				('Publishing'),
				('Broadcasting'),
				('Advertising Agencies'),
				('Entertainment'),
				('Travel Lodging'),
				('Travel Services'),
				('Specialty Retail'),
				('Luxury Goods'),
				('Home Improvement'),
				('Residential Construction'),
				('Department Stores'),
				('Personal Products & Services'),
				('Leisure'),
				('Gambling, Resorts & Casinos'),
				('Furnishings, Fixtures & Appliances'),
				('Restaurants'),
				('Auto - Parts'),
				('Auto - Manufacturers'),
				('Auto - Recreational Vehicles'),
				('Auto - Dealerships'),
				('Apparel - Retail'),
				('Apparel - Manufacturers'),
				('Apparel - Footwear & Accessories'),
				('Packaging & Containers'),
				('Tobacco'),
				('Grocery Stores'),
				('Discount Stores'),
				('Household & Personal Products'),
				('Packaged Foods'),
				('Food Distribution'),
				('Food Confectioners'),
				('Agricultural Farm Products'),
				('Education & Training Services'),
				('Beverages - Wineries & Distilleries'),
				('Beverages - Non-Alcoholic'),
				('Beverages - Alcoholic'),
				('Uranium'),
				('Solar'),
				('Oil & Gas Refining & Marketing'),
				('Oil & Gas Midstream'),
				('Oil & Gas Integrated'),
				('Oil & Gas Exploration & Production'),
				('Oil & Gas Equipment & Services'),
				('Oil & Gas Energy'),
				('Oil & Gas Drilling'),
				('Coal'),
				('Shell Companies'),
				('Investment - Banking & Investment Services'),
				('Insurance - Specialty'),
				('Insurance - Reinsurance'),
				('Insurance - Property & Casualty'),
				('Insurance - Life'),
				('Insurance - Diversified'),
				('Insurance - Brokers'),
				('Financial - Mortgages'),
				('Financial - Diversified'),
				('Financial - Data & Stock Exchanges'),
				('Financial - Credit Services'),
				('Financial - Conglomerates'),
				('Financial - Capital Markets'),
				('Banks - Regional'),
				('Banks - Diversified'),
				('Banks'),
				('Asset Management'),
				('Asset Management - Bonds'),
				('Asset Management - Income'),
				('Asset Management - Leveraged'),
				('Asset Management - Cryptocurrency'),
				('Asset Management - Global'),
				('Medical - Specialties'),
				('Medical - Pharmaceuticals'),
				('Medical - Instruments & Supplies'),
				('Medical - Healthcare Plans'),
				('Medical - Healthcare Information Services'),
				('Medical - Equipment & Services'),
				('Medical - Distribution'),
				('Medical - Diagnostics & Research'),
				('Medical - Devices'),
				('Medical - Care Facilities'),
				('Drug Manufacturers - Specialty & Generic'),
				('Drug Manufacturers - General'),
				('Biotechnology'),
				('Waste Management'),
				('Trucking'),
				('Railroads'),
				('Aerospace & Defense'),
				('Marine Shipping'),
				('Integrated Freight & Logistics'),
				('Airlines, Airports & Air Services'),
				('General Transportation'),
				('Manufacturing - Tools & Accessories'),
				('Manufacturing - Textiles'),
				('Manufacturing - Miscellaneous'),
				('Manufacturing - Metal Fabrication'),
				('Industrial - Distribution'),
				('Industrial - Specialties'),
				('Industrial - Pollution & Treatment Controls'),
				('Environmental Services'),
				('Industrial - Machinery'),
				('Industrial - Infrastructure Operations'),
				('Industrial - Capital Goods'),
				('Consulting Services'),
				('Business Equipment & Supplies'),
				('Staffing & Employment Services'),
				('Rental & Leasing Services'),
				('Engineering & Construction'),
				('Security & Protection Services'),
				('Specialty Business Services'),
				('Construction'),
				('Conglomerates'),
				('Electrical Equipment & Parts'),
				('Agricultural - Machinery'),
				('Agricultural - Commodities/Milling'),
				('REIT - Specialty'),
				('REIT - Retail'),
				('REIT - Residential'),
				('REIT - Office'),
				('REIT - Mortgage'),
				('REIT - Industrial'),
				('REIT - Hotel & Motel'),
				('REIT - Healthcare Facilities'),
				('REIT - Diversified'),
				('Real Estate - Services'),
				('Real Estate - Diversified'),
				('Real Estate - Development'),
				('Real Estate - General'),
				('Information Technology Services'),
				('Hardware, Equipment & Parts'),
				('Computer Hardware'),
				('Electronic Gaming & Multimedia'),
				('Software - Services'),
				('Software - Infrastructure'),
				('Software - Application'),
				('Semiconductors'),
				('Media & Entertainment'),
				('Communication Equipment'),
				('Technology Distributors'),
				('Consumer Electronics'),
				('Renewable Utilities'),
				('Regulated Water'),
				('Regulated Gas'),
				('Regulated Electric'),
				('Independent Power Producers'),
				('Diversified Utilities'),
				('General Utilitie')
			;
		"#,
		// Industries Custom
		r#"
			INSERT IGNORE INTO industry
				(industry)
			VALUES
				('Decentralized Exchange'),
				('Decentralized Protocol'),
				('Stablecoin')
			;
		"#,
	],
};

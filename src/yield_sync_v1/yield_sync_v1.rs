use std::vec;

use crate::database_builder::DatabaseBuilder;
use crate::database_builder::DatabaseDefinition;


pub struct YieldSyncV1
{}


impl DatabaseBuilder for YieldSyncV1
{
	fn new() -> Self
	{
		Self
		{}
	}

	fn database_definition(&self) -> DatabaseDefinition
	{
		return DatabaseDefinition {
			database_name: "yield_sync_v1".to_string(),

			tables: vec![
				// Level 0 tables (no foreign keys)
				vec![
					// sec_submission_file_hash
					r#"
						CREATE TABLE sec_submission_file_hash (
							id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
							submission_file_name VARCHAR(1024) NOT NULL UNIQUE,
							hash BINARY(64) NOT NULL
						) ENGINE=InnoDB;
					"#,
					// industry
					r#"
						CREATE TABLE IF NOT EXISTS industry (industry VARCHAR(255) NOT NULL PRIMARY KEY);
					"#,
					// query_cryptocurrency
					r#"
						CREATE TABLE IF NOT EXISTS query_cryptocurrency (
							id INT AUTO_INCREMENT PRIMARY KEY,
							last_updated DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
							query VARCHAR(20) NOT NULL UNIQUE
						);
					"#,
					// sector
					r#"
						CREATE TABLE IF NOT EXISTS sector (sector VARCHAR(255) NOT NULL PRIMARY KEY);
					"#,
					// user
					r#"
						CREATE TABLE IF NOT EXISTS user (
							id INT AUTO_INCREMENT PRIMARY KEY,

							admin TINYINT(1) NOT NULL DEFAULT 0,
							verified TINYINT(1) NOT NULL DEFAULT 0,

							email VARCHAR(255) NOT NULL UNIQUE,
							password VARCHAR(255) NOT NULL,

							created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
						);
					"#,
				],

				// Level 1 tables (foreign keys to level 0)
				vec![
					// asset
					r#"
						CREATE TABLE IF NOT EXISTS asset (
							id INT AUTO_INCREMENT PRIMARY KEY,

							industry VARCHAR(255) NOT NULL,
							FOREIGN KEY (industry) REFERENCES industry(industry) ON DELETE CASCADE,

							sector VARCHAR(255) NOT NULL,
							FOREIGN KEY (sector) REFERENCES sector(sector) ON DELETE CASCADE,

							name VARCHAR(255) NOT NULL,
							type VARCHAR(20) NOT NULL CHECK (type IN ('security','cryptocurrency')),

							updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
						);
					"#,
					// portfolio
					r#"
						CREATE TABLE IF NOT EXISTS portfolio (
							id INT AUTO_INCREMENT PRIMARY KEY,

							user_id INT NOT NULL,
							FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

							name VARCHAR(255) NOT NULL,

							created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
						);
					"#,
					// recovery
					r#"
						CREATE TABLE IF NOT EXISTS recovery (
							id INT AUTO_INCREMENT PRIMARY KEY,

							user_id INT NOT NULL UNIQUE,
							FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

							pin CHAR(6) NOT NULL CHECK (CHAR_LENGTH(pin) = 6),
							attempts TINYINT UNSIGNED NOT NULL DEFAULT 0 CHECK (attempts <= 3),
							created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
						);
					"#,
					// verification
					r#"
						CREATE TABLE IF NOT EXISTS verification (
							id INT AUTO_INCREMENT PRIMARY KEY,

							user_id INT NOT NULL UNIQUE,
							FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

							pin CHAR(6) NOT NULL CHECK (CHAR_LENGTH(pin) = 6),

							attempts TINYINT UNSIGNED NOT NULL DEFAULT 0 CHECK (attempts <= 3),

							created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
						);
					"#,
				],

				// Level 2 tables (foreign keys to level 1)
				vec![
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
				],

				// Level 3 tables (foreign keys to level 2)
				vec![
					// cryptocurrency_platform
					r#"
						CREATE TABLE IF NOT EXISTS cryptocurrency_platform (
							cryptocurrency_id VARCHAR(255) NOT NULL,
							FOREIGN KEY (cryptocurrency_id) REFERENCES cryptocurrency(coingecko_id) ON DELETE CASCADE,

							id INT PRIMARY KEY AUTO_INCREMENT,

							platform VARCHAR(50) NOT NULL,
							address VARCHAR(100) NOT NULL
						);
					"#,
					// security_exchange_ticker
					r#"
						CREATE TABLE IF NOT EXISTS security_exchange_ticker (
							id INT PRIMARY KEY AUTO_INCREMENT,

							security_cik VARCHAR(12) NOT NULL,
							FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

							exchange VARCHAR(10) NOT NULL,

							ticker VARCHAR(10) NOT NULL,

							UNIQUE KEY uniq_exchange_ticker (exchange, ticker)
						);
					"#,
					/*
					* security_estimated_earnings_and_revenue
					*
					* This data is not provided by the SEC. This must be retrived from a third-party source.
					*
					* @notice Example Massive Inc. API response:
						{
							 "symbol": "NVDA",
							 "date": "2025-05-28",
							 "epsActual": 0.81,
							 "epsEstimated": 0.737,
							 "revenueActual": 44062000000,
							 "revenueEstimated": 43334160366,
							 "lastUpdated": "2025-08-22"
						}
					*/
					r#"
						CREATE TABLE IF NOT EXISTS security_estimated_earnings_and_revenue (
							security_cik VARCHAR(12) NOT NULL,

							report_date DATE NOT NULL,

							eps_estimated DECIMAL(12,6) DEFAULT NULL,

							revenue_estimated BIGINT DEFAULT NULL,

							PRIMARY KEY (security_cik, report_date),

							FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE
						);
					"#,
					// security_filing
					r#"
						CREATE TABLE IF NOT EXISTS security_filing (
							accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

							security_cik VARCHAR(12) NOT NULL,
							FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

							form VARCHAR(32) NOT NULL,

							filing_date DATE NOT NULL,

							report_date DATE NULL,

							acceptance DATETIME NOT NULL,

							-- Indexes
							INDEX idx_filing_form (form),
							INDEX idx_filing_filing_date (filing_date),
							INDEX idx_filing_report_date (report_date),
							INDEX idx_filing_cik_report_date (security_cik, report_date)
						);
					"#,
				],

				// Level 4 tables (foreign keys to level 3)
				vec![
					/*
					* filing_earnings_per_share_basic
					*
					* Example SEC Object
					*
						"EarningsPerShareBasic.units.USD/shares[0]": {
							 "start": "2006-10-01",
							 "end": "2007-09-29",
							 "val": 4.04,
							 "accn": "0001193125-09-214859",
							 "fy": 2009,
							 "fp": "FY",
							 "form": "10-K",
							 "filed": "2009-10-27"
						}
					*/
					r#"
						CREATE TABLE IF NOT EXISTS filing_earnings_per_share_basic (
							security_filing_accession_number VARCHAR(20) NOT NULL,
							FOREIGN KEY (security_filing_accession_number) REFERENCES security_filing(
								accession_number
							) ON DELETE CASCADE,

							earnings_per_share DECIMAL(12,6) DEFAULT NULL
						);
					"#,
					/*
					* filing_assets
					*
					* This is the sum of AssetsCurrent and AssetsNonCurrent
					*
					* Example SEC Object
					*
						"facts.us-gaap.Assets.units.USD[0]": {
							"end": "2008-09-27",
							"val": 39572000000,
							"accn": "0001193125-09-153165",
							"fy": 2009,
							"fp": "Q3",
							"form": "10-Q",
							"filed": "2009-07-22"
						},
					 */
					r#"
						CREATE TABLE IF NOT EXISTS filing_assets (
							security_filing_accession_number VARCHAR(20) NOT NULL,
							FOREIGN KEY (security_filing_accession_number) REFERENCES security_filing(
								accession_number
							) ON DELETE CASCADE,

							end DATE NOT NULL,

							fp VARCHAR(2) NOT NULL,

							fy VARCHAR(4) NOT NULL,

							val DECIMAL(20,2) NOT NULL,

							-- Constraints
							UNIQUE KEY security_filing_accession_number_filed_end (
								security_filing_accession_number,
								end
							),

							INDEX idx_end (end)
						);
					"#,
					/*
					* security_common_stock_shares_outstanding
					*
					* If not returned, then the value from the security_entity_common_stock_shares_outstanding table should
					* be used.
					*
					* Example SEC Object
					*
						"facts.us-gaap.CommonStockSharesOutstanding.units.shares[0]": {
							"end": "2008-09-27",
							"val": 888325973,
							"accn": "0001193125-09-153165",
							"fy": 2009,
							"fp": "Q3",
							"form": "10-Q",
							"filed": "2009-07-22"
						}
					*/
					r#"
						CREATE TABLE IF NOT EXISTS filing_common_stock_shares_outstanding (
							security_filing_accession_number VARCHAR(20) NOT NULL,
							FOREIGN KEY (security_filing_accession_number) REFERENCES security_filing(
								accession_number
							) ON DELETE CASCADE,

							end DATE NOT NULL,

							fp VARCHAR(2) NOT NULL,

							fy VARCHAR(4) NOT NULL,

							val DECIMAL(20,2) NOT NULL
						);
					"#,
					/*
					* security_entity_common_stock_shares_outstanding
					*
					* This should be considered as the fallback value if nothing is returned from the
					* security_common_stock_shares_outstanding table.
					*
					* Example SEC Object
					*
						"facts.dei.EntityCommonStockSharesOutstanding.units.shares[0]" {
							"end": "2008-09-27",
							"val": 888325973,
							"accn": "0001193125-09-153165",
							"fy": 2009,
							"fp": "Q3",
							"form": "10-Q",
							"filed": "2009-07-22"
						}
					*/
					r#"
						CREATE TABLE IF NOT EXISTS filing_entity_common_stock_shares_outstanding (
							security_filing_accession_number VARCHAR(20) NOT NULL,
							FOREIGN KEY (security_filing_accession_number) REFERENCES security_filing(
								accession_number
							) ON DELETE CASCADE,

							end DATE NOT NULL,

							fp VARCHAR(2) NOT NULL,

							fy VARCHAR(4) NOT NULL,

							val DECIMAL(20,2) NOT NULL
						);
					"#,
					/*
					* filing_revenue_from_contract_with_customer
					*
					* Includes with and without assessed tax
					*
					* Example SEC Objects
					*
						"facts.us-gaap.RevenueFromContractWithCustomerExcludingAssessedTax.units.USD[0]": {
							"val": 123456789,
							"start": "2025-01-01",
							"end": "2025-12-31",
							"accn": "0000123456-25-000001",
							"fy": 2025,
							"fp": "FY",
							"form": "10-K",
							"filed": "2026-02-28"
						}

						"facts.us-gaap.RevenueFromContractWithCustomerIncludingAssessedTax.units.USD[0]": {
							"val": 123456789,
							"start": "2025-01-01",
							"end": "2025-12-31",
							"accn": "0000123456-25-000001",
							"fy": 2025,
							"fp": "FY",
							"form": "10-K",
							"filed": "2026-02-28"
						}
					*/
					r#"
						CREATE TABLE IF NOT EXISTS filing_revenue_from_contract_with_customer (
							security_filing_accession_number VARCHAR(20) NOT NULL,
							FOREIGN KEY (security_filing_accession_number) REFERENCES security_filing(
								accession_number
							) ON DELETE CASCADE,

							excluding_assessed_tax DECIMAL(20,2) NOT NULL,
							including_assessed_tax DECIMAL(20,2) NOT NULL
						);
					"#,
				],
			],

			triggers: vec![
				// Before Insert - portfolio_asset
				r#"
					CREATE TRIGGER IF NOT EXISTS before_insert_portfolio_asset
					BEFORE INSERT ON portfolio_asset
					FOR EACH ROW
					BEGIN
						DECLARE total_allocation DECIMAL(5,2);
						SELECT COALESCE(SUM(percent_allocation), 0)
						INTO total_allocation
						FROM portfolio_asset
						WHERE portfolio_id = NEW.portfolio_id;

						IF total_allocation + NEW.percent_allocation > 100 THEN
							SIGNAL SQLSTATE '45000'
							SET MESSAGE_TEXT = '[before insert] Total percent allocation for the portfolio exceeds 100';
						END IF;
					END;
				"#,
				// Before Update - portfolio_asset
				r#"
					CREATE TRIGGER IF NOT EXISTS before_update_portfolio_asset
					BEFORE UPDATE ON
						portfolio_asset
					FOR EACH ROW
					BEGIN
						DECLARE total_allocation DECIMAL(5,2);

						SELECT COALESCE(SUM(percent_allocation), 0)
						INTO total_allocation
						FROM portfolio_asset
						WHERE portfolio_id = NEW.portfolio_id
						AND id != OLD.id;

						IF total_allocation + NEW.percent_allocation > 100 THEN
							SIGNAL SQLSTATE '45000'
							SET MESSAGE_TEXT = '[before update] Total percent allocation for the portfolio exceeds 100';
						END IF;
					END;
				"#,
			],

			views: vec![
				// Level 0 views (no reliance on views)
				vec![
					/*
					* v_security_estimated_and_actual_earnings_and_revenue
					* Computed value
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_estimated_and_actual_earnings_and_revenue AS
							SELECT
								s.cik AS security_cik,
								sf.accession_number,
								sf.report_date AS actual_report_date,
								fepsb.earnings_per_share AS actual_eps,
								frfcwc.including_assessed_tax AS actual_revenue_including_tax,
								frfcwc.excluding_assessed_tax AS actual_revenue_excluding_tax,
								seear.report_date AS estimated_report_date,
								seear.eps_estimated AS estimated_eps,
								seear.revenue_estimated AS estimated_revenue
							FROM security s

							LEFT JOIN
								security_filing sf
							ON
								s.cik = sf.security_cik

							LEFT JOIN
								filing_earnings_per_share_basic fepsb
							ON
								sf.accession_number = fepsb.security_filing_accession_number

							LEFT JOIN
								filing_revenue_from_contract_with_customer frfcwc
							ON
								sf.accession_number = frfcwc.security_filing_accession_number

							LEFT JOIN
								security_estimated_earnings_and_revenue seear
							ON
								s.cik = seear.security_cik
							AND
								sf.report_date = seear.report_date
						;
					"#,
					/*
					* Security assets
					* This view combines security filing assets with security filing details.
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_assets AS
							SELECT
								sf.security_cik,
								sf.accession_number,
								sf.report_date,
								sf.filing_date,
								sf.form,
								fa.end,
								fa.fp,
								fa.fy,
								fa.val AS assets

							FROM filing_assets fa

							LEFT JOIN
								security_filing sf
							ON
								fa.security_filing_accession_number = sf.accession_number
						;
					"#,
					/*
					* Security common shares outstanding (from filings)
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_common_shares_outstanding AS
							SELECT
								sf.security_cik,
								sf.accession_number,
								sf.report_date,
								sf.filing_date,
								sf.form,
								fcsso.end,
								fcsso.val AS shares_outstanding

							FROM filing_common_stock_shares_outstanding fcsso

							LEFT JOIN
								security_filing sf
							ON
								fcsso.security_filing_accession_number = sf.accession_number
						;
					"#,
					/*
					* Security entity common shares outstanding (from filings)
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_entity_common_shares_outstanding AS
							SELECT
								sf.security_cik,
								sf.accession_number,
								sf.report_date,
								sf.filing_date,
								sf.form,
								fecsso.end,
								fecsso.val AS shares_outstanding

							FROM filing_entity_common_stock_shares_outstanding fecsso

							LEFT JOIN
								security_filing sf
							ON
								fecsso.security_filing_accession_number = sf.accession_number
						;
					"#,
				],
				// Level 1 views (reliance on level 0 views)
				vec![
					/*
					* Security assets (latest)
					* Uses the "end" date from the filing, falling back to the filing date if not available.
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_assets_latest AS
							SELECT t.*
							FROM (
								SELECT
									vsa.*,
									ROW_NUMBER() OVER (
										PARTITION BY
											vsa.security_cik
										ORDER BY
										    COALESCE(vsa.end, vsa.filing_date) DESC,
										    vsa.accession_number DESC
									) AS rn
								FROM v_security_assets vsa
								WHERE vsa.assets IS NOT NULL
							) t
							WHERE t.rn = 1
						;
					"#,
					/*
					* Security common shares outstanding (latest)
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_common_shares_outstanding_latest AS
							SELECT t.*
							FROM (
								SELECT
									vss.*,
									ROW_NUMBER() OVER (
										PARTITION BY
											vss.security_cik
										ORDER BY
										    COALESCE(vss.end, vss.filing_date) DESC,
										    vss.accession_number DESC
									) AS rn
								FROM v_security_common_shares_outstanding vss
								WHERE vss.shares_outstanding IS NOT NULL
							) t
							WHERE t.rn = 1
						;
					"#,
					/*
					* Security entity common shares outstanding (latest)
					*/
					r#"
						CREATE OR REPLACE VIEW v_security_entity_common_shares_outstanding_latest AS
							SELECT t.*
							FROM (
								SELECT
									vss.*,
									ROW_NUMBER() OVER (
										PARTITION BY
											vss.security_cik
										ORDER BY
										    COALESCE(vss.end, vss.filing_date) DESC,
										    vss.accession_number DESC
									) AS rn
								FROM v_security_entity_common_shares_outstanding vss
								WHERE vss.shares_outstanding IS NOT NULL
							) t
							WHERE t.rn = 1
						;
					"#,
				],
				// Level 2 views (reliance on level 1 views)
				vec![
					/*
					* Aggregated data for what is a "stock"
					*/
					r#"
						CREATE OR REPLACE VIEW v_stock AS
							SELECT
								s.cik,

								st.ticker AS symbol,
								st.exchange,

								a.industry,
								a.sector,
								a.name,

								-- Company info
								s.business_street1 AS address,
								s.ceo,
								s.business_city AS city,
								s.business_state AS state,
								s.business_zip AS zip,
								s.business_country AS country,
								s.phone,
								s.website,
								s.description,

								-- Employees / IPO
								s.full_time_employees,
								s.ipo_date,

								-- Legacy-compatible placeholders
								NULL AS is_etf,

								-- Pricing
								s.price_on_refresh,

								-- Shares outstanding
								COALESCE(
									vscsol.shares_outstanding,
									vsecsol.shares_outstanding
								) AS share_class_shares_outstanding,

								-- Not implemented yet
								NULL AS weighted_shares_outstanding,

								-- Timestamp equivalent
								a.updated_at AS refreshed_on

							FROM security s

							JOIN asset a
								ON s.asset_id = a.id

							LEFT JOIN
								v_security_common_shares_outstanding_latest vscsol
							ON
								vscsol.security_cik = s.cik

							LEFT JOIN
								v_security_entity_common_shares_outstanding_latest vsecsol
							ON
								vsecsol.security_cik = s.cik

							LEFT JOIN
								security_exchange_ticker st
							ON
								s.cik = st.security_cik

							ORDER BY s.cik, st.ticker
						;
					"#
				],
			],

			initial_data: vec![
				// Sectors
				r#"
					INSERT IGNORE INTO sector
						(sector)
					VALUES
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
						('Utilities')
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
						('Other'),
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
						('General Utilities')
					;
				"#,
				// Industries Custom
				r#"
					INSERT IGNORE INTO industry
						(industry)
					VALUES
						('Decentralized Exchange'),
						('Decentralized Protocol'),
						('Other'),
						('Stablecoin')
					;
				"#,
			],
		};
	}

	fn migrate_data(&self) -> Result<(), Box<dyn std::error::Error>>
	{
		println!("Migrating data from old database to new database..");

		println!("Data migrated successfully.");

		Ok(())
	}
}

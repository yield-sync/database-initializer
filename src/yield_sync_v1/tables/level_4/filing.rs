pub static FILING_TABLE_LEVEL_4: &[&'static str; 6] = &[
	/*
	* filing_earnings_per_share_basic
	* One row per filing: the basic EPS of the filing's own quarter (a 10-K's row is its fourth quarter, the year minus
	* the first three).
	* Example SEC Object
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
			filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			earnings_per_share DECIMAL(12,6) DEFAULT NULL
		);
	"#,

	/*
	* filing_assets - This is the sum of AssetsCurrent and AssetsNonCurrent
	*
	* Example SEC Object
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
			filing_accession_number VARCHAR(20) NOT NULL,
			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			end DATE NOT NULL,

			fp VARCHAR(2) NOT NULL,

			fy VARCHAR(4) NOT NULL,

			val DECIMAL(20,2) NOT NULL,

			-- Constraints
			UNIQUE KEY filing_accession_number_filed_end (
				filing_accession_number,
				end
			),

			INDEX idx_end (end)
		);
	"#,

	/*
	* filing_common_stock_shares_outstanding
	* If not returned, then the value from the filing_entity_common_stock_shares_outstanding table should be used.
	*
	* Example SEC Object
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
			filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			end DATE NOT NULL,

			fp VARCHAR(2) NOT NULL,

			fy VARCHAR(4) NOT NULL,

			val DECIMAL(20,2) NOT NULL
		);
	"#,

	/*
	* filing_entity_common_stock_shares_outstanding
	* This should be considered as the fallback value if nothing is returned from the
	* filing_common_stock_shares_outstanding table.
	*
	* Example SEC Object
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
			filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			end DATE NOT NULL,

			fp VARCHAR(2) NOT NULL,

			fy VARCHAR(4) NOT NULL,

			val DECIMAL(20,2) NOT NULL
		);
	"#,

	/*
	* filing_liabilities
	*
	* Example SEC Object
		"facts.us-gaap.Liabilities.units.USD[0]": {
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
		CREATE TABLE IF NOT EXISTS filing_liabilities (
			filing_accession_number VARCHAR(20) NOT NULL,
			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			end DATE NOT NULL,

			fp VARCHAR(2) NOT NULL,

			fy VARCHAR(4) NOT NULL,

			val DECIMAL(20,2) NOT NULL,

			-- Constraints
			UNIQUE KEY filing_accession_number_filed_end (
				filing_accession_number,
				end
			),

			INDEX idx_end (end)
		);
	"#,

	/*
	* filing_revenue_from_contract_with_customer
	* Includes with and without assessed tax. One row per filing: the revenue of the filing's own quarter (a 10-K's row
	* is its fourth quarter, the year minus the first three).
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
			filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
			FOREIGN KEY (filing_accession_number) REFERENCES filing(
				accession_number
			) ON DELETE CASCADE,

			-- Companies usually report one of the two concepts; the other is NULL
			excluding_assessed_tax DECIMAL(20,2) NULL DEFAULT NULL,
			including_assessed_tax DECIMAL(20,2) NULL DEFAULT NULL
		);
	"#,
];

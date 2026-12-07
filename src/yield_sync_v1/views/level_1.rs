pub static VIEWS_LEVEL_1: &[&'static str; 6] = &[
	/*
	* Security assets (latest)
	* Uses the "end" date from the filing, falling back to the filing date if not available.
	*
	* This view references the level 0 view v_security_assets and uses a window function to select the latest row per
	* security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_assets_latest;"#,
	r#"
		CREATE VIEW v_security_assets_latest AS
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
	*
	* This view references the level 0 view v_security_common_shares_outstanding and uses a window function to select
	* the latest row per security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_common_shares_outstanding_latest;"#,
	r#"
		CREATE VIEW v_security_common_shares_outstanding_latest AS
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
	*
	* This view references the level 0 view v_security_entity_common_shares_outstanding and uses a window function to
	* select the latest row per security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding_latest;"#,
	r#"
		CREATE VIEW v_security_entity_common_shares_outstanding_latest AS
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
];

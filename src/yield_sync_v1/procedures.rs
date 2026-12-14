/*
* Stored procedures. Each create_* procedure writes the asset row and its detail rows (security and security_profile,
* or cryptocurrency) in one transaction: any error rolls them all back and is re-raised to the caller with its original
* message.
*
* @dev Do not CALL these inside an open transaction: START TRANSACTION here implicitly commits it.
* Each returns the new asset id as a one-row result set (SELECT asset_id).
*/
pub static PROCEDURES: &[&'static str] = &[
	/*
	* create_security
	*
	* Asset gets sector and industry "Other" until something fills them in.
	*/
	r#"DROP PROCEDURE IF EXISTS create_security;"#,
	r#"
		CREATE PROCEDURE create_security(
			IN p_cik VARCHAR(12),
			IN p_name VARCHAR(255),
			IN p_business_city VARCHAR(255),
			IN p_business_country VARCHAR(255),
			IN p_business_state VARCHAR(255),
			IN p_business_street1 VARCHAR(255),
			IN p_business_zip VARCHAR(255),
			IN p_description TEXT,
			IN p_ein VARCHAR(12),
			IN p_entity_type VARCHAR(255),
			IN p_phone VARCHAR(255),
			IN p_sic VARCHAR(12),
			IN p_website VARCHAR(255)
		)
		BEGIN
			DECLARE v_asset_id INT;

			-- Any error: undo both inserts, then pass the original error back to the caller
			DECLARE EXIT HANDLER FOR SQLEXCEPTION
			BEGIN
				ROLLBACK;
				RESIGNAL;
			END;

			START TRANSACTION;

			INSERT INTO asset (industry, sector, name, `type`) VALUES ('Other', 'Other', p_name, 'security');

			SET v_asset_id = LAST_INSERT_ID();

			INSERT INTO security (asset_id, cik) VALUES (v_asset_id, p_cik);

			INSERT INTO security_profile (
				security_cik,
				business_city,
				business_country,
				business_state,
				business_street1,
				business_zip,
				description,
				ein,
				entity_type,
				phone,
				sic,
				website
			) VALUES (
				p_cik,
				p_business_city,
				p_business_country,
				p_business_state,
				p_business_street1,
				p_business_zip,
				p_description,
				p_ein,
				p_entity_type,
				p_phone,
				p_sic,
				p_website
			);

			COMMIT;

			SELECT v_asset_id AS asset_id;
		END;
	"#,

	/*
	* create_cryptocurrency
	*
	* A sector / industry that is NULL or not in the sector / industry tables falls back to "Other" /
	* "Decentralized Protocol" instead of failing on the foreign key.
	*/
	r#"DROP PROCEDURE IF EXISTS create_cryptocurrency;"#,
	r#"
		CREATE PROCEDURE create_cryptocurrency(
			IN p_coingecko_id VARCHAR(255),
			IN p_symbol VARCHAR(50),
			IN p_name VARCHAR(255),
			IN p_sector VARCHAR(255),
			IN p_industry VARCHAR(255)
		)
		BEGIN
			DECLARE v_asset_id INT;

			-- Any error: undo both inserts, then pass the original error back to the caller
			DECLARE EXIT HANDLER FOR SQLEXCEPTION
			BEGIN
				ROLLBACK;
				RESIGNAL;
			END;

			START TRANSACTION;

			INSERT INTO asset (industry, sector, name, `type`) VALUES (
				COALESCE((SELECT i.industry FROM industry i WHERE i.industry = p_industry), 'Decentralized Protocol'),
				COALESCE((SELECT s.sector FROM sector s WHERE s.sector = p_sector), 'Other'),
				p_name,
				'cryptocurrency'
			);

			SET v_asset_id = LAST_INSERT_ID();

			INSERT INTO cryptocurrency (asset_id, coingecko_id, symbol) VALUES (v_asset_id, p_coingecko_id, p_symbol);

			COMMIT;

			SELECT v_asset_id AS asset_id;
		END;
	"#,
];

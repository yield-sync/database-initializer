pub static TRIGGERS: &[&'static str] = &[
	// Before Insert - position
	r#"DROP TRIGGER IF EXISTS before_insert_position;"#,
	r#"
		CREATE TRIGGER before_insert_position
		BEFORE INSERT ON position
		FOR EACH ROW
		BEGIN
			DECLARE total_allocation DECIMAL(5,2);
			SELECT COALESCE(SUM(percent_allocation), 0)
			INTO total_allocation
			FROM position
			WHERE portfolio_id = NEW.portfolio_id;

			IF total_allocation + NEW.percent_allocation > 100 THEN
				SIGNAL SQLSTATE '45000'
				SET MESSAGE_TEXT = '[before insert] Total percent allocation for the portfolio exceeds 100';
			END IF;
		END;
	"#,

	// Before Update - position
	r#"DROP TRIGGER IF EXISTS before_update_position;"#,
	r#"
		CREATE TRIGGER before_update_position
		BEFORE UPDATE ON position
		FOR EACH ROW
		BEGIN
			DECLARE total_allocation DECIMAL(5,2);

			SELECT COALESCE(SUM(percent_allocation), 0)
			INTO total_allocation
			FROM position
			WHERE portfolio_id = NEW.portfolio_id
			  AND id != OLD.id;

			IF total_allocation + NEW.percent_allocation > 100 THEN
				SIGNAL SQLSTATE '45000'
				SET MESSAGE_TEXT = '[before update] Total percent allocation for the portfolio exceeds 100';
			END IF;
		END;
	"#,
];

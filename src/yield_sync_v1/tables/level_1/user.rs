pub static USER_TABLE_LEVEL_1: &[&'static str] = &[
	// recovery
	r#"
		CREATE TABLE IF NOT EXISTS recovery (
			user_id INT NOT NULL UNIQUE,
			FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			pin CHAR(6) NOT NULL CHECK (CHAR_LENGTH(pin) = 6),
			attempts TINYINT UNSIGNED NOT NULL DEFAULT 0 CHECK (attempts <= 3),
			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
		);
	"#,

	// verification
	r#"
		CREATE TABLE IF NOT EXISTS verification (
			user_id INT NOT NULL UNIQUE,
			FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			pin CHAR(6) NOT NULL CHECK (CHAR_LENGTH(pin) = 6),

			attempts TINYINT UNSIGNED NOT NULL DEFAULT 0 CHECK (attempts <= 3),

			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
		);
	"#,
];

pub static PORTFOLIO_TABLE_LEVEL_1: &[&'static str; 1] = &[
	// portfolio
	r#"
		CREATE TABLE IF NOT EXISTS portfolio (
			user_id INT NOT NULL,
			FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			name VARCHAR(255) NOT NULL,

			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
		);
	"#,
];

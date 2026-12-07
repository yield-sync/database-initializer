pub static BASIC_TABLE_LEVEL_0: &[&'static str; 2] = &[
	// industry
	"CREATE TABLE IF NOT EXISTS industry (industry VARCHAR(255) NOT NULL PRIMARY KEY);",

	// sector
	"CREATE TABLE IF NOT EXISTS sector (sector VARCHAR(255) NOT NULL PRIMARY KEY);",
];

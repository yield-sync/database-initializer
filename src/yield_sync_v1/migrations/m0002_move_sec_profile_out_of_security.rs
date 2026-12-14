/**
* The SEC submissions columns move to the rebuilt table security_profile. security keeps what identifies the stock and
* what can't be pulled again from the SEC.
*/
pub static M0002_MOVE_SEC_PROFILE_OUT_OF_SECURITY: &[&'static str] = &[
	r#"
		ALTER TABLE security
			DROP COLUMN sic,
			DROP COLUMN ein,
			DROP COLUMN entity_type,
			DROP COLUMN website,
			DROP COLUMN phone,
			DROP COLUMN description,
			DROP COLUMN business_street1,
			DROP COLUMN business_street2,
			DROP COLUMN business_city,
			DROP COLUMN business_state,
			DROP COLUMN business_country,
			DROP COLUMN business_zip,
			DROP COLUMN mailing_street1,
			DROP COLUMN mailing_street2,
			DROP COLUMN mailing_city,
			DROP COLUMN mailing_state,
			DROP COLUMN mailing_country,
			DROP COLUMN mailing_zip
		;
	"#,
];

#[cfg(feature = "random")]
use rand::{SeedableRng, rngs::StdRng};

#[cfg(feature = "random")]
use crate::GtinType;
use crate::{GTIN, GtinError, NumberSystem};

#[test]
fn parse_formats() {
    let cases = vec![
        ("071720539774", "UPC-A"),
        ("0041303073414", "UPC-A"),
        ("04182635", "UPC-E"),
        ("04940308", "UPC-E"),
        // Valid as EAN-8 but not as UPC-E (its UPC-E check digit would be 5).
        ("04182634", "EAN-8"),
        // Valid under both check-digit rules; UPC-E takes precedence.
        ("01123456", "UPC-E"),
        ("52013485", "EAN-8"),
        ("8595701530526", "EAN-13"),
        ("00012345678905", "GTIN-14"),
        // Expanded short formats normalize to their canonical 8-digit form.
        ("041800000265", "UPC-E"),
        ("000052013485", "EAN-8"),
        ("0000052013485", "EAN-8"),
        ("00000052013485", "EAN-8"),
    ];

    for (input, expected_format) in cases {
        let gtin = GTIN::try_from(input).unwrap();
        assert_eq!(gtin.format_name(), expected_format, "input: {input}");
    }
}

#[test]
fn determine_number_system() {
    let cases = vec![
        ("8595701 530526", NumberSystem::General),
        ("8595701 542376", NumberSystem::General),
        ("8 595682 148871", NumberSystem::General),
        ("0 71720 53977 4", NumberSystem::General),
        ("0 41420 06785 3", NumberSystem::General),
        ("5201 3485", NumberSystem::General),
        ("9783161484100", NumberSystem::Isbn),
        ("9772434561006", NumberSystem::Issn),
        ("02 45678 1 0543 9", NumberSystem::StoreUse),
    ];

    for (input, expected) in &cases {
        let gtin = GTIN::try_from(*input).unwrap();
        assert_eq!(gtin.number_system(), *expected, "input: {input}");
    }
}

#[test]
fn determine_country_code() {
    let cases = vec![
        ("8595701 530526", Some("CZ")),
        ("8595701 542376", Some("CZ")),
        ("8 595682 148871", Some("CZ")),
        ("8 410175 086501", Some("ES")),
        ("0 71720 53977 4", Some("US")),
        ("0 41420 06785 3", Some("US")),
        ("0 123450 3", Some("US")),
        ("5201 3485", Some("GR")),
        ("02 45678 1 0543 9", None),
    ];

    for (input, expected) in &cases {
        let gtin = GTIN::try_from(*input).unwrap();
        assert_eq!(gtin.country_code(), *expected, "input: {input}");
    }
}

#[test]
fn reject_invalid_checksum() {
    let result = GTIN::try_from("071720539775");
    assert_eq!(result, Err(GtinError::InvalidChecksum));
}

#[test]
fn reject_invalid_length() {
    let result = GTIN::try_from("12345");
    assert_eq!(result, Err(GtinError::InvalidLength(5)));
}

#[test]
fn display_outputs_digits_only() {
    let gtin = GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]);
    assert_eq!(gtin.to_string(), "071720539774");
}

#[test]
fn format_name() {
    assert_eq!(
        GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]).format_name(),
        "UPC-A"
    );
    assert_eq!(
        GTIN::Ean13([8, 5, 9, 5, 7, 0, 1, 5, 3, 0, 5, 2, 6]).format_name(),
        "EAN-13"
    );
}

#[test]
fn parse_from_str_trait() {
    let gtin: GTIN = "071720539774".parse().unwrap();
    assert_eq!(gtin, GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]));
}

#[test]
fn explicit_parse_ean8() {
    // "01123456" is valid under both check-digit rules, so try_from
    // classifies it as UPC-E, but parse_ean8 forces EAN-8.
    let gtin = GTIN::parse_ean8("01123456").unwrap();
    assert_eq!(gtin.format_name(), "EAN-8");
}

#[test]
fn explicit_parse_upce() {
    let gtin = GTIN::parse_upce("04940308").unwrap();
    assert_eq!(gtin.format_name(), "UPC-E");

    // Valid EAN-8, but its check digit doesn't match the expanded UPC-A.
    assert_eq!(
        GTIN::parse_upce("04182634"),
        Err(GtinError::InvalidChecksum)
    );
    // UPC-E must start with number system digit 0.
    assert_eq!(
        GTIN::parse_upce("52013485"),
        Err(GtinError::InvalidChecksum)
    );
}

#[test]
fn as_gtin14_converts_all_formats() {
    let cases = [
        ("04182635", "00041800000265"),       // UPC-E
        ("52013485", "00000052013485"),       // EAN-8
        ("04182634", "00000004182634"),       // EAN-8 with a leading zero
        ("071720539774", "00071720539774"),   // UPC-A
        ("8595701530526", "08595701530526"),  // EAN-13
        ("10012345678902", "10012345678902"), // GTIN-14
    ];

    for (input, expected) in cases {
        let gtin14 = GTIN::try_from(input).unwrap().as_gtin14();
        assert!(matches!(gtin14, GTIN::Gtin14(_)));
        assert_eq!(gtin14.to_string(), expected, "input: {input}");
    }
}

#[test]
fn ambiguous_eight_digit_input_has_two_gtin14_keys() {
    let input = "01123456";
    let ean8 = GTIN::parse_ean8(input).unwrap();
    let upce = GTIN::parse_upce(input).unwrap();
    assert_eq!(ean8.as_gtin14().to_string(), "00000001123456");
    assert_eq!(upce.as_gtin14().to_string(), "00011234000056");

    // With number system 1, only the EAN-8 interpretation is supported.
    let input = "11123453";
    assert!(GTIN::parse_upce(input).is_err());
    assert_eq!(
        GTIN::try_from(input).unwrap().as_gtin14().to_string(),
        "00000011123453"
    );
}

#[test]
fn gtin14_round_trips_all_short_codes_starting_with_zero_or_one() {
    fn assert_round_trip(short: GTIN, stored: String) {
        let key = short.as_gtin14();
        assert_eq!(key.to_string(), stored, "short code: {short}");
        let reparsed = GTIN::try_from(stored.as_str()).unwrap();
        assert_eq!(reparsed.as_gtin14(), key, "stored key: {stored}");
    }

    for body in 0..1_000_000u32 {
        let mut digits = [0; 8];
        let mut rest = body;
        for digit in digits[1..7].iter_mut().rev() {
            *digit = (rest % 10) as u8;
            rest /= 10;
        }

        let upca = crate::util::expand_upce_to_upca(&digits[1..7]).unwrap();
        digits[7] = upca.digits()[11];
        assert_round_trip(GTIN::UpcE(digits), format!("00{upca}"));

        for prefix in [0, 1] {
            digits[0] = prefix;
            digits[7] = crate::util::calculate_checksum_digit(&digits[..7]);
            let ean8 = GTIN::Ean8(digits);
            assert_round_trip(ean8, format!("000000{ean8}"));
        }
    }
}

#[test]
fn as_upce_recovers_expanded_upce() {
    // A UPC-E expanded to its UPC-A form compresses back exactly.
    let upce = GTIN::try_from("04182635").unwrap();
    let expanded = upce.as_upca().unwrap();
    assert_eq!(expanded.format_name(), "UPC-A");
    assert_eq!(expanded.as_upce(), Some(upce));

    // UPC-E passes through unchanged.
    assert_eq!(upce.as_upce(), Some(upce));
}

#[test]
fn as_upce_rejects_unsuppressible_codes() {
    // A UPC-A whose digits don't match any zero-suppression pattern.
    assert_eq!(GTIN::try_from("071720539774").unwrap().as_upce(), None);
    // Other formats never convert.
    assert_eq!(GTIN::try_from("52013485").unwrap().as_upce(), None);
    assert_eq!(GTIN::try_from("8595701530526").unwrap().as_upce(), None);
}

#[test]
fn as_ean8_recovers_zero_padded_ean8() {
    let ean8 = GTIN::try_from("52013485").unwrap();

    let padded_upca = GTIN::UpcA([0, 0, 0, 0, 5, 2, 0, 1, 3, 4, 8, 5]);
    let padded_ean13 = GTIN::Ean13([0, 0, 0, 0, 0, 5, 2, 0, 1, 3, 4, 8, 5]);
    let padded_gtin14 = GTIN::Gtin14([0, 0, 0, 0, 0, 0, 5, 2, 0, 1, 3, 4, 8, 5]);
    assert_eq!(padded_upca.as_ean8(), Some(ean8));
    assert_eq!(padded_ean13.as_ean8(), Some(ean8));
    assert_eq!(padded_gtin14.as_ean8(), Some(ean8));

    // EAN-8 passes through unchanged.
    assert_eq!(ean8.as_ean8(), Some(ean8));
}

#[test]
fn as_ean8_rejects_non_padded_codes() {
    // Ordinary codes with real digits in the padding positions.
    assert_eq!(GTIN::try_from("071720539774").unwrap().as_ean8(), None);
    assert_eq!(GTIN::try_from("8595701530526").unwrap().as_ean8(), None);
    // Trailing 8 digits start with 0, so this is not treated as a padded
    // EAN-8, matching the crate's leading-digit format heuristic.
    assert_eq!(GTIN::try_from("0000004182634").unwrap().as_ean8(), None);
    // UPC-E never converts to EAN-8.
    assert_eq!(GTIN::try_from("04182635").unwrap().as_ean8(), None);
}

#[test]
fn parse_normalizes_expanded_short_formats() {
    // An expanded UPC-E parses to the same value as its 8-digit form.
    assert_eq!(
        GTIN::try_from("041800000265").unwrap(),
        GTIN::try_from("04182635").unwrap()
    );

    // A zero-padded EAN-8 parses to the same value as its 8-digit form,
    // whatever the padded length.
    let ean8 = GTIN::try_from("52013485").unwrap();
    for padded in ["000052013485", "0000052013485", "00000052013485"] {
        assert_eq!(GTIN::try_from(padded).unwrap(), ean8, "input: {padded}");
    }

    // A code qualifying as both a zero-padded EAN-8 and a suppressible
    // UPC-A normalizes to EAN-8: GS1 reserves the leading-zeros space
    // for GTIN-8.
    assert_eq!(
        GTIN::try_from("000070000009").unwrap().format_name(),
        "EAN-8"
    );

    // Codes that are not expansions parse unchanged.
    assert_eq!(
        GTIN::try_from("071720539774").unwrap().format_name(),
        "UPC-A"
    );
    assert_eq!(
        GTIN::try_from("0000004182634").unwrap().format_name(),
        "UPC-A"
    );
    assert_eq!(
        GTIN::try_from("00012345678905").unwrap().format_name(),
        "GTIN-14"
    );
}

#[test]
fn parse_normalizes_non_canonical_upce() {
    // UPC-A 012000000058 fits all four zero-suppression patterns, so four
    // UPC-E codes expand to it. GS1 assigns the one from the first pattern,
    // and every spelling parses to that one.
    let canonical = GTIN::UpcE([0, 1, 2, 0, 0, 5, 0, 8]);
    for spelling in ["01200508", "01200538", "01200548", "01200058"] {
        assert_eq!(GTIN::try_from(spelling), Ok(canonical), "input: {spelling}");
        assert_eq!(
            GTIN::parse_upce(spelling),
            Ok(canonical),
            "input: {spelling}"
        );
    }
    assert_eq!(GTIN::try_from("012000000058"), Ok(canonical));

    // A canonical UPC-E parses unchanged.
    assert_eq!(GTIN::try_from("04182635").unwrap().to_string(), "04182635");

    // The check digit is still validated before a code is normalized.
    assert_eq!(
        GTIN::parse_upce("01200059"),
        Err(GtinError::InvalidChecksum)
    );
}

#[test]
fn every_upce_parses_to_the_canonical_code() {
    for body in 0..1_000_000u32 {
        let mut digits = [0; 8];
        let mut rest = body;
        for digit in digits[1..7].iter_mut().rev() {
            *digit = (rest % 10) as u8;
            rest /= 10;
        }
        let upca = crate::util::expand_upce_to_upca(&digits[1..7]).unwrap();
        digits[7] = upca.digits()[11];
        let input = GTIN::UpcE(digits).to_string();

        // The parsed code identifies the same UPC-A as the input, and it is
        // the UPC-E that the UPC-A compresses to.
        let parsed = GTIN::try_from(input.as_str()).unwrap();
        assert_eq!(parsed.as_upca(), Some(upca), "input: {input}");
        assert_eq!(upca.as_upce(), Some(parsed), "input: {input}");
        assert_eq!(GTIN::parse_upce(&input), Ok(parsed), "input: {input}");

        // The 8-digit and 12-digit spellings parse to the same value. The
        // exception is an expansion that is also a zero-padded EAN-8, where
        // the EAN-8 interpretation of the 12-digit spelling wins.
        let from_expansion = GTIN::try_from(upca.to_string().as_str()).unwrap();
        if upca.as_ean8().is_none() {
            assert_eq!(from_expansion, parsed, "input: {input}");
        } else {
            assert_eq!(from_expansion.format_name(), "EAN-8", "input: {input}");
        }
    }
}

#[test]
fn len() {
    assert_eq!(GTIN::try_from("071720539774").unwrap().len(), 12);
    assert_eq!(GTIN::try_from("8595701530526").unwrap().len(), 13);
    assert_eq!(GTIN::try_from("52013485").unwrap().len(), 8);
}

#[test]
#[cfg(feature = "random")]
fn generate_random_gtins_of_requested_type() {
    let mut rng = StdRng::seed_from_u64(42);

    for gtin_type in GtinType::ALL {
        for _ in 0..50 {
            let gtin = GTIN::random_of_type_with_rng(gtin_type, &mut rng);
            let serialized = gtin.to_string();
            let reparsed = GTIN::try_from(serialized.as_str()).unwrap();

            assert_eq!(gtin.gtin_type(), gtin_type);
            assert_eq!(gtin.format_name(), gtin_type.format_name());
            assert_eq!(gtin.len(), gtin_type.digit_count());
            assert_eq!(reparsed, gtin);
        }
    }
}

#[test]
#[cfg(feature = "random")]
fn generate_random_gtins_with_random_type() {
    let mut rng = StdRng::seed_from_u64(123);

    for _ in 0..50 {
        let gtin = GTIN::random_with_rng(&mut rng);
        let serialized = gtin.to_string();

        assert!(GtinType::ALL.contains(&gtin.gtin_type()));
        assert_eq!(GTIN::try_from(serialized.as_str()).unwrap(), gtin);
    }
}

#[test]
#[cfg(feature = "random")]
fn random_upce_is_recovered_from_its_expansions() {
    // More than one UPC-E can expand to the same UPC-A, and an expansion can
    // also be a zero-padded EAN-8. Parsing an expansion returns one code
    // only, so a random UPC-E has to be that code: otherwise its 8-digit and
    // expanded spellings would parse to different values. The seed and the
    // number of draws are enough to reach both cases if they are not
    // excluded: about 9% of UPC-E bodies are non-canonical, and about 0.05%
    // expand to a zero-padded EAN-8.
    let mut rng = StdRng::seed_from_u64(7);

    for _ in 0..20_000 {
        let upce = GTIN::random_of_type_with_rng(GtinType::UpcE, &mut rng);
        let upca = upce.as_upca().unwrap();
        let ean13 = upce.as_ean13().unwrap();

        assert_eq!(upca.as_upce(), Some(upce), "UPC-E: {upce}");
        assert_eq!(upca.as_ean8(), None, "UPC-E: {upce}");
        assert_eq!(GTIN::try_from(upca.to_string().as_str()), Ok(upce));
        assert_eq!(GTIN::try_from(ean13.to_string().as_str()), Ok(upce));
    }
}

// serde tests

#[test]
#[cfg(feature = "serde")]
fn serialize_upca() {
    let gtin = GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]);
    let serialized = serde_json::to_string(&gtin).unwrap();
    assert_eq!(serialized, "\"071720539774\"");
}

#[test]
#[cfg(feature = "serde")]
fn deserialize_upca_with_spaces() {
    let data = "\"0 71720 53977 4\"";
    let deserialized: GTIN = serde_json::from_str(data).unwrap();
    match deserialized {
        GTIN::UpcA(digits) => assert_eq!(digits, [0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]),
        _ => panic!("Deserialized to incorrect type"),
    }
}

#[test]
#[cfg(feature = "serde")]
fn deserialize_upca_with_missing_initial_zero() {
    let data = "\"71720 53977 4\"";
    let deserialized: GTIN = serde_json::from_str(data).unwrap();
    match deserialized {
        GTIN::UpcA(digits) => assert_eq!(digits, [0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]),
        _ => panic!("Deserialized to incorrect type"),
    }
}

#[test]
#[cfg(feature = "serde")]
fn round_trip_serialization() {
    let gtin = GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]);
    let serialized = serde_json::to_string(&gtin).unwrap();
    let deserialized: GTIN = serde_json::from_str(&serialized).unwrap();
    assert_eq!(gtin, deserialized);
}

#[test]
#[cfg(feature = "serde")]
fn json_serialize_product() {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Product {
        name: String,
        gtin: GTIN,
    }
    let product = Product {
        name: "Oreo".to_string(),
        gtin: GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]),
    };
    let serialized = serde_json::to_string(&product).unwrap();
    assert_eq!(serialized, r#"{"name":"Oreo","gtin":"071720539774"}"#);
}

#[test]
#[cfg(feature = "serde")]
fn json_deserialize_product() {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Product {
        name: String,
        gtin: GTIN,
    }
    let json_data = r#"{"name":"Oreo","gtin":"0 71720 53977 4"}"#;
    let deserialized: Product = serde_json::from_str(json_data).unwrap();
    let expected = Product {
        name: "Oreo".to_string(),
        gtin: GTIN::UpcA([0, 7, 1, 7, 2, 0, 5, 3, 9, 7, 7, 4]),
    };
    assert_eq!(deserialized, expected);
}

#[test]
#[cfg(feature = "serde")]
fn deserialize_invalid_gtin() {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Product {
        name: String,
        gtin: GTIN,
    }
    // Invalid GTIN, check digit should be 4, not 5
    let json_data = r#"{"name":"Oreo","gtin":"071720539775"}"#;
    let result: Result<Product, serde_json::Error> = serde_json::from_str(json_data);
    assert!(
        result.is_err(),
        "Expected deserialization to fail with an invalid GTIN"
    );
}

#[test]
#[cfg(feature = "sqlx")]
fn sqlx_postgres_traits_are_available() {
    fn assert_type<T>()
    where
        T: sqlx::Type<sqlx::Postgres>,
    {
    }

    fn assert_encode<T>()
    where
        T: sqlx::Type<sqlx::Postgres>,
        for<'q> T: sqlx::Encode<'q, sqlx::Postgres>,
    {
    }

    fn assert_decode<T>()
    where
        for<'r> T: sqlx::Decode<'r, sqlx::Postgres>,
    {
    }

    assert_type::<GTIN>();
    assert_type::<Option<GTIN>>();
    assert_encode::<GTIN>();
    assert_encode::<Option<GTIN>>();
    assert_decode::<GTIN>();
    assert_decode::<Option<GTIN>>();
}

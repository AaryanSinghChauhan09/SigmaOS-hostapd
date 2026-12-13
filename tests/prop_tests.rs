//! Property-based tests for SigmaOS-hostapd (P1–P3).
#![forbid(unsafe_code)]

use hostapd::hostapd::{parse, validate};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // P1 — parse never panics on arbitrary input.
    #[test]
    fn parse_never_panics(s in ".*") {
        let _ = parse(&s);
    }

    // P2 — validate never panics on arbitrary input.
    #[test]
    fn validate_never_panics(s in ".*") {
        let conf = parse(&s);
        let _ = validate(&conf);
    }

    // P3 — round-trip key lookup: a key inserted via config text is returned
    // verbatim by get().
    #[test]
    fn round_trip_key_lookup(
        key in "[a-z][a-z0-9_]{0,30}",
        value in "[a-zA-Z0-9_. -]{1,64}",
    ) {
        // Avoid shadowing reserved keys that have normalisation side-effects.
        prop_assume!(key != "hw_mode");

        let conf_text = format!("{key}={value}\n");
        let conf = parse(&conf_text);
        // The parser trims whitespace from the value.
        let expected = value.trim();
        assert_eq!(
            conf.get(&key),
            Some(expected),
            "round-trip failed for key={key:?} value={value:?}"
        );
    }
}

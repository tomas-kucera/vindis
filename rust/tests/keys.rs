mod common;

use common::*;
use vindis::*;

#[test]
fn every_case_reads_as_expected() {
    let keys = [(TEST_KEY, public_of(&TEST_SECRET))];
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys: &keys,
        refused: &[REFUSED],
    };
    for case in cases(&keys) {
        assert_eq!(product.read(&case.key), case.expected, "{}", case.name);
    }
}

#[test]
fn the_file_for_other_libraries_is_current() {
    let written = std::fs::read_to_string(file()).expect("testdata/vectors.json");
    assert!(written == vectors(), "run the `vectors` example");
}

#[test]
fn no_changed_or_shortened_key_is_accepted() {
    let keys = [(1, public_of(&[7; 32]))];
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys: &keys,
        refused: &[],
    };
    let key = product.sign(&full(), 1, &[7; 32]).unwrap();
    for at in product.prefix.len() + 1..key.len() {
        let mut bytes = key.clone().into_bytes();
        if bytes[at] != b'-' {
            bytes[at] = if bytes[at] == b'A' { b'B' } else { b'A' };
            let text = String::from_utf8(bytes).unwrap();
            assert!(product.read(&text).is_err(), "letter {at}");
        }
        assert!(product.read(&key[..at]).is_err(), "cut at {at}");
    }
}

#[test]
fn features_open_by_date_or_by_name() {
    let dated = plain();
    let today = day("2030-01-01");
    assert!(dated.opens("a", day("2028-01-05"), today));
    assert!(!dated.opens("a", day("2028-01-06"), today));
    let granted = full();
    assert!(granted.grants("export.pdf", day("2028-01-01")));
    assert!(granted.grants("beta-1", day("2027-06-30")));
    assert!(!granted.grants("beta-1", day("2027-07-01")));
    assert!(!granted.grants("other", day("2027-01-05")));
    assert!(granted.opens("x", day("2040-01-01"), day("2029-03-31")));
    assert!(!granted.opens("export.pdf", day("2027-01-01"), day("2029-04-01")));
}

#[test]
fn what_makes_no_licence_is_not_signed() {
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys: &[],
        refused: &[],
    };
    let sign = |licence: Licence| product.sign(&licence, 1, &[7; 32]);
    let owner = |owner: &str| Licence {
        owner: owner.into(),
        ..plain()
    };
    assert!(sign(owner(" ")).is_err());
    assert!(sign(owner("a\nb")).is_err());
    assert!(sign(owner(&"x".repeat(LONGEST_OWNER + 1))).is_err());
    let grant = |feature: &str| Grant {
        feature: feature.into(),
        ends: None,
    };
    for features in [
        vec![grant("A")],
        vec![grant("")],
        vec![grant("a"), grant("a")],
    ] {
        assert!(
            sign(Licence {
                features,
                ..plain()
            })
            .is_err()
        );
    }
    let number = 1 << 48;
    assert!(sign(Licence { number, ..plain() }).is_err());
}

#[test]
fn every_list_reads_as_expected() {
    let keys = [(TEST_KEY, public_of(&TEST_SECRET))];
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys: &[],
        refused: &[],
    };
    for case in list_cases() {
        assert_eq!(
            product.read_list(&case.text, &keys),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn a_refused_licence_warns_for_two_weeks() {
    let seen = day("2027-01-05");
    let warned = Standing::Warned {
        stops: day("2027-01-19"),
    };
    assert_eq!(Standing::of(seen, seen), warned);
    assert_eq!(Standing::of(seen, day("2027-01-18")), warned);
    assert_eq!(Standing::of(seen, day("2027-01-19")), Standing::Refused);
}

#[test]
fn numbers_and_lists_are_read() {
    assert_eq!(name_of(0x0a3f_92c1_77e0), "0A3F-92C1-77E0");
    assert_eq!(number_of("0A3F-92C1-77E0"), Some(0x0a3f_92c1_77e0));
    assert_eq!(number_of("0A3F"), None);
    let text = format!("# a note\n\n1 {}\n", to_hex(&[9; 32]));
    assert_eq!(read_keys(&text), Some(vec![(1, [9; 32])]));
    assert_eq!(read_keys("2 zz"), None);
    assert_eq!(
        read_refused("0A3F-92C1-77E0\n"),
        Some(vec![0x0a3f_92c1_77e0])
    );
    assert_eq!(read_refused("nonsense"), None);
}

#[test]
fn an_app_gets_through_its_starts() {
    for (run, result, _) in ran() {
        let got = result.map(|checked| (checked.today, checked.stops));
        assert_eq!(got, run.expected, "{}", run.name);
    }
}

#[test]
fn what_is_kept_survives_its_text() {
    for (run, _, kept) in ran() {
        let text = kept.to_string();
        assert_eq!(Kept::read(&text), kept, "{}", run.name);
        // A store may change the line ends; the list is still good.
        let other = Kept::read(&text.replace('\n', "\r\n"));
        assert_eq!(
            other.to_string().replace("\r\n", "\n"),
            text,
            "{}",
            run.name
        );
    }
    for text in ["", "nonsense", "Vindis kept 2\nlatest: 2027-01-05\n"] {
        assert_eq!(Kept::read(text), Kept::default(), "{text}");
    }
}

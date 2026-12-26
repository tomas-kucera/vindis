//! The cases every reading library must agree on.

use vindis::*;

pub const REFUSED: u64 = 0x0bad_0bad_0bad;

pub fn file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/vectors.json")
}

pub fn day(text: &str) -> Day {
    Day::read(text).expect("a day")
}

pub fn plain() -> Licence {
    Licence {
        kind: 0,
        number: 0x0a3f_92c1_77e0,
        issued: day("2027-01-05"),
        updates_until: Some(day("2028-01-05")),
        ends: None,
        people: 12,
        owner: "Jiří Žlutý, a.s.".into(),
        features: Vec::new(),
    }
}

pub fn full() -> Licence {
    Licence {
        kind: 7,
        updates_until: None,
        ends: Some(day("2029-03-31")),
        features: vec![
            Grant {
                feature: "export.pdf".into(),
                ends: None,
            },
            Grant {
                feature: "beta-1".into(),
                ends: Some(day("2027-06-30")),
            },
        ],
        ..plain()
    }
}

pub struct Case {
    pub name: &'static str,
    pub key: String,
    pub expected: Result<Licence, Error>,
}

pub fn cases(keys: &[(u8, [u8; 32])]) -> Vec<Case> {
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys,
        refused: &[REFUSED],
    };
    let sign = |licence: &Licence| {
        product
            .sign(licence, TEST_KEY, &TEST_SECRET)
            .expect("signed")
    };
    let payload = |licence: &Licence| product.payload_of(licence, TEST_KEY).expect("payload");
    let seal = |mut bytes: Vec<u8>| {
        let length = (bytes.len() as u16).to_be_bytes();
        bytes[1..3].copy_from_slice(&length);
        product.seal(&bytes, &TEST_SECRET).expect("sealed")
    };
    let with_field = |tag: u8| {
        let mut bytes = payload(&plain());
        bytes.extend([tag, 1, 0]);
        seal(bytes)
    };
    let good = sign(&plain());
    let mut changed = good.clone().into_bytes();
    let at = changed.len() - 20;
    changed[at] = if changed[at] == b'A' { b'B' } else { b'A' };
    let other = Product {
        id: "other",
        ..product
    };
    let case = |name, key, expected| Case {
        name,
        key,
        expected,
    };
    vec![
        case("plain", good.clone(), Ok(plain())),
        case("ends and features", sign(&full()), Ok(full())),
        case(
            "lower case, spaces",
            format!("  {}\r\n", good.to_lowercase().replace('-', " ")),
            Ok(plain()),
        ),
        case("unknown optional field", with_field(200), Ok(plain())),
        case("unknown required field", with_field(100), Err(Error::Newer)),
        case("empty", String::new(), Err(Error::NotAKey)),
        case(
            "other prefix",
            good.replacen("EXAMPLE", "OTHER", 1),
            Err(Error::NotAKey),
        ),
        case("prefix only", "EXAMPLE-".into(), Err(Error::NotWhole)),
        case(
            "cut off",
            good[..good.len() - 20].into(),
            Err(Error::NotWhole),
        ),
        case("twice", format!("{good}{good}"), Err(Error::Wrong)),
        case("spare letter", format!("{good}A"), Err(Error::Wrong)),
        case(
            "a letter changed",
            String::from_utf8(changed).expect("text"),
            Err(Error::Wrong),
        ),
        case(
            "signed for another product",
            other
                .sign(&plain(), TEST_KEY, &TEST_SECRET)
                .expect("signed"),
            Err(Error::Wrong),
        ),
        case(
            "unknown signing key",
            product.sign(&plain(), 9, &[9; 32]).expect("signed"),
            Err(Error::Newer),
        ),
        case(
            "false signing key",
            product.sign(&plain(), TEST_KEY, &[9; 32]).expect("signed"),
            Err(Error::Wrong),
        ),
        // Made with the secret of the test key. A check that is not strict takes it.
        case(
            "signature of small order",
            "EXAMPLE-AEACN7YA-BI7ZFQLX-4AFAEC3P-AAGBISTJ-YWM4HLJA-YW6WY5LU-YO6SYIDB-FZZS4AIA-AAAAAAAA-AAAAAAAA-AAAAAAAA-AAAAAAAA-AAAAAAAA-AAAAAAAA-L4WZBLEO-FDVPBBND-J32PDYOL-RIZ2WSY4-7ZQXNEXE-IKAK5CKR-2QBA".into(),
            Err(Error::Wrong),
        ),
        case(
            "newer format",
            {
                let mut bytes = payload(&plain());
                bytes[0] = 2;
                seal(bytes)
            },
            Err(Error::Newer),
        ),
        case(
            "refused",
            sign(&Licence {
                number: REFUSED,
                ..plain()
            }),
            Err(Error::Refused),
        ),
    ]
}

pub struct ListCase {
    pub name: &'static str,
    pub text: String,
    pub expected: Result<RefusedList, ListError>,
}

pub fn list_cases() -> Vec<ListCase> {
    let product = Product {
        id: "example",
        prefix: "EXAMPLE",
        keys: &[],
        refused: &[],
    };
    let list = RefusedList {
        number: 7,
        issued: day("2027-01-05"),
        refused: vec![REFUSED, 0x0a3f_92c1_77e0],
    };
    let good = product.sign_list(&list, TEST_KEY, &TEST_SECRET);
    let empty = RefusedList {
        refused: Vec::new(),
        ..list.clone()
    };
    let other = Product {
        id: "other",
        ..product
    };
    let case = |name, text, expected| ListCase {
        name,
        text,
        expected,
    };
    vec![
        case("plain", good.clone(), Ok(list.clone())),
        case(
            "nobody refused",
            product.sign_list(&empty, TEST_KEY, &TEST_SECRET),
            Ok(empty),
        ),
        case(
            "other line ends",
            good.replace('\n', "\r\n"),
            Ok(list.clone()),
        ),
        case("empty", String::new(), Err(ListError::NotAList)),
        case(
            "a web page",
            "<!doctype html>".into(),
            Err(ListError::NotAList),
        ),
        case(
            "newer format",
            good.replacen("refused 1", "refused 2", 1),
            Err(ListError::Newer),
        ),
        case(
            "a line taken out",
            good.replacen("0BAD-0BAD-0BAD\n", "", 1),
            Err(ListError::Wrong),
        ),
        case(
            "cut off",
            good[..good.len() - 20].into(),
            Err(ListError::Wrong),
        ),
        case(
            "signed for another product",
            other.sign_list(&list, TEST_KEY, &TEST_SECRET),
            Err(ListError::Wrong),
        ),
        case(
            "unknown list key",
            product.sign_list(&list, 9, &[9; 32]),
            Err(ListError::Newer),
        ),
        case(
            "false list key",
            product.sign_list(&list, TEST_KEY, &[9; 32]),
            Err(ListError::Wrong),
        ),
    ]
}

fn quoted(text: &str) -> String {
    let inner = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    format!("\"{inner}\"")
}

fn optional(day: Option<Day>) -> String {
    day.map_or("null".into(), |d| quoted(&d.to_string()))
}

fn licence(l: &Licence) -> String {
    let features: Vec<String> = l
        .features
        .iter()
        .map(|g| {
            format!(
                "{{\"feature\": {}, \"ends\": {}}}",
                quoted(&g.feature),
                optional(g.ends)
            )
        })
        .collect();
    format!(
        "{{\"kind\": {}, \"number\": {}, \"issued\": {}, \"updatesUntil\": {}, \"ends\": {}, \
         \"people\": {}, \"owner\": {}, \"features\": [{}]}}",
        l.kind,
        quoted(&l.name()),
        optional(Some(l.issued)),
        optional(l.updates_until),
        optional(l.ends),
        l.people,
        quoted(&l.owner),
        features.join(", ")
    )
}

pub fn vectors() -> String {
    let public = public_of(&TEST_SECRET);
    let cases: Vec<String> = cases(&[(TEST_KEY, public)])
        .iter()
        .map(|c| {
            let expected = match &c.expected {
                Ok(l) => format!("\"licence\": {}", licence(l)),
                Err(error) => format!("\"error\": \"{error:?}\""),
            };
            format!(
                "    {{\"name\": {}, \"key\": {}, {expected}}}",
                quoted(c.name),
                quoted(&c.key)
            )
        })
        .collect();
    let lists: Vec<String> = list_cases()
        .iter()
        .map(|c| {
            let expected = match &c.expected {
                Ok(l) => {
                    let refused: Vec<String> =
                        l.refused.iter().map(|n| quoted(&name_of(*n))).collect();
                    format!(
                        "\"list\": {{\"number\": {}, \"issued\": {}, \"refused\": [{}]}}",
                        l.number,
                        quoted(&l.issued.to_string()),
                        refused.join(", ")
                    )
                }
                Err(error) => format!("\"error\": \"{error:?}\""),
            };
            format!(
                "    {{\"name\": {}, \"text\": {}, {expected}}}",
                quoted(c.name),
                quoted(&c.text)
            )
        })
        .collect();
    format!(
        "{{\n  \"product\": \"example\",\n  \"prefix\": \"EXAMPLE\",\n  \"publicKeys\": \
         {{\"{TEST_KEY}\": \"{}\"}},\n  \"refused\": [\"{}\"],\n  \"cases\": [\n{}\n  ],\n  \"lists\": [\n{}\n  ]\n}}\n",
        to_hex(&public),
        name_of(REFUSED),
        cases.join(",\n"),
        lists.join(",\n")
    )
}

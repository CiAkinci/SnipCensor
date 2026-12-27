mod common;
use common::*;
use snipcensor_core::profile::CustomPattern;
use snipcensor_core::{Category::*, Detector, Profile, RuleError};

#[test]
fn vendor_tokens_are_covered_in_full() {
    let d = only(ApiKey);
    for t in [
        github_token(),
        j(&[
            "github",
            "_pat_",
            "11ABCDEFG0aBcDeFgHiJkL_mNoPqRsTuVwXyZ012345",
        ]),
        j(&["AK", "IA", "IOSFODNN7EXAMPLE"]),
        j(&["sk", "_test_", "Qm7Zr2Kp9Xw4Lt8Vb3Nc6Hd1"]),
        j(&["sk", "-ant-", "api03-Ab3dEf6hIj9kLmN0pQrS"]),
        j(&["xo", "xb-", "2048123456-7Hk2Lm9Qp4Rs6Tv8"]),
        j(&["gl", "pat-", "x9Yk2Lm4Np6Qr8St0Uv"]),
        j(&["AI", "za", "SyD3m0K3yN0tR34lButL00ksL1k31t9"]),
        jwt(),
    ] {
        has(&d, ApiKey, &format!("key {t} end"), &t);
    }
}

#[test]
fn ocr_noise_inside_tokens_is_tolerated() {
    let d = only(ApiKey);
    // lost underscore, extra space after the prefix, extra space mid-token
    has(
        &d,
        ApiKey,
        &j(&["gh", "p R7xK2mQ9vT4nW8bL1cY6"]),
        &j(&["gh", "p R7xK2mQ9vT4nW8bL1cY6"]),
    );
    has(
        &d,
        ApiKey,
        &j(&["gh", "p_ R7xK2mQ9vT4nW8bL1cY6"]),
        &j(&["gh", "p_ R7xK2mQ9vT4nW8bL1cY6"]),
    );
    has(
        &d,
        ApiKey,
        &j(&["gh", "p_R7xK2mQ9vT4nW8 bL1cY6d end"]),
        &j(&["gh", "p_R7xK2mQ9vT4nW8 bL1cY6d"]),
    );
}

#[test]
fn bearer_value_without_vendor_prefix() {
    has(
        &only(ApiKey),
        ApiKey,
        "Authorization: Bearer a1b2c3d4e5f6g7h8",
        "a1b2c3d4e5f6g7h8",
    );
    assert!(matched(&only(ApiKey), &["Bearer authentication is supported"]).is_empty());
}

#[test]
fn wrapped_token_covers_every_line_and_nothing_else() {
    let t = jwt();
    let (a, b) = (format!("Bearer {}", &t[..33]), &t[33..73]);
    let c = &t[73..];
    let lines = [a.as_str(), b, c, "HTTP/2 200"];
    let r = regions(&only(ApiKey), &lines);
    assert_eq!(r.len(), 1, "one value, one region");
    assert_eq!(r[0].rects.len(), 3);
    assert!(r[0].rects[0].contains(&cell(0, 7, 33)));
    assert!(r[0].rects[1].contains(&cell(1, 0, 40)));
    assert!(r[0].rects[2].contains(&cell(2, 0, c.len() as i32)));
}

#[test]
fn next_assignment_is_not_treated_as_a_wrap() {
    let a = format!("GITHUB_TOKEN={}", github_token());
    for next in [
        "REGION2=eu-west-1",
        "AWS_KEY_ID2-AB12CD34EF56",
        "AWS KEY_ID=AB12CD34EF56",
    ] {
        let got = regions(&only(ApiKey), &[&a, next, "next words"]);
        assert_eq!(got.len(), 1, "{next}");
        assert_eq!(got[0].rects.len(), 1, "{next}");
    }
}

#[test]
fn private_key_block_is_covered_to_the_end_marker() {
    let begin = j(&["-----BEGIN ", "PRIVATE KEY-----"]);
    let end = j(&["-----END ", "PRIVATE KEY-----"]);
    let lines = [
        begin.as_str(),
        "MIIEvQIBADANBgkqhkiG9w0",
        "Zm9vYmFyMTIzNDU2Nzg5MA",
        end.as_str(),
        "after",
    ];
    let r = regions(&only(ApiKey), &lines);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].rects.len(), 4);
}

#[test]
fn key_value_secrets() {
    let d = only(Password);
    has(
        &d,
        Password,
        "DB_PASSWORD=correct-horse-42",
        "correct-horse-42",
    );
    has(
        &d,
        Password,
        r#""client_secret": "Vq8-staple-77""#,
        r#""Vq8-staple-77""#,
    );
    has(&d, Password, "password: hunter2", "hunter2");
    has(&d, Password, "api-key => 9f8e7d6c", "9f8e7d6c");
    has(&d, Password, "Şifre: Gizli-2026", "Gizli-2026");
    has(
        &d,
        Password,
        "redis://cache:Plum-Cart-580redis.x/0",
        "cache:Plum-Cart-580redis.x",
    ); // '@' lost
    assert!(matched(
        &d,
        &["open http://localhost:3000/login or https://example.com:8443"]
    )
    .is_empty());
    assert!(matched(&d, &["the auth: field is outdated"]).is_empty());
    assert!(matched(&d, &["Authorization: Bearer"]).is_empty());
    has(&d, Password, "Password: Bearer-9x", "Bearer-9x");
    // Text alone never excuses a value, see raster::is_label.
    has(&d, Password, "Password: SECRET", "SECRET");
    has(
        &d,
        Password,
        "postgres://billing:Tr0ub4dor@db.example.com/app",
        "billing:Tr0ub4dor",
    );
    // '=' misread by OCR
    has(
        &d,
        Password,
        "DB PASSWORDEcorrect-horse-42",
        "correct-horse-42",
    );
    has(
        &d,
        Password,
        "DB_PASSWORD-correct-horse-42",
        "correct-horse-42",
    );
}

#[test]
fn password_label_with_value_in_a_separate_block() {
    let mut p = page(&["Password:"]);
    p.lines.push(line_at("hunter2-staging", 260, 20));
    let got = only(Password).detect(&p);
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].spans[0].line, got[0].spans[0].end), (1, 15));
}

#[test]
fn emails() {
    let d = only(Email);
    has(
        &d,
        Email,
        "write to dana.demo+x@mail.example.co.uk now",
        "dana.demo+x@mail.example.co.uk",
    );
    has(
        &d,
        Email,
        "ADMIN_EMAIL=dana. demo@examp le. com",
        "dana. demo@examp le. com",
    );
    has(
        &d,
        Email,
        "ADMIN_EMAIL=dana.demoGexample.com",
        "dana.demoGexample.com",
    );
    has(
        &d,
        Email,
        "ADMIN_EMAIL-dana.demo@example.com",
        "dana.demo@example.com",
    );
    has(
        &d,
        Email,
        "user=tay lor@example. com attempts=3",
        "tay lor@example. com",
    );
    has(&d, Email, "Ask sam@example.org. Thanks", "sam@example.org");
    assert!(matched(&d, &["follow @example on the forum", "email: required"]).is_empty());
}

#[test]
fn ip_addresses() {
    let d = only(IpAddress);
    has(
        &d,
        IpAddress,
        "host 10.24.8.113:5432 up",
        "10.24.8.113:5432",
    );
    has(&d, IpAddress, "net 192.0.2.0/24", "192.0.2.0/24");
    has(&d, IpAddress, "server 10.0.42.7 build 3", "10.0.42.7");
    has(&d, IpAddress, "from 198.51100.23", "198.51100.23"); // one dot lost
    has(
        &d,
        IpAddress,
        "addr 2001:db8::8a2e:370:7334 ok",
        "2001:db8::8a2e:370:7334",
    );
    for no in [
        "10.4.2",
        "999.1.1.1",
        "version 10.4.2.1",
        "127.0.0.1",
        "0.0.0.0",
        "1.2.3.4.5",
        "at 12:14:09",
        "std::io::Read",
        "::1",
    ] {
        assert!(matched(&d, &[no]).is_empty(), "{no}");
    }
}

#[test]
fn phones_by_region() {
    let d = only(Phone);
    has(&d, Phone, "call +1 202-555-0143 today", "+1 202-555-0143");
    has(&d, Phone, "Mobile: +44 7700 900123", "+44 7700 900123"); // reserved for fiction
    has(&d, Phone, "Phone: 0555 000 00 00", "0555 000 00 00");
    has(&d, Phone, "or (202) 555-0178", "(202) 555-0178");
    for no in [
        "order 20261227-4491",
        "on 2026-12-27 at 12",
        "27.12.2026 14:05",
        "Order 1234 5678 9012",
        "id 2025550143",
    ] {
        assert!(matched(&d, &[no]).is_empty(), "{no}");
    }
    let mut p = Profile::personal();
    p.phone_regions = vec!["US".into()];
    assert!(matched(&Detector::new(&p).unwrap(), &["Phone: 0555 000 00 00"]).is_empty());
}

#[test]
fn cards_and_ibans() {
    has(
        &only(Card),
        Card,
        "Card: 4242 4242 4242 4242",
        "4242 4242 4242 4242",
    );
    has(&only(Card), Card, "378282246310005", "378282246310005");
    // Right layout, wrong checksum: probably one misread digit, still offered.
    has(
        &only(Card),
        Card,
        "4242 4242 4242 4243",
        "4242 4242 4242 4243",
    );
    assert!(matched(&only(Card), &["4242424242424243", "9999888877776666"]).is_empty());
    has(
        &only(Iban),
        Iban,
        "IBAN GB82 WEST 1234 5698 7654 32 BIC",
        "GB82 WEST 1234 5698 7654 32",
    );
    has(
        &only(Iban),
        Iban,
        "TR330006100519786457841326",
        "TR330006100519786457841326",
    );
    assert!(matched(&only(Iban), &["GB82 WEST 1234 5698 7654 33"]).is_empty());
}

#[test]
fn hosts_and_user_paths() {
    has(
        &only(Hostname),
        Hostname,
        "at redis. staging. internal: 6379",
        "redis. staging. internal: 6379",
    );
    has(
        &only(Hostname),
        Hostname,
        "ssh db01.prod.internal:5432",
        "db01.prod.internal:5432",
    );
    assert!(matched(&only(Hostname), &["www.example.com", "a local shop"]).is_empty());
    has(
        &only(UserPath),
        UserPath,
        "/Users/danademo/Library",
        "danademo",
    );
    has(&only(UserPath), UserPath, r"C:\Users\Dana\Desktop", "Dana");
}

#[test]
fn prose_and_placeholders_are_left_alone() {
    let d = everything();
    for no in [
        "The password field is required.",
        "Token authentication is optional.",
        "password: ********",
        "secret: null",
        "api_key: ${API_KEY}",
        "Commit 9f2c1ab fixes the tokenizer.",
        "bypass: enabled",
        "ghost writers wanted",
        "crates/platform/src/watcher_backend_factory.rs",
    ] {
        assert!(
            matched(&d, &[no]).is_empty(),
            "{no}: {:?}",
            matched(&d, &[no])
        );
    }
}

#[test]
fn random_run_does_not_cover_the_variable_name() {
    let v = "Zq8Xv3Nw6Rt1Yb5Kc9Mf2Lp7Hd";
    has(
        &only(RandomString),
        RandomString,
        &format!("DEPLOY_KEY_ID-{v}"),
        v,
    );
    has(
        &only(RandomString),
        RandomString,
        &format!("DEPLOY_KEY_ID={v}"),
        v,
    );
}

#[test]
fn category_off_means_no_match() {
    let mut p = Profile::everything();
    p.categories.remove(&Email);
    let d = Detector::new(&p).unwrap();
    assert!(matched(&d, &["dana.demo@example.com"])
        .iter()
        .all(|(c, _)| *c != Email));
}

#[test]
fn custom_terms_and_patterns() {
    let mut p = Profile::everything();
    p.custom_terms = vec!["Project Bluebird".into()];
    p.custom_patterns = vec![CustomPattern {
        name: "customer".into(),
        pattern: r"CUST-\d{5}".into(),
    }];
    let d = Detector::new(&p).unwrap();
    has(&d, Custom, "about project bluebird now", "project bluebird");
    has(&d, Custom, "ref CUST-00917", "CUST-00917");
}

#[test]
fn unsafe_custom_patterns_are_rejected() {
    let build = |pattern: &str| {
        let mut p = Profile::everything();
        p.custom_patterns = vec![CustomPattern {
            name: "r".into(),
            pattern: pattern.into(),
        }];
        Detector::new(&p).err()
    };
    assert_eq!(build("("), Some(RuleError::Invalid("r".into())));
    assert_eq!(build("a*"), Some(RuleError::MatchesEmpty("r".into())));
    assert_eq!(
        build(&"a".repeat(300)),
        Some(RuleError::TooComplex("r".into()))
    );
    assert_eq!(
        build(r"(\w{1000}){1000}"),
        Some(RuleError::TooComplex("r".into()))
    );
    assert_eq!(
        build(r"(?=x)y"),
        Some(RuleError::Invalid("r".into())),
        "no lookaround, so no backtracking"
    );
}

#[test]
fn exported_profile_leaves_out_literal_terms() {
    let mut p = Profile::developer();
    p.custom_terms = vec!["my-street-name".into()];
    let text = serde_json::to_string(&p.for_export()).unwrap();
    assert!(!text.contains("my-street-name"));
    assert!(!format!("{p:?}").contains("my-street-name"));
    let back: Profile = serde_json::from_str(&text).unwrap();
    assert_eq!(back.categories, p.categories);
}

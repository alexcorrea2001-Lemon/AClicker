use aclicker::updater::{Version, newest};

fn v(text: &str) -> Version {
    text.parse().unwrap()
}

#[test]
fn versions_compare_by_number_and_not_by_text() {
    assert!(v("0.10.0") > v("0.9.9"));
    assert!(v("1.0.0") > v("0.99.99"));
    assert!(v("0.3.0") == v("v0.3.0"));
    assert_eq!(v("v1.2.3").to_string(), "1.2.3");
}

#[test]
fn other_tags_are_not_versions() {
    for bad in [
        "",
        "v",
        "1.2",
        "1.2.3.4",
        "1.2.3-beta",
        "1.2.x",
        "v-1.2.3",
        "+1.2.3",
        "1..3",
    ] {
        assert!(bad.parse::<Version>().is_err(), "{bad}");
    }
}

#[test]
fn the_newest_release_wins_whatever_the_order() {
    // Las 0.x se publican como preliminares y también cuentan.
    let json = br#"[
        {"tag_name": "v0.2.0", "draft": false, "prerelease": true, "body": "x"},
        {"tag_name": "v0.10.0", "draft": false, "prerelease": true},
        {"tag_name": "v0.11.0", "draft": true, "prerelease": false},
        {"tag_name": "v2.0.0-beta", "draft": false, "prerelease": true},
        {"tag_name": "pruebas", "draft": false, "prerelease": false},
        {"tag_name": "v0.3.0", "draft": false, "prerelease": true}
    ]"#;
    assert_eq!(newest(json), Some(v("0.10.0")));
}

#[test]
fn unexpected_answers_are_failures() {
    for bad in [
        &b""[..],
        b"<html>",
        b"[]",
        br#"{"message": "API rate limit exceeded"}"#,
        br#"[{"tag_name": 5}]"#,
    ] {
        assert_eq!(newest(bad), None);
    }
}

#[test]
fn the_installed_version_is_readable() {
    assert_eq!(Version::installed().to_string(), env!("CARGO_PKG_VERSION"));
}

/// Necesita Internet. Se ejecuta aparte: `cargo test -- --ignored`.
#[test]
#[ignore]
fn github_answers_with_a_published_version() {
    let found = aclicker::updater::fetch_newest().expect("GitHub no ha respondido");
    assert!(found >= v("0.1.3"), "{found}");
}

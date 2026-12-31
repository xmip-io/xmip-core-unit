//! Exercise the real linked factories with portable fixtures and the same
//! capability query used by a host. No network or local directory required.

use contract::export::check_implications;
use contract::fixture::stream;
use stream::XmipStream;
use xcore::XmipStreamId;

fn check(name: &str, media: &str, good: &str, invalid: &[&str]) {
    let bad: Vec<_> = invalid.iter().map(|text| stream(text)).collect();
    judge(name, media, &stream(good), &bad);
}

fn judge(name: &str, media: &str, good: &XmipStream, invalid: &[XmipStream]) {
    let factory = super::FACTORIES
        .iter()
        .find(|f| f.technology() == name)
        .expect("linked");
    let contract = factory.load("").expect("bare");
    let result = contract.validate(good).expect("readable fixture");
    assert!(
        result.valid && result.issues.is_empty(),
        "{name}: {result:?}"
    );
    for (index, input) in invalid.iter().enumerate() {
        let result = contract.validate(input).expect("readable fixture");
        assert!(!result.valid, "{name} accepted invalid fixture {index}");
        assert!(
            result.issues.iter().any(|issue| !issue.message.is_empty()
                && (issue.path.as_ref().is_some_and(|p| !p.is_empty())
                    || (name == "protobuf" && issue.message.contains("(byte ")))),
            "{name} fixture {index}: {result:?}"
        );
    }
    check_implications(contract, name, media);
}

fn binary(bytes: &[u8]) -> XmipStream {
    XmipStream::new(XmipStreamId::new(1), bytes.to_vec(), None)
}

#[test]
fn avro() {
    let good = avro::container::write(r#""int""#, &[&[2u8]]);
    let bad = avro::container::write(r#""boolean""#, &[&[3u8]]);
    let duplicate = avro::container::write(
        r#"{"type":"record","name":"R","fields":[{"name":"x","type":"int"},
        {"name":"x","type":"int"}]}"#,
        &[&[2u8, 2]],
    );
    judge(
        "avro",
        codec::mime::AVRO,
        &binary(&good),
        &[binary(&bad), binary(&duplicate)],
    );
}

#[test]
fn protobuf() {
    // Repeated wire tags are legal. A zero field number or a short value is not.
    judge(
        "protobuf",
        codec::mime::PROTOBUF,
        &binary(&[8, 1, 8, 2]),
        &[binary(&[0]), binary(&[10, 2, 1])],
    );
}

#[test]
fn csv() {
    check(
        "csv",
        codec::mime::CSV,
        "a,b\n1,1",
        &["a,b\n1", "a,b\n1,\"two"],
    );
}

#[test]
fn asyncapi() {
    check(
        "asyncapi",
        codec::mime::ASYNCAPI_JSON,
        r#"{"asyncapi":"2.6.0","info":{"title":"t","version":"1"},"channels":{}}"#,
        &[
            r#"{"asyncapi":"2.6.0","info":{}}"#,
            r#"{"asyncapi":"2.6.0","info":{"title":"t","version":"1"},"channels":{},"channels":{}}"#,
        ],
    );
}

#[test]
fn openapi() {
    check(
        "openapi",
        codec::mime::OPENAPI_JSON,
        r#"{"openapi":"3.0.3","info":{"title":"t","version":"1"},"paths":{}}"#,
        &[
            r#"{"openapi":"3.0.3","info":{}}"#,
            r#"{"openapi":"3.0.3","info":{"title":"t","version":"1"},"paths":{},"paths":{}}"#,
        ],
    );
}

#[test]
fn fhir() {
    check(
        "fhir",
        codec::mime::FHIR_JSON,
        r#"{"resourceType":"Patient"}"#,
        &[
            r#"{"resourceType":null}"#,
            r#"{"resourceType":"Patient","name":[{"family":"a","f\u0061mily":"b"}]}"#,
        ],
    );
}

#[test]
fn wsdl() {
    check(
        "wsdl",
        codec::mime::WSDL,
        r#"<definitions xmlns="http://schemas.xmlsoap.org/wsdl/" targetNamespace="urn:a"/>"#,
        &["<other/>", "<definitions name='a' name='b'/>"],
    );
}

#[test]
fn schematron() {
    check(
        "schematron",
        codec::mime::XML,
        "<order/>",
        &["<order>", "<a x='1' x='2'/>"],
    );
}

#[test]
fn regex() {
    judge(
        "regex",
        codec::mime::PLAIN_TEXT,
        &stream("a"),
        &[binary(&[b'a', 255])],
    );
}

#[test]
fn sql() {
    check(
        "sql",
        codec::mime::SQL,
        "SELECT id FROM orders",
        &["SELECT '", "SELECT (1"],
    );
}

#[test]
fn toml() {
    check(
        "toml",
        codec::mime::TOML,
        "id = 1",
        &["id = [", "id = 1\nid = 2"],
    );
}

#[test]
fn yaml() {
    check(
        "yaml",
        codec::mime::YAML,
        "id: 1",
        &["id: [", "id: 1\nid: 2"],
    );
}

#[test]
fn toon() {
    check(
        "toon",
        codec::mime::TOON,
        "id: 1",
        &[
            "rows[2]: 1",
            "id: 1\nid: 2",
            "rows[1]{id,id}:\n  1,2",
            "rows[1]:\n  - id: 1\n    id: 2",
        ],
    );
}

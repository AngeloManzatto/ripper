//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::pack::PackManifest;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn parse(text: &str) -> Result<PackManifest, serde_json::Error> {
    serde_json::from_str::<PackManifest>(text)
}

//-----------------------------------------------------
// Pack manifest: what is accepted
//-----------------------------------------------------

#[test]
fn a_manifest_with_only_a_version_is_accepted() {
    let manifest = parse(r#"{"version":"0.1.0"}"#).unwrap();

    assert_eq!(manifest.version, "0.1.0");
}

#[test]
fn the_optional_fields_default_to_nothing() {
    let manifest = parse(r#"{"version":"0.1.0"}"#).unwrap();

    assert_eq!(manifest.format_version, None);
    assert_eq!(manifest.description, None);
    assert!(manifest.depends_on.is_empty());
}

#[test]
fn a_manifest_with_every_field_is_accepted() {
    let manifest = parse(
        r#"{
            "format_version": 1,
            "version": "0.2.0",
            "description": "Base content",
            "depends_on": ["core", "ice"]
        }"#,
    )
    .unwrap();

    assert_eq!(manifest.format_version, Some(1));
    assert_eq!(manifest.version, "0.2.0");
    assert_eq!(manifest.description, Some(String::from("Base content")));
    assert_eq!(manifest.depends_on, vec!["core", "ice"]);
}

#[test]
fn the_order_of_depends_on_is_kept() {
    let manifest = parse(r#"{"version":"0.1.0","depends_on":["b","a","c"]}"#).unwrap();

    assert_eq!(manifest.depends_on, vec!["b", "a", "c"]);
}

#[test]
fn an_empty_depends_on_is_accepted() {
    let manifest = parse(r#"{"version":"0.1.0","depends_on":[]}"#).unwrap();

    assert!(manifest.depends_on.is_empty());
}

#[test]
fn a_null_description_is_the_same_as_none() {
    let manifest = parse(r#"{"version":"0.1.0","description":null}"#).unwrap();

    assert_eq!(manifest.description, None);
}

//-----------------------------------------------------
// Pack manifest: what is refused
//-----------------------------------------------------

#[test]
fn a_manifest_without_a_version_is_an_error_that_names_the_field() {
    let error = parse(r#"{"description":"x"}"#).unwrap_err();

    assert!(error.to_string().contains("version"), "got: {error}");
}

#[test]
fn an_empty_object_is_an_error() {
    assert!(parse("{}").is_err());
}

#[test]
fn an_unknown_field_is_an_error_that_names_it() {
    let error = parse(r#"{"version":"0.1.0","colour":"red"}"#).unwrap_err();

    assert!(error.to_string().contains("unknown field"), "got: {error}");
    assert!(error.to_string().contains("colour"), "got: {error}");
}

#[test]
fn a_name_field_is_refused_because_the_folder_gives_the_name() {
    let error = parse(r#"{"name":"base","version":"0.1.0"}"#).unwrap_err();

    assert!(error.to_string().contains("name"), "got: {error}");
}

#[test]
fn a_version_that_is_not_text_is_an_error() {
    assert!(parse(r#"{"version":1}"#).is_err());
}

#[test]
fn a_format_version_that_is_not_a_number_is_an_error() {
    assert!(parse(r#"{"version":"0.1.0","format_version":"one"}"#).is_err());
}

#[test]
fn a_negative_format_version_is_an_error() {
    assert!(parse(r#"{"version":"0.1.0","format_version":-1}"#).is_err());
}

#[test]
fn depends_on_must_be_a_list() {
    assert!(parse(r#"{"version":"0.1.0","depends_on":"base"}"#).is_err());
}

#[test]
fn depends_on_must_be_a_list_of_text() {
    assert!(parse(r#"{"version":"0.1.0","depends_on":[1,2]}"#).is_err());
}

#[test]
fn a_null_depends_on_is_an_error() {
    assert!(parse(r#"{"version":"0.1.0","depends_on":null}"#).is_err());
}

#[test]
fn text_that_is_not_json_is_an_error() {
    assert!(parse("this is not json").is_err());
}

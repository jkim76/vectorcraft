//! The public headless API honors explicit targets even when another object is selected.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use serde_json::{Value, json};
use vectorcraft_engine::Session;

fn fixture() -> (Session, Vec<u64>) {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width":400,"height":300,"created":null})).unwrap();
    let mut ids = Vec::new();
    for (x, y) in [(10, 10), (50, 30), (80, 50), (240, 180)] {
        let result = s.execute("shape.rectangle", &json!({"x":x,"y":y,"width":40,"height":20})).unwrap();
        ids.push(result["id"].as_u64().unwrap());
    }
    (s, ids)
}

#[test]
fn align_and_both_distribution_forms_use_the_given_ids() {
    for (command, params) in [
        ("object.align", json!({"horizontal":"left","vertical":"top"})),
        ("object.distribute", json!({"horizontal":"center"})),
        ("object.distributeSpacing", json!({"axis":"vertical"})),
    ] {
        let (mut selected, ids) = fixture();
        selected.execute("select.set", &json!({"ids":&ids[..3]})).unwrap();
        let expected = selected.execute(command, &params).unwrap();
        let (mut explicit, ids) = fixture();
        explicit.execute("select.set", &json!({"ids":[ids[3]]})).unwrap();
        let mut with_ids: Value = params;
        with_ids["ids"] = json!(&ids[..3]);
        let actual = explicit.execute(command, &with_ids).unwrap();
        assert_eq!(actual, expected, "{command}: explicit targets must replace the old selection");
        assert!(explicit.doc().unwrap().doc == selected.doc().unwrap().doc, "{command}: geometry, including the unrelated object, differs");
        assert_eq!(explicit.doc().unwrap().selection.objects, selected.doc().unwrap().selection.objects, "{command}: selection");
    }
}

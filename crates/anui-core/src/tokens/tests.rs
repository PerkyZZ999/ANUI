use super::*;
use serde_json::{Value as Json, json};

fn load_doc(sets: Json, light: Json) -> Result<TokenSet> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("r.json");
    let doc = json!({
        "version": "2025.10",
        "resolutionOrder": [
            { "type": "set", "name": "base", "sources": [sets] },
            { "type": "modifier", "name": "theme", "default": "dark", "contexts": { "dark": [], "light": [light] } }
        ],
        "$extensions": { "dev.anui": { "contrast": [{ "text": "color.text", "on": "color.accent", "min": 4.5 }] } }
    });
    std::fs::write(&path, doc.to_string()).unwrap();
    load(&path)
}

fn code(sets: Json) -> (String, String) {
    let e = load_doc(sets, json!({})).unwrap_err();
    (e.0[0].code.clone(), e.0[0].subject.clone().unwrap_or_default())
}

fn color(hex: &str) -> Json {
    let c = Rgba::parse(hex).unwrap().0;
    json!({ "$type": "color", "$value": { "colorSpace": "srgb", "components": [f64::from(c[0]) / 255.0, f64::from(c[1]) / 255.0, f64::from(c[2]) / 255.0], "hex": hex } })
}

#[test]
fn problems_name_the_token() {
    let cases = [
        (
            json!({ "a": { "$type": "number", "$value": "{b}" }, "b": { "$type": "number", "$value": "{a}" } }),
            "tokens.cycle",
            "a",
        ),
        (json!({ "a": { "$value": "{a}" } }), "tokens.cycle", "a"),
        (json!({ "g": { "a": { "$type": "color", "$value": "{nope.x}" } } }), "tokens.reference", "g.a"),
        (
            json!({ "g": { "a": { "$type": "dimension", "$value": "{n}" } }, "n": { "$type": "number", "$value": 4 } }),
            "tokens.value",
            "g.a",
        ),
        (json!({ "a": { "$type": "dimension", "$value": { "value": 4, "unit": "em" } } }), "tokens.value", "a"),
        (json!({ "a": { "$type": "gradient", "$value": [] } }), "tokens.unsupported", "a"),
        (json!({ "a": { "$value": 4 } }), "tokens.type", "a"),
        (json!({ "a": { "$extends": "{b}" }, "b": { "$extends": "{a}" } }), "tokens.cycle", "a"),
        (
            json!({ "a": { "$type": "color", "$value": { "colorSpace": "srgb", "components": [1, 0, 0], "hex": "#00ff00" } } }),
            "tokens.value",
            "a",
        ),
        (json!({ "a": { "$type": "fontFamily", "$value": "x\"; } body { color: red" } }), "tokens.value", "a"),
    ];
    for (doc, want, at) in cases {
        assert_eq!(code(doc.clone()), (want.into(), at.into()), "{doc}");
    }
}

#[test]
fn both_reference_syntaxes_and_group_extension_resolve() {
    let set = load_doc(
        json!({
            "primitive": { "space": { "$type": "dimension", "s": { "$value": { "value": 0.5, "unit": "rem" } } } },
            "button": { "pad": { "$value": "{primitive.space.s}" }, "gap": { "$type": "dimension", "$value": { "$ref": "#/primitive/space/s/$value" } } },
            "icon-button": { "$extends": "{button}", "gap": { "$type": "dimension", "$value": { "value": 2, "unit": "px" } } },
            "half": { "$type": "number", "$value": { "$ref": "#/primitive/space/s/$value/value" } }
        }),
        json!({}),
    )
    .unwrap();
    let got: Vec<_> = set.base.iter().map(|t| (t.path.as_str(), t.value.clone())).collect();
    assert_eq!(
        got,
        [
            ("button.pad", Value::Dimension(8.0)),
            ("button.gap", Value::Dimension(8.0)),
            ("icon-button.pad", Value::Dimension(8.0)),
            ("icon-button.gap", Value::Dimension(2.0)),
            ("half", Value::Number(0.5)),
        ]
    );
}

#[test]
fn contrast_is_not_rounded_up() {
    let doc = |text: &str| {
        load_doc(json!({ "color": { "text": color(text), "accent": color("#4169e1") } }), json!({})).unwrap()
    };
    // The brief's text color on its accent: 4.407. The printed ratio is cut, never rounded up.
    let r = doc("#f4f4f5").check_contrast().unwrap();
    assert!(!r[0].pass && r[0].ratio == 4.4, "{:?}", r[0]);
    assert!(doc("#ffffff").check_contrast().unwrap().iter().all(|r| r.pass));
}

#[test]
fn a_light_theme_that_adds_or_breaks_tokens_is_an_error() {
    let base = json!({ "color": { "text": color("#000000"), "accent": color("#ffffff") } });
    let e = load_doc(base, json!({ "color": { "extra": color("#111111") } })).unwrap_err();
    assert_eq!(e.0[0].code, "tokens.shape");
}

#[test]
fn files_outside_the_token_folder_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("r.json");
    for r in ["../secret.json", "/etc/passwd", "https://example.com/t.json"] {
        let doc = json!({ "version": "2025.10", "resolutionOrder": [{ "type": "set", "name": "a", "sources": [{ "$ref": r }] }] });
        std::fs::write(&path, doc.to_string()).unwrap();
        assert_eq!(load(&path).unwrap_err().0[0].code, "tokens.resolver", "{r}");
    }
}

/// Generated source is ANUI's product, so its exact text is reviewed.
/// Accept a change with: `ANUI_BLESS=1 cargo test -p anui-core golden`
#[test]
fn golden_output() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let set = load(&root.join("../../registry/tokens/anui.resolver.json")).unwrap();
    let failed: Vec<_> = set.check_contrast().unwrap().into_iter().filter(|r| !r.pass).collect();
    assert!(failed.is_empty(), "{failed:#?}");
    for target in crate::contract::Target::ALL {
        for file in emit(&set, target) {
            let path = root.join("tests/golden").join(file.path);
            if std::env::var_os("ANUI_BLESS").is_some() {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &file.text).unwrap();
            }
            let want = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(want == file.text, "{} changed; review it, then bless", file.path);
        }
    }
}

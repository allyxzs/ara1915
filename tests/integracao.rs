use ara1915::json::{self, Value};
use ara1915::nucleo::{analisar, demo_request};

fn req(oil: f64, acid: f64, em: &str, whisk: f64, temp: f64) -> Vec<(String, Value)> {
    vec![
        ("oil_ml".into(), Value::Num(oil)),
        ("acid_ml".into(), Value::Num(acid)),
        ("emulsifier".into(), Value::Str(em.into())),
        ("whisk_min".into(), Value::Num(whisk)),
        ("temp_c".into(), Value::Num(temp)),
    ]
}

#[test]
fn demo_is_stable_creamy_dressing() {
    let r = analisar(&demo_request()).unwrap();
    assert_eq!(r.class, "creamy dressing");
    assert!(r.stability >= 80.0, "stability {}", r.stability);
    assert!((r.ratio - 3.0).abs() < 0.01);
}

#[test]
fn no_emulsifier_breaks_at_high_oil() {
    let r = analisar(&req(300.0, 40.0, "none", 3.0, 20.0)).unwrap();
    assert!(r.stability < 30.0);
    assert_eq!(r.class, "mayonnaise-style");
}

#[test]
fn yolk_holds_more_oil_than_mustard() {
    let y = analisar(&req(180.0, 60.0, "yolk", 3.0, 20.0)).unwrap();
    let m = analisar(&req(180.0, 60.0, "mustard", 3.0, 20.0)).unwrap();
    assert!(y.max_oil_ml > m.max_oil_ml);
}

#[test]
fn more_whisking_smaller_droplets() {
    let a = analisar(&req(180.0, 60.0, "mustard", 1.0, 20.0)).unwrap();
    let b = analisar(&req(180.0, 60.0, "mustard", 6.0, 20.0)).unwrap();
    assert!(b.droplet_um < a.droplet_um);
}

#[test]
fn classic_vinaigrette_class() {
    let r = analisar(&req(90.0, 60.0, "none", 1.0, 20.0)).unwrap();
    assert_eq!(r.class, "vinaigrette");
}

#[test]
fn rejects_bad_input() {
    assert!(analisar(&req(0.0, 60.0, "mustard", 3.0, 20.0)).is_err());
    assert!(analisar(&req(180.0, 60.0, "glue", 3.0, 20.0)).is_err());
    assert!(analisar(&req(180.0, 60.0, "mustard", 99.0, 20.0)).is_err());
}

#[test]
fn parses_example_json() {
    let raw = std::fs::read_to_string(format!("{}/exemplo/emulsao.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let r = analisar(&json::parse(&raw).unwrap()).unwrap();
    assert_eq!(r.class, "creamy dressing");
}

#[test]
fn trilingual_page_and_readmes() {
    let page = ara1915::web::PAGE;
    for lang in ["\"en\":{", "\"pt\":{", "\"es\":{"] {
        assert!(page.contains(lang), "missing dictionary {}", lang);
    }
    for key in ["title","subtitle","hero","results","try","tryhint","run","ok","err","limits","k1","k2","k3","k4"] {
        let needle = format!("\"{}\":\"", key);
        assert_eq!(page.matches(&needle).count(), 3, "key {} must exist in en/pt/es", key);
    }
    assert!(page.contains("data-lang=\"en\"") && page.contains("data-lang=\"pt\"") && page.contains("data-lang=\"es\""));
    assert!(page.contains("localStorage") && page.contains("ara1915-lang"));
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).expect(f);
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{} must link translations", f);
        assert!(txt.contains("assets/demo.gif"), "{} must show demo.gif", f);
    }
}

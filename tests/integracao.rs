use ara1883::nucleo::{analyze_text, demo_result, DEMO_JSON};
use ara1883::web::{handle, page_html};

#[test]
fn demo_surge_totals() {
    let res = demo_result();
    assert_eq!(res.gates, 5);
    assert_eq!(res.crowd, 48900.0);
    assert_eq!(res.throughput, 1230.0);
    assert_eq!(res.bottleneck, "North Gate");
    assert_eq!(res.clearance_min, 43.0);
    assert_eq!(res.extra_lanes, 7);
    let values: Vec<f64> = res.rows.iter().map(|r| r.value).collect();
    assert_eq!(values, vec![43.0, 42.0, 40.0, 35.0, 30.0]);
    let statuses: Vec<&str> = res.rows.iter().map(|r| r.status.as_str()).collect();
    assert_eq!(statuses, vec!["good", "good", "warn", "good", "warn"]);
}

#[test]
fn rejects_empty_and_zero_throughput() {
    assert!(analyze_text("{\"gates\":[]}").is_err());
    assert!(analyze_text(
        "{\"gates\":[{\"name\":\"X\",\"per_min\":0,\"crowd\":10,\"open_min\":30,\"mode\":\"bus\"}]}"
    )
    .is_err());
}

fn dict_keys(lang: &str) -> Vec<String> {
    let page = page_html();
    let start = page.find(&format!("{lang}: {{")).expect("dictionary");
    let rest = &page[start..];
    let end = rest.find('}').expect("dictionary end");
    let block = &rest[lang.len() + 3..end];
    let mut keys: Vec<String> = block
        .split(',')
        .filter_map(|part| part.split(':').next())
        .map(|k| {
            k.trim()
                .trim_start_matches(|c: char| !c.is_alphabetic())
                .to_string()
        })
        .filter(|k| !k.is_empty() && k.chars().all(|c| c.is_alphabetic()))
        .collect();
    keys.sort();
    keys
}

#[test]
fn trilingual_dictionaries_and_readmes() {
    assert_eq!(dict_keys("pt"), dict_keys("en"));
    assert_eq!(dict_keys("es"), dict_keys("en"));
    assert!(page_html().contains("localStorage"));
    for lang in ["en", "pt", "es"] {
        assert!(page_html().contains(&format!("data-lang=\"{lang}\"")));
    }
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).expect(name);
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
        ] {
            assert!(text.contains(link), "{name} missing {link}");
        }
    }
}

#[test]
fn health_demo_and_post() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1883\",\"porta\":18830}");
    let (status, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"bottleneck\":\"North Gate\""));
    let (status, _, _) = handle("POST", "/api/surge", DEMO_JSON);
    assert_eq!(status, 200);
}

use ara1935::core::{demo, label, parse_input, plan, status, thaw_hours, Item};
use ara1935::grafico::chart_svg;
use ara1935::web::PAGE;

fn item(name: &str, portions: i64, frozen: i64, shelf: i64) -> Item {
    Item { name: name.into(), category: "meal".into(), portions,
           frozen_days_ago: frozen, shelf_days: shelf }
}

#[test]
fn demo_totals() {
    let s = plan(&demo()).unwrap();
    assert_eq!(s.packs, 6);
    assert_eq!(s.portions, 30);
    assert_eq!(s.urgent, 3);
}

#[test]
fn queue_sorted_by_remaining() {
    let s = plan(&demo()).unwrap();
    assert_eq!(s.rows[0].name, "Berry smoothie packs");
    assert_eq!(s.rows[0].tag, "expired");
    assert_eq!(s.rows[5].name, "Herb pesto");
    assert!(s.rows.windows(2).all(|w| w[0].value <= w[1].value));
}

#[test]
fn status_thresholds() {
    assert_eq!(status(&item("a", 1, 91, 90)), "expired");
    assert_eq!(status(&item("a", 1, 76, 90)), "use_soon");
    assert_eq!(status(&item("a", 1, 10, 90)), "ok_status");
}

#[test]
fn thaw_estimate_capped() {
    assert_eq!(thaw_hours(&item("a", 4, 0, 90)), 20);
    assert_eq!(thaw_hours(&item("a", 40, 0, 90)), 48);
}

#[test]
fn label_text() {
    let l = label(&item("Soup", 4, 20, 90));
    assert!(l.contains("Soup") && l.contains("70d"));
}

#[test]
fn validation_errors() {
    assert!(plan(&[]).is_err());
    assert!(plan(&[item("a", 0, 0, 90)]).is_err());
    assert!(plan(&[item("a", 1, -1, 90)]).is_err());
    assert!(plan(&[item(" ", 1, 0, 90)]).is_err());
}

#[test]
fn parse_example_shape() {
    let items = parse_input(r#"{"items":[{"name":"Soup","category":"soup","portions":4,"frozen_days_ago":20,"shelf_days":90}]}"#).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].portions, 4);
    assert!(parse_input("{}").is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Freezer Meal Planner"));
}

fn dict_keys(lang: &str) -> Vec<String> {
    let marker = format!("\"{}\":{{", lang);
    let start = PAGE.find(&marker).unwrap() + marker.len();
    let seg = &PAGE[start..];
    let end = [seg.find("},\""), seg.find("}};")].into_iter().flatten().min().unwrap_or(seg.len());
    let seg = &seg[..end];
    let mut keys = Vec::new();
    let mut rest = seg;
    while let Some(i) = rest.find("\":\"") {
        let before = &rest[..i];
        if let Some(q) = before.rfind('"') { keys.push(before[q + 1..].to_string()); }
        rest = &rest[i + 3..];
    }
    keys.sort();
    keys
}

#[test]
fn trilingual_page() {
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("data-lang=\"pt\"")
        && PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage") && PAGE.contains("ara1935-lang"));
    assert_eq!(dict_keys("en"), dict_keys("pt"));
    assert_eq!(dict_keys("en"), dict_keys("es"));
    assert!(dict_keys("en").len() >= 15);
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{}/README.md", root)).unwrap();
    let pt = std::fs::read_to_string(format!("{}/README.pt-BR.md", root)).unwrap();
    let es = std::fs::read_to_string(format!("{}/README.es.md", root)).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && pt.contains("README.es.md"));
    assert!(es.contains("README.md") && es.contains("README.pt-BR.md"));
}

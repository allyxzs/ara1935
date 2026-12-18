//! ARA 1935 Freezer Meal Planner — core logic (local, offline, no crates).
use crate::json::{escape, field_num, field_str, objects};

pub const PORT: u16 = 19350;
pub const ACCENT: &str = "#34d399";
pub const NAME_EN: &str = "Freezer Meal Planner";

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub category: String,
    pub portions: i64,
    pub frozen_days_ago: i64,
    pub shelf_days: i64,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub name: String,
    pub detail: String,
    pub value: f64,
    pub tag: String,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub packs: usize,
    pub portions: i64,
    pub urgent: usize,
    pub rows: Vec<Row>,
    pub labels: Vec<String>,
}

pub fn remaining(it: &Item) -> i64 { it.shelf_days - it.frozen_days_ago }

pub fn status(it: &Item) -> &'static str {
    let r = remaining(it);
    if r < 0 { "expired" } else if r <= 14 { "use_soon" } else { "ok_status" }
}

/// Fridge thawing estimate: 12h base + 2h per portion, capped at 48h.
pub fn thaw_hours(it: &Item) -> i64 { (12 + 2 * it.portions).min(48) }

pub fn label(it: &Item) -> String {
    format!("{} | {} | {} portions | frozen {}d ago | use within {}d",
        it.name, it.category, it.portions, it.frozen_days_ago, remaining(it).max(0))
}

pub fn plan(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() { return Err("no items".into()); }
    for it in items {
        if it.name.trim().is_empty() { return Err("item name is empty".into()); }
        if it.portions <= 0 { return Err(format!("{} portions must be > 0", it.name)); }
        if it.shelf_days <= 0 { return Err(format!("{} shelf_days must be > 0", it.name)); }
        if it.frozen_days_ago < 0 { return Err(format!("{} frozen_days_ago must be >= 0", it.name)); }
    }
    let mut sorted: Vec<Item> = items.to_vec();
    sorted.sort_by_key(|it| remaining(it));
    let rows = sorted.iter().map(|it| Row {
        name: it.name.clone(),
        detail: format!("{} · {} portions · {}d left · thaw ~{}h in fridge",
            it.category, it.portions, remaining(it), thaw_hours(it)),
        value: remaining(it) as f64,
        tag: status(it).to_string(),
    }).collect();
    Ok(Summary {
        packs: items.len(),
        portions: items.iter().map(|i| i.portions).sum(),
        urgent: items.iter().filter(|i| status(i) != "ok_status").count(),
        rows,
        labels: sorted.iter().map(label).collect(),
    })
}

pub fn demo() -> Vec<Item> {
    let mk = |name: &str, category: &str, portions: i64, frozen: i64, shelf: i64| Item {
        name: name.into(), category: category.into(), portions,
        frozen_days_ago: frozen, shelf_days: shelf,
    };
    vec![
        mk("Chicken soup", "soup", 4, 20, 90),
        mk("Beef stew", "stew", 6, 75, 84),
        mk("Veggie curry", "curry", 4, 10, 60),
        mk("Berry smoothie packs", "smoothie", 8, 100, 90),
        mk("Rice bowls", "bowl", 5, 40, 45),
        mk("Herb pesto", "sauce", 3, 15, 120),
    ]
}

pub fn parse_input(input: &str) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    for obj in objects(input) {
        if let Some(name) = field_str(&obj, "name") {
            out.push(Item {
                name,
                category: field_str(&obj, "category").unwrap_or_else(|| "meal".into()),
                portions: field_num(&obj, "portions").ok_or("missing portions")? as i64,
                frozen_days_ago: field_num(&obj, "frozen_days_ago").ok_or("missing frozen_days_ago")? as i64,
                shelf_days: field_num(&obj, "shelf_days").ok_or("missing shelf_days")? as i64,
            });
        }
    }
    if out.is_empty() { return Err("no items found".into()); }
    Ok(out)
}

pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"detail\":\"{}\",\"value\":{:.1},\"tag\":\"{}\"}}",
        escape(&r.name), escape(&r.detail), r.value, r.tag)).collect();
    let labels: Vec<String> = s.labels.iter()
        .map(|l| format!("\"{}\"", escape(l))).collect();
    format!("{{\"kpis\":[\"{}\",\"{}\",\"{}\"],\"rows\":[{}],\"labels\":[{}]}}",
        s.packs, s.portions, s.urgent, rows.join(","), labels.join(","))
}

pub fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1935 — Planejador de Refeições do Freezer (demo, 2026-12-18)",
        "es" => "ARA 1935 — Planificador de Comidas del Congelador (demo, 2026-12-18)",
        _ => "ARA 1935 — Freezer Meal Planner (demo, 2026-12-18)",
    };
    println!("{}", title);
    for r in &s.rows {
        println!("- {:<22} {:>6.0}d left  {:<9} {}", r.name, r.value, r.tag, r.detail);
    }
    println!("{} packs · {} portions · {} to use first", s.packs, s.portions, s.urgent);
    println!("Note: shelf days are planning estimates; when in doubt, throw it out.");
}

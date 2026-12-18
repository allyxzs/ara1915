//! Sauce Emulsion Lab core: ratio, stability, droplet size, rescue steps.

use crate::json::{num, txt, Req, Value};

pub struct Resultado {
    pub headline: String,
    pub hero_pct: f64,
    pub hero_label: String,
    pub kpi_values: [String; 4],
    pub rows: Vec<(String, String, String)>,
    pub chart: Vec<(String, f64)>,
    pub stability: f64,
    pub ratio: f64,
    pub droplet_um: f64,
    pub max_oil_ml: f64,
    pub class: String,
}

pub fn demo_request() -> Req {
    vec![
        ("oil_ml".into(), Value::Num(180.0)),
        ("acid_ml".into(), Value::Num(60.0)),
        ("emulsifier".into(), Value::Str("mustard".into())),
        ("whisk_min".into(), Value::Num(3.0)),
        ("temp_c".into(), Value::Num(20.0)),
    ]
}

fn capacity(emulsifier: &str) -> Result<f64, String> {
    match emulsifier {
        "none" => Ok(0.45),
        "mustard" => Ok(0.75),
        "yolk" => Ok(0.85),
        "lecithin" => Ok(0.80),
        other => Err(format!("unknown emulsifier {} (none|mustard|yolk|lecithin)", other)),
    }
}

pub fn analisar(req: &Req) -> Result<Resultado, String> {
    let oil = num(req, "oil_ml")?;
    let acid = num(req, "acid_ml")?;
    let emulsifier = txt(req, "emulsifier")?;
    let whisk = num(req, "whisk_min")?;
    let temp = num(req, "temp_c")?;
    if oil <= 0.0 || acid <= 0.0 {
        return Err("oil_ml and acid_ml must be positive".into());
    }
    if !(0.0..=30.0).contains(&whisk) {
        return Err("whisk_min must be 0-30".into());
    }
    if !(-5.0..=80.0).contains(&temp) {
        return Err("temp_c must be -5..80".into());
    }
    let cap = capacity(&emulsifier)?;
    let ratio = oil / acid;
    let oil_frac = oil / (oil + acid);
    let overload = (oil_frac - cap).max(0.0);
    let whisk_penalty = if whisk < 2.0 { (2.0 - whisk) * 9.0 } else { 0.0 };
    let temp_penalty = ((temp - 20.0).abs() - 10.0).max(0.0) * 1.1;
    let stability = (100.0 - overload * 230.0 - whisk_penalty - temp_penalty).clamp(0.0, 100.0);
    let droplet_um = (60.0 / (1.0 + whisk * 1.8) * (1.0 + oil_frac)).clamp(2.0, 80.0);
    let max_oil_ml = acid * cap / (1.0 - cap);
    let drizzle = 12.0 + cap * 42.0;
    let class = if oil_frac <= 0.60 {
        "vinaigrette"
    } else if oil_frac < 0.80 {
        "creamy dressing"
    } else {
        "mayonnaise-style"
    }
    .to_string();
    let verdict = if stability >= 80.0 {
        "stable emulsion"
    } else if stability >= 55.0 {
        "holds, serve soon"
    } else if stability >= 30.0 {
        "fragile — likely to split"
    } else {
        "will break: add emulsifier or cut the oil"
    };
    let rows = vec![
        ("1 · Bloom the base".into(), format!("{} + acid, whisk 20 s", emulsifier),
         "Disperse the emulsifier in the acid before any oil arrives.".into()),
        ("2 · Drizzle the oil".into(), format!("max {:.0} ml/min", drizzle),
         format!("{:.0} ml of oil in a thin thread, whisking constantly.", oil)),
        ("3 · Whisk to droplets".into(), format!("{:.0} µm droplets", droplet_um),
         "Smaller droplets = thicker, glossier, longer-lived emulsion.".into()),
        ("4 · Capacity check".into(), format!("oil {:.0}% of {:.0}% cap", oil_frac * 100.0, cap * 100.0),
         format!("This base holds up to {:.0} ml of oil for {:.0} ml of acid.", max_oil_ml, acid)),
        ("5 · If it splits".into(), "rescue bowl".into(),
         "Whisk a spoon of warm water (or fresh yolk) in a clean bowl and drizzle the broken sauce into it.".into()),
        ("6 · Store".into(), "fridge, few days".into(),
         "Raw yolk carries salmonella risk: pasteurised yolk, refrigerate, eat soon.".into()),
    ];
    Ok(Resultado {
        headline: format!("{} — {} (oil:acid {:.1}:1, {})", class, verdict, ratio, emulsifier),
        hero_pct: stability,
        hero_label: format!("stability {:.0}% · {} · droplets {:.0} µm", stability, verdict, droplet_um),
        kpi_values: [
            format!("{:.0}%", stability),
            format!("{:.1} : 1", ratio),
            format!("{:.0} µm", droplet_um),
            format!("{:.0} ml", max_oil_ml),
        ],
        rows,
        chart: vec![
            ("stability".into(), stability),
            ("oil fraction %".into(), oil_frac * 100.0),
            ("capacity %".into(), cap * 100.0),
            ("whisk score".into(), (whisk * 22.0).min(100.0)),
        ],
        stability,
        ratio,
        droplet_um,
        max_oil_ml,
        class,
    })
}

pub fn print_result(res: &Resultado) {
    println!("{}", res.headline);
    for (label, value, note) in &res.rows {
        println!("{:<24} {:<28} {}", label, value, note);
    }
    println!(
        "stability {:.0}% · ratio {:.1}:1 · droplets {:.0} µm · max oil {:.0} ml",
        res.stability, res.ratio, res.droplet_um, res.max_oil_ml
    );
}

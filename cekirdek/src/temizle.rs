//! Uzak (Drive) veriyi temizleme ve veri kaybi korumasi.
//!
//! `sanitize_remote` uzak JSON'u beyaz listeyle yeniden kurar (renk/ikon enjeksiyonuna karsi tek
//! savunma hatti); `remote_suspicious` ve `drive_push_blocked` yerel veriyi sessiz silinmeye karsi korur.

use serde_json::{Map, Value, json};

use crate::js::{self, dilim, dizi, dogru, number, sayi, string};

/// Uzak veri sinirlari (`DRIVE_MAX`).
pub mod sinir {
    pub const EXPENSES: usize = 20000;
    pub const INCOME_ENTRIES: usize = 5000;
    pub const DEBTS: usize = 50;
    pub const PAYMENTS: usize = 2000;
    pub const CATEGORIES: usize = 200;
    pub const TEMPLATES: usize = 200;
    pub const RECURRING: usize = 200;
    pub const BUDGET_PROFILES: usize = 50;
    pub const AI_NOTES: usize = 20;
    pub const AI_LIST: usize = 8;
    pub const JEV_ANOMALIES: usize = 12;
    pub const NOTE_LEN: usize = 200;
    pub const LABEL_LEN: usize = 60;
    pub const TEXT_LEN: usize = 600;
    pub const MONTH_KEY_LEN: usize = 7;
    pub const MAX_AMOUNT: f64 = 1e9;
}

pub const JEV_SEVERITIES: [&str; 3] = ["high", "warn", "info"];
pub const JEV_KINDS: [&str; 7] = [
    "cat_daily_spike",
    "freq_spike",
    "budget_projection",
    "overspend_rate",
    "mom_shift",
    "amount_outlier",
    "silent_recurring",
];
const TS_UST: f64 = 4_102_444_800_000.0;

/// Nesne ozelligi (`x.ad`); nesne degilse `undefined`.
fn oz<'a>(v: Option<&'a Value>, ad: &str) -> Option<&'a Value> {
    match v {
        Some(Value::Object(m)) if js::nesne_mi(v) => m.get(ad),
        _ => None,
    }
}

pub fn s_str(v: Option<&Value>, max: usize) -> String {
    if js::bos_mu(v) {
        return String::new();
    }
    dilim(&string(v), max)
}

/// Kontrol karakterlerini (satir sonu haric) temizler.
pub fn s_text(v: Option<&Value>, max: usize) -> String {
    s_str(v, max)
        .chars()
        .filter(|c| !matches!(*c as u32, 0..=8 | 0xb | 0xc | 0xe..=0x1f | 0x7f))
        .collect()
}

pub fn s_icon(v: Option<&Value>) -> String {
    let s: String = s_text(v, 8)
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n' | '\t'))
        .collect();
    let s = js::kirp(&s);
    if s.is_empty() {
        "📦".into()
    } else {
        s.into()
    }
}

pub fn s_id(v: Option<&Value>) -> String {
    s_str(v, 64)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'))
        .collect()
}

fn kat_id(v: Option<&Value>) -> String {
    s_str(v, 40)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// `#rrggbb` (kucuk harf) ya da `None`.
pub fn s_color(v: Option<&Value>) -> Option<String> {
    let c = js::kirp(&s_str(v, 16)).to_lowercase();
    let b = c.as_bytes();
    (b.len() == 7
        && b[0] == b'#'
        && b[1..]
            .iter()
            .all(|x| matches!(x, b'0'..=b'9' | b'a'..=b'f')))
    .then_some(c)
}

pub fn s_num(v: Option<&Value>, min: f64, max: f64) -> Option<f64> {
    let n = match js::sayi_mi(v) {
        Some(x) => x,
        None => js::parse_float(&string(v)),
    };
    n.is_finite().then(|| js::max(min, js::min(max, n)))
}

/// `YYYY-MM-DD` (2000-2100) ya da `None`.
pub fn s_date_str(v: Option<&Value>) -> Option<String> {
    let d = dilim(js::kirp(&s_str(v, 32)), 10);
    let b = d.as_bytes();
    let bicim = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, x)| i == 4 || i == 7 || x.is_ascii_digit());
    if !bicim {
        return None;
    }
    let (y, m, g): (u32, u32, u32) = (
        d[..4].parse().ok()?,
        d[5..7].parse().ok()?,
        d[8..].parse().ok()?,
    );
    ((2000..=2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&g)).then_some(d)
}

/// `YYYY-MM` ya da `None`.
pub fn s_month_key(v: Option<&Value>) -> Option<String> {
    let m = dilim(js::kirp(&s_str(v, 16)), sinir::MONTH_KEY_LEN);
    let b = m.as_bytes();
    let ok = b.len() == 7
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && matches!((b[5], b[6]), (b'0', b'1'..=b'9') | (b'1', b'0'..=b'2'));
    ok.then_some(m)
}

fn kirpik_metin(v: Option<&Value>, max: usize, varsayilan: &str) -> String {
    let s = s_text(v, max);
    let s = js::kirp(&s);
    if s.is_empty() {
        varsayilan.into()
    } else {
        s.into()
    }
}

/// Uzak veriyi temizler: `{state, dropped, kept}` ya da (gecersizse) `null`.
///
/// `ini`: uygulamanin bos durumu (`ini()`), `dc`: varsayilan kategoriler, `simdi`: `Date.now()`.
pub fn sanitize_remote(raw: Option<&Value>, ini: &Value, dc: &Value, simdi: f64) -> Value {
    let Some(r) = js::sozluk(raw) else {
        return Value::Null;
    };
    let raw = raw.expect("raw");
    let (mut dropped, mut kept) = (0u64, 0u64);
    let mut out: Map<String, Value> = ini.as_object().cloned().unwrap_or_default();

    // Kategoriler
    let mut cats: Vec<Value> = Vec::new();
    for rc in dizi(r.get("categories"), sinir::CATEGORIES) {
        if !js::nesne_mi(Some(rc)) {
            dropped += 1;
            continue;
        }
        let cid = kat_id(oz(Some(rc), "id"));
        let clabel = js::kirp(&s_text(oz(Some(rc), "label"), sinir::LABEL_LEN)).to_string();
        let ccolor = s_color(oz(Some(rc), "color"));
        let Some(renk) = ccolor.filter(|_| !cid.is_empty() && !clabel.is_empty()) else {
            dropped += 1;
            continue;
        };
        cats.push(json!({"id": cid, "label": clabel, "icon": s_icon(oz(Some(rc), "icon")), "color": renk}));
        kept += 1;
    }
    if cats.is_empty() {
        cats = dc.as_array().cloned().unwrap_or_default();
    }
    let kat_idler: Vec<String> = cats.iter().map(|c| string(c.get("id"))).collect();
    let yedek = kat_idler.first().cloned().unwrap_or_default();
    let kat_ok = |v: Option<&Value>| {
        let id = kat_id(v);
        if kat_idler.contains(&id) {
            id
        } else {
            yedek.clone()
        }
    };
    out.insert("categories".into(), Value::Array(cats.clone()));

    // Harcamalar
    let mut ex = Vec::new();
    for (j, re) in dizi(r.get("expenses"), sinir::EXPENSES).iter().enumerate() {
        if !js::nesne_mi(Some(re)) {
            dropped += 1;
            continue;
        }
        let tutar = s_num(
            oz(Some(re), "amount"),
            -sinir::MAX_AMOUNT,
            sinir::MAX_AMOUNT,
        );
        let tarih = s_date_str(oz(Some(re), "date"));
        let (Some(tutar), Some(tarih)) = (tutar, tarih) else {
            dropped += 1;
            continue;
        };
        let id = s_id(oz(Some(re), "id"));
        let mut item = Map::new();
        item.insert(
            "id".into(),
            json!(if id.is_empty() { format!("ex_{j}") } else { id }),
        );
        item.insert("amount".into(), sayi(tutar));
        item.insert("category".into(), json!(kat_ok(oz(Some(re), "category"))));
        item.insert(
            "note".into(),
            json!(s_text(oz(Some(re), "note"), sinir::NOTE_LEN)),
        );
        item.insert("date".into(), json!(tarih));
        item.insert("time".into(), json!(s_text(oz(Some(re), "time"), 16)));
        if dogru(oz(Some(re), "recurringId")) {
            item.insert(
                "recurringId".into(),
                json!(s_id(oz(Some(re), "recurringId"))),
            );
        }
        if dogru(oz(Some(re), "autoRecurring")) {
            item.insert("autoRecurring".into(), json!(true));
        }
        ex.push(Value::Object(item));
        kept += 1;
    }
    out.insert("expenses".into(), Value::Array(ex));

    // Gelir girisleri
    let mut inc = Vec::new();
    for (k, ri) in dizi(r.get("incomeEntries"), sinir::INCOME_ENTRIES)
        .iter()
        .enumerate()
    {
        if !js::nesne_mi(Some(ri)) {
            dropped += 1;
            continue;
        }
        let (Some(tutar), Some(ay)) = (
            s_num(oz(Some(ri), "amount"), 0.0, sinir::MAX_AMOUNT),
            s_month_key(oz(Some(ri), "monthKey")),
        ) else {
            dropped += 1;
            continue;
        };
        let id = s_id(oz(Some(ri), "id"));
        inc.push(json!({
            "id": if id.is_empty() { format!("ie_{k}") } else { id },
            "monthKey": ay, "amount": sayi(tutar),
            "category": s_text(oz(Some(ri), "category"), 40),
            "note": s_text(oz(Some(ri), "note"), sinir::NOTE_LEN),
        }));
        kept += 1;
    }
    out.insert("incomeEntries".into(), Value::Array(inc));

    // Eski gelir haritasi
    let mut inc_map = Map::new();
    if let Some(m) = js::sozluk(r.get("incomes")) {
        for mk in js::anahtarlar(r.get("incomes")).into_iter().take(240) {
            let key = s_month_key(Some(&Value::String(mk.clone())));
            let val = s_num(m.get(&mk), 0.0, sinir::MAX_AMOUNT);
            match (key, val) {
                (Some(k), Some(v)) => {
                    inc_map.insert(k, sayi(v));
                }
                _ => dropped += 1,
            }
        }
    }
    out.insert("incomes".into(), Value::Object(js::js_sirali(inc_map)));

    // Borclar
    let mut debts = Vec::new();
    for (d, rd) in dizi(r.get("debts"), sinir::DEBTS).iter().enumerate() {
        if !js::nesne_mi(Some(rd)) {
            dropped += 1;
            continue;
        }
        let (Some(toplam), Some(odenen)) = (
            s_num(oz(Some(rd), "total"), 0.0, sinir::MAX_AMOUNT),
            s_num(oz(Some(rd), "paid"), 0.0, sinir::MAX_AMOUNT),
        ) else {
            dropped += 1;
            continue;
        };
        let mut pays = Vec::new();
        for (q, rp) in dizi(oz(Some(rd), "payments"), sinir::PAYMENTS)
            .iter()
            .enumerate()
        {
            if !js::nesne_mi(Some(rp)) {
                dropped += 1;
                continue;
            }
            let (Some(t), Some(tarih)) = (
                s_num(oz(Some(rp), "amount"), 0.0, sinir::MAX_AMOUNT),
                s_date_str(oz(Some(rp), "date")),
            ) else {
                dropped += 1;
                continue;
            };
            let id = s_id(oz(Some(rp), "id"));
            pays.push(json!({"id": if id.is_empty() { format!("p_{q}") } else { id }, "amount": sayi(t), "date": tarih}));
        }
        let id = s_id(oz(Some(rd), "id"));
        debts.push(json!({
            "id": if id.is_empty() { format!("d_{d}") } else { id },
            "label": kirpik_metin(oz(Some(rd), "label"), sinir::LABEL_LEN, "Borç"),
            "icon": s_icon(oz(Some(rd), "icon")),
            "total": sayi(toplam), "paid": sayi(odenen), "payments": pays,
        }));
        kept += 1;
    }
    let debts = if debts.is_empty() {
        ini.get("debts").cloned().unwrap_or(json!([]))
    } else {
        Value::Array(debts)
    };
    out.insert("debts".into(), debts);

    // Butce limitleri
    let mut budgets = Map::new();
    if let Some(m) = js::sozluk(r.get("budgets")) {
        for bk in js::anahtarlar(r.get("budgets"))
            .into_iter()
            .take(sinir::CATEGORIES)
        {
            let cid = kat_id(Some(&Value::String(bk.clone())));
            let val = s_num(m.get(&bk), 0.0, sinir::MAX_AMOUNT);
            match val {
                Some(v) if !cid.is_empty() && kat_idler.contains(&cid) && v > 0.0 => {
                    budgets.insert(cid, sayi(v));
                }
                _ => dropped += 1,
            }
        }
    }
    out.insert("budgets".into(), Value::Object(js::js_sirali(budgets)));

    // Hizli sablonlar
    let mut tpls = Vec::new();
    for (z, rt) in dizi(r.get("templates"), sinir::TEMPLATES)
        .iter()
        .enumerate()
    {
        if !js::nesne_mi(Some(rt)) {
            dropped += 1;
            continue;
        }
        let Some(t) = s_num(oz(Some(rt), "amount"), 0.0, sinir::MAX_AMOUNT) else {
            dropped += 1;
            continue;
        };
        let id = s_id(oz(Some(rt), "id"));
        tpls.push(json!({
            "id": if id.is_empty() { format!("tp_{z}") } else { id },
            "category": kat_ok(oz(Some(rt), "category")), "amount": sayi(t),
            "note": s_text(oz(Some(rt), "note"), sinir::NOTE_LEN),
            "label": s_text(oz(Some(rt), "label"), sinir::LABEL_LEN),
        }));
        kept += 1;
    }
    out.insert("templates".into(), Value::Array(tpls));

    // Tekrarlayan harcamalar
    let mut recs = Vec::new();
    for (w, rr) in dizi(r.get("recurring"), sinir::RECURRING)
        .iter()
        .enumerate()
    {
        if !js::nesne_mi(Some(rr)) {
            dropped += 1;
            continue;
        }
        let (Some(t), Some(gun)) = (
            s_num(oz(Some(rr), "amount"), 0.0, sinir::MAX_AMOUNT),
            s_num(oz(Some(rr), "dayOfMonth"), 1.0, 31.0),
        ) else {
            dropped += 1;
            continue;
        };
        let aylar: Vec<Value> = dizi(oz(Some(rr), "paidMonths"), 240)
            .iter()
            .filter_map(|pm| s_month_key(Some(pm)).map(Value::String))
            .collect();
        let id = s_id(oz(Some(rr), "id"));
        recs.push(json!({
            "id": if id.is_empty() { format!("r_{w}") } else { id },
            "label": kirpik_metin(oz(Some(rr), "label"), sinir::LABEL_LEN, "Ödeme"),
            "category": kat_ok(oz(Some(rr), "category")), "amount": sayi(t),
            "dayOfMonth": sayi((gun + 0.5).floor()), "paidMonths": aylar,
        }));
        kept += 1;
    }
    out.insert("recurring".into(), Value::Array(recs));

    // Tasarruf hedefi
    let tasarruf = r.get("savings").filter(|v| dogru(Some(v)));
    let hedef = s_num(oz(tasarruf, "goal"), 0.0, sinir::MAX_AMOUNT);
    out.insert(
        "savings".into(),
        json!({"goal": sayi(hedef.unwrap_or(0.0)),
               "label": kirpik_metin(oz(tasarruf, "label"), sinir::LABEL_LEN, "Tasarruf Hedefi")}),
    );

    // Butce profilleri
    let mut profs = Vec::new();
    for (v, rp) in dizi(r.get("budgetProfiles"), sinir::BUDGET_PROFILES)
        .iter()
        .enumerate()
    {
        if !js::nesne_mi(Some(rp)) {
            dropped += 1;
            continue;
        }
        let ad = js::kirp(&s_text(oz(Some(rp), "name"), sinir::LABEL_LEN)).to_string();
        if ad.is_empty() {
            dropped += 1;
            continue;
        }
        let mut b = Map::new();
        if let Some(m) = js::sozluk(oz(Some(rp), "budgets")) {
            for bk in js::anahtarlar(oz(Some(rp), "budgets"))
                .into_iter()
                .take(sinir::CATEGORIES)
            {
                let cid = kat_id(Some(&Value::String(bk.clone())));
                match s_num(m.get(&bk), 0.0, sinir::MAX_AMOUNT) {
                    Some(val) if !cid.is_empty() => {
                        b.insert(cid, sayi(val));
                    }
                    _ => dropped += 1,
                }
            }
        }
        let id = s_id(oz(Some(rp), "id"));
        profs.push(json!({"id": if id.is_empty() { format!("bp_{v}") } else { id }, "name": ad, "budgets": js::js_sirali(b)}));
        kept += 1;
    }
    out.insert("budgetProfiles".into(), Value::Array(profs));

    // AI notlari
    let mut notlar = Map::new();
    if let Some(m) = js::sozluk(r.get("aiNotes")) {
        for nk in js::anahtarlar(r.get("aiNotes")).into_iter().take(240) {
            let mk = s_month_key(Some(&Value::String(nk.clone())));
            let (Some(mk), Some(Value::Array(liste_ham))) = (mk, m.get(&nk)) else {
                dropped += 1;
                continue;
            };
            let mut liste = Vec::new();
            for (idx, rn) in liste_ham.iter().take(sinir::AI_NOTES).enumerate() {
                if !js::nesne_mi(Some(rn)) {
                    dropped += 1;
                    continue;
                }
                let metinler = |ad: &str| -> Vec<Value> {
                    dizi(oz(Some(rn), ad), sinir::AI_LIST)
                        .iter()
                        .map(|b| json!(s_text(Some(b), sinir::TEXT_LEN)))
                        .collect()
                };
                let ts = s_num(oz(Some(rn), "ts"), 0.0, TS_UST);
                let id = s_id(oz(Some(rn), "id"));
                liste.push(json!({
                    "id": if id.is_empty() { format!("ai_{idx}") } else { id },
                    "ts": sayi(ts.unwrap_or(simdi)),
                    "mode": s_text(oz(Some(rn), "mode"), 40),
                    "headline": s_text(oz(Some(rn), "headline"), sinir::TEXT_LEN),
                    "summary": s_text(oz(Some(rn), "summary"), sinir::TEXT_LEN),
                    "bullets": metinler("bullets"), "actions": metinler("actions"),
                }));
            }
            notlar.insert(mk, Value::Array(liste));
        }
    }
    out.insert("aiNotes".into(), Value::Object(js::js_sirali(notlar)));

    // Jev anomali kayitlari (tipli, beyaz liste)
    let mut jan = Vec::new();
    for (ix, ra) in dizi(r.get("jevAnomalies"), sinir::JEV_ANOMALIES)
        .iter()
        .enumerate()
    {
        if !js::nesne_mi(Some(ra)) {
            dropped += 1;
            continue;
        }
        let tur_ham = oz(Some(ra), "kind").filter(|v| dogru(Some(v)));
        let tur = if tur_ham.is_some() {
            string(tur_ham)
        } else {
            String::new()
        };
        let sev_ham = oz(Some(ra), "severity").filter(|v| dogru(Some(v)));
        let sev = if sev_ham.is_some() {
            string(sev_ham)
        } else {
            String::new()
        };
        if !JEV_KINDS.contains(&tur.as_str()) || !JEV_SEVERITIES.contains(&sev.as_str()) {
            dropped += 1;
            continue;
        }
        let mut data = Map::new();
        if let Some(m) = js::sozluk(oz(Some(ra), "data")) {
            for dk in js::anahtarlar(oz(Some(ra), "data")).into_iter().take(12) {
                let dv = m.get(&dk);
                let kk = dilim(&dk, 32);
                match dv {
                    Some(Value::Number(n)) => {
                        if let Some(x) = n.as_f64().filter(|x| x.is_finite()) {
                            data.insert(kk, sayi(x));
                        }
                    }
                    Some(Value::String(_)) => {
                        data.insert(kk, json!(s_text(dv, 120)));
                    }
                    Some(Value::Bool(b)) => {
                        data.insert(kk, json!(b));
                    }
                    _ => {}
                }
            }
        }
        let score = s_num(oz(Some(ra), "score"), 0.0, 1e6);
        let pv = s_num(oz(Some(ra), "pValue"), 0.0, 1.0);
        let ts = s_num(oz(Some(ra), "ts"), 0.0, TS_UST);
        let id = s_id(oz(Some(ra), "id"));
        jan.push(json!({
            "id": if id.is_empty() { format!("{tur}|{ix}") } else { id },
            "kind": tur, "severity": sev,
            "categoryId": kat_ok(oz(Some(ra), "categoryId")),
            "score": sayi(score.unwrap_or(0.0)), "pValue": sayi(pv.unwrap_or(0.0)),
            "data": js::js_sirali(data), "ts": sayi(ts.unwrap_or(simdi)),
        }));
        kept += 1;
    }
    out.insert("jevAnomalies".into(), Value::Array(jan));
    let meta = r.get("jevMeta").filter(|v| dogru(Some(v)));
    let gorulen: Vec<Value> = match oz(meta, "seen") {
        Some(Value::Array(a)) => a
            .iter()
            .take(sinir::JEV_ANOMALIES)
            .map(|v| s_id(Some(v)))
            .filter(|s| !s.is_empty())
            .map(Value::String)
            .collect(),
        _ => Vec::new(),
    };
    let tarama = meta
        .and_then(|_| s_num(oz(meta, "scanTs"), 0.0, TS_UST))
        .filter(|x| *x != 0.0)
        .unwrap_or(0.0);
    out.insert(
        "jevMeta".into(),
        json!({"scanTs": sayi(tarama), "seen": gorulen}),
    );
    let _ = raw;
    json!({"state": out, "dropped": dropped, "kept": kept})
}

fn harcama_toplami(durum: Option<&Value>) -> (usize, f64) {
    let ex = oz(durum, "expenses").filter(|v| dogru(Some(v)));
    let n = js::length(ex).unwrap_or(0);
    let toplam = match ex {
        Some(Value::Array(a)) => a
            .iter()
            .map(|e| {
                let x = number(oz(Some(e), "amount"));
                if x.is_nan() || x == 0.0 { 0.0 } else { x }
            })
            .sum(),
        _ => 0.0,
    };
    (n, toplam)
}

/// Uzak veri "supheli" mi: `empty_remote` | `tiny_remote` | `""`.
pub fn remote_suspicious(remote: Option<&Value>, local: Option<&Value>) -> &'static str {
    let (le, ls) = harcama_toplami(local.filter(|v| dogru(Some(v))));
    let (re, rs) = harcama_toplami(remote.filter(|v| dogru(Some(v))));
    if le > 0 && re == 0 {
        return "empty_remote";
    }
    if ls > 0.0 && rs < ls * 0.1 {
        return "tiny_remote";
    }
    ""
}

/// Yerelde kaydedilmeye deger kayit sayisi.
pub fn state_record_count(state: Option<&Value>) -> usize {
    if !js::nesne_mi(state) {
        return 0;
    }
    let uz = |ad: &str| js::length(oz(state, ad).filter(|v| dogru(Some(v)))).unwrap_or(0);
    let anah = |ad: &str| js::anahtarlar(oz(state, ad).filter(|v| dogru(Some(v)))).len();
    let mut n = uz("expenses")
        + uz("incomeEntries")
        + anah("incomes")
        + uz("templates")
        + uz("recurring")
        + uz("budgetProfiles")
        + anah("budgets");
    if let Some(Value::Array(borclar)) = oz(state, "debts").filter(|v| dogru(Some(v))) {
        n += borclar
            .iter()
            .filter(|d| {
                let pos = |ad: &str| {
                    let x = number(oz(Some(d), ad));
                    !x.is_nan() && x > 0.0
                };
                pos("total")
                    || pos("paid")
                    || js::length(oz(Some(d), "payments").filter(|v| dogru(Some(v)))).unwrap_or(0)
                        > 0
            })
            .count();
    }
    let tasarruf = oz(state, "savings").filter(|v| dogru(Some(v)));
    let hedef = number(oz(tasarruf, "goal"));
    if tasarruf.is_some() && !hedef.is_nan() && hedef > 0.0 {
        n += 1;
    }
    n
}

/// Bos yerel veri uzaga YAZILMAZ; `force` yalniz kullanicinin acik "Yereli gonder" eylemi.
pub fn drive_push_blocked(state: Option<&Value>, force: bool) -> Option<&'static str> {
    if force {
        return None;
    }
    (state_record_count(state) == 0).then_some("empty_local")
}

#[cfg(test)]
mod testler {
    use super::*;

    fn ini() -> Value {
        json!({"expenses": [], "incomes": {}, "incomeEntries": [],
               "debts": [{"id": "kart", "label": "Kart", "icon": "💳", "total": 0, "paid": 0, "payments": []}],
               "budgets": {}, "categories": [], "templates": [], "recurring": [],
               "savings": {"goal": 0, "label": "Tasarruf"}, "budgetProfiles": [],
               "jevAnomalies": [], "jevMeta": {"scanTs": 0, "seen": []}})
    }

    fn dc() -> Value {
        json!([{"id": "market", "label": "Market", "icon": "🛒", "color": "#22c55e"}])
    }

    #[test]
    fn temizleyiciler() {
        assert_eq!(s_color(Some(&json!(" #ABCDEF "))), Some("#abcdef".into()));
        assert_eq!(s_color(Some(&json!("red"))), None);
        assert_eq!(
            s_date_str(Some(&json!("2026-02-30T10:00"))),
            Some("2026-02-30".into())
        );
        assert_eq!(s_date_str(Some(&json!("1999-01-01"))), None);
        assert_eq!(s_month_key(Some(&json!("2026-13"))), None);
        assert_eq!(s_num(Some(&json!("12abc")), 0.0, 10.0), Some(10.0));
        assert_eq!(s_num(Some(&json!("x")), 0.0, 10.0), None);
        assert_eq!(s_icon(Some(&json!(" \n "))), "📦");
        assert_eq!(s_id(Some(&json!("a b<script>"))), "abscript");
    }

    #[test]
    fn sanitize_saldiri_ve_sayim() {
        let raw = json!({
            "categories": [{"id": "market", "label": "Market", "icon": "🛒", "color": "#22c55e"},
                           {"id": "x", "label": "Kotu", "color": "red;background:url(x)"}],
            "expenses": [{"id": "e1", "amount": "150", "category": "yok", "date": "2026-03-01", "note": "a\u{0}b"},
                         {"amount": 5, "date": "bozuk"}, 7],
            "budgets": {"market": 100, "yok": 50},
            "savings": {"goal": "2000"},
        });
        let r = sanitize_remote(Some(&raw), &ini(), &dc(), 1.0);
        let s = &r["state"];
        assert_eq!(s["categories"].as_array().unwrap().len(), 1);
        assert_eq!(s["expenses"][0]["category"], json!("market"));
        assert_eq!(s["expenses"][0]["note"], json!("ab"));
        assert_eq!(s["budgets"], json!({"market": 100}));
        assert_eq!(s["savings"]["goal"], json!(2000));
        assert_eq!(r["dropped"], json!(4));
        assert_eq!(
            sanitize_remote(Some(&json!([1])), &ini(), &dc(), 1.0),
            Value::Null
        );
        assert_eq!(state_record_count(Some(s)), 3);
        assert_eq!(drive_push_blocked(Some(&ini()), false), Some("empty_local"));
        assert_eq!(drive_push_blocked(Some(&ini()), true), None);
        let yerel = json!({"expenses": [{"amount": 100}]});
        assert_eq!(
            remote_suspicious(Some(&json!({"expenses": []})), Some(&yerel)),
            "empty_remote"
        );
        assert_eq!(
            remote_suspicious(Some(&json!({"expenses": [{"amount": 5}]})), Some(&yerel)),
            "tiny_remote"
        );
    }
}

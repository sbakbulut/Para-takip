//! Turetilmis veriler (eski `App` icindeki `useMemo` hesaplari): ay/gun toplamlari, gelirler,
//! aylik icgoruler (`monthlyInsights`), AI girdisi (`monthlyAiInput`), alti aylik karsilastirma
//! (`mComp`), nakit akisi ve butce uyarisi. Toplama sirasi ve nesne anahtar sirasi JS ile aynidir.

use crate::js;
use crate::sayi::ay_gun_sayisi;
use serde_json::{Map, Value, json};

/// JS duz nesnesine `m[k] = (m[k] || 0) + x` ile biriken toplam (ekleme sirasi korunur).
#[derive(Default)]
struct Toplam(Map<String, Value>);

impl Toplam {
    fn ekle(&mut self, k: String, x: f64) {
        let eski = self.al(&k);
        self.0.insert(k, json!(eski + x));
    }
    fn al(&self, k: &str) -> f64 {
        // `(m[k] || 0)`: kayit yoksa 0 (NaN de 0 olur).
        match self.0.get(k).and_then(Value::as_f64) {
            Some(x) if !x.is_nan() => x,
            _ => 0.0,
        }
    }
    fn var_mi(&self, k: &str) -> bool {
        self.0.contains_key(k)
    }
    /// `Object.keys` sirasi.
    fn anahtarlar(&self) -> Vec<String> {
        js::js_anahtar_sirasi(&self.0)
    }
    fn json(&self) -> Value {
        let mut o = Map::new();
        for k in self.anahtarlar() {
            o.insert(k.clone(), js::sayi(self.al(&k)));
        }
        Value::Object(o)
    }
}

fn tutar(e: &Value) -> f64 {
    js::number(e.get("amount"))
}

fn metin<'a>(e: &'a Value, a: &str) -> Option<&'a str> {
    e.get(a).and_then(Value::as_str)
}

/// `e.date && e.date.startsWith(k)`.
fn ayda(e: &Value, k: &str) -> bool {
    metin(e, "date").is_some_and(|d| !d.is_empty() && d.starts_with(k))
}

/// `(x || 0)` sayisal okuma.
fn ya_sifir(v: Option<&Value>) -> f64 {
    let x = js::number(v);
    if js::dogru(v) && !x.is_nan() { x } else { 0.0 }
}

fn yuvarla(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn sayi_ya_null(x: Option<f64>) -> Value {
    x.map_or(Value::Null, js::sayi)
}

/// `fc(id)`: kategori nesnesi ya da varsayilan.
fn kategori(kat: &[Value], id: &str) -> Value {
    kat.iter()
        .find(|c| js::string(c.get("id")) == id)
        .cloned()
        .unwrap_or_else(|| json!({"icon": "📦", "label": id, "color": "#78716c"}))
}

/// Ay geliri: o aya ait girisler varsa toplami, yoksa `(S.incomes && S.incomes[k]) || 0` (ham deger).
fn ay_geliri(s: &Value, k: &str) -> Value {
    let girisler: Vec<&Value> = js::dizi(s.get("incomeEntries"), usize::MAX)
        .iter()
        .filter(|e| metin(e, "monthKey") == Some(k))
        .collect();
    if !girisler.is_empty() {
        return js::sayi(girisler.iter().fold(0.0, |t, e| t + tutar(e)));
    }
    match s.get("incomes").and_then(|g| g.get(k)) {
        Some(v) if js::dogru(Some(v)) => v.clone(),
        _ => json!(0),
    }
}

fn ay_anahtari(y: f64, m: f64) -> String {
    let toplam = y * 12.0 + m;
    let yil = (toplam / 12.0).floor();
    let ay = toplam.rem_euclid(12.0);
    format!("{}-{:02}", js::sayi_metni(yil), ay as i64 + 1)
}

/// Ana giris: `turet(S, cats, secenek)`.
/// `secenek`: `vMK`, `cMK`, `incMK`, `dt`, `today`, `nowDay`, `nowY`, `nowM`, `MN`.
pub fn turet(s: Option<&Value>, kat: Option<&Value>, sec: Option<&Value>) -> Value {
    let bos = Value::Null;
    let s = s.unwrap_or(&bos);
    let sec = sec.unwrap_or(&bos);
    let kat = js::dizi(kat, usize::MAX);
    let al = |a: &str| js::string(sec.get(a));
    let (vmk, cmk, incmk, dt, bugun) = (al("vMK"), al("cMK"), al("incMK"), al("dt"), al("today"));
    let harcamalar = js::dizi(s.get("expenses"), usize::MAX);
    let butceler = s.get("budgets");
    let butce = |id: &str| ya_sifir(butceler.and_then(|b| b.get(id)));

    let m_ex: Vec<&Value> = harcamalar.iter().filter(|e| ayda(e, &vmk)).collect();
    let t_m = m_ex.iter().fold(0.0, |t, e| t + tutar(e));
    fn gunde<'a>(h: &'a [Value], g: &'a str) -> impl Iterator<Item = &'a Value> {
        h.iter().filter(move |e| metin(e, "date") == Some(g))
    }
    let t_se = gunde(harcamalar, &dt).fold(0.0, |t, e| t + tutar(e));
    let t_t = gunde(harcamalar, &bugun).fold(0.0, |t, e| t + tutar(e));
    let mut c_to = Toplam::default();
    let mut e_ds = Toplam::default();
    for e in &m_ex {
        c_to.ekle(js::string(e.get("category")), tutar(e));
        let gun = metin(e, "date")
            .unwrap_or("")
            .split('-')
            .nth(2)
            .map(|x| json!(x));
        let d = crate::sayi::parse_int(gun.as_ref());
        e_ds.ekle(js::sayi_metni(d), tutar(e));
    }

    // Bugun en cok harcanan kategori.
    let mut bugun_kat = Toplam::default();
    for e in gunde(harcamalar, &bugun) {
        bugun_kat.ekle(js::string(e.get("category")), tutar(e));
    }
    let mut en: Option<(String, f64)> = None;
    for id in bugun_kat.anahtarlar() {
        let x = bugun_kat.al(&id);
        if x > en.as_ref().map_or(0.0, |e| e.1) {
            en = Some((id, x));
        }
    }
    let bugun_en = en.map_or(
        Value::Null,
        |(id, x)| json!({"cat": kategori(kat, &id), "amount": js::sayi(x)}),
    );

    let m_in = ay_geliri(s, &vmk);
    let c_in = ay_geliri(s, &cmk);
    let inc_val = ay_geliri(s, &incmk);
    let c_sp = harcamalar
        .iter()
        .filter(|e| ayda(e, &cmk))
        .fold(0.0, |t, e| t + tutar(e));
    let t_d = js::dizi(s.get("debts"), usize::MAX)
        .iter()
        .fold(0.0, |t, d| {
            t + js::max(0.0, js::number(d.get("total")) - js::number(d.get("paid")))
        });

    let icgoru = aylik_icgoru(s, kat, sec, &m_ex, t_m, &vmk, &cmk);
    let ai_girdi = ai_girdisi(&icgoru, &vmk, &m_in);
    let m_comp = alti_ay(s, sec);
    let nakit: Vec<Value> = m_comp
        .iter()
        .filter(|m| js::number(m.get("income")) > 0.0 || js::number(m.get("expense")) > 0.0)
        .map(|m| json!({"label": m["label"], "net": m["net"], "income": m["income"], "expense": m["expense"]}))
        .collect();
    let butce_uyari = kat.iter().any(|c| {
        let id = js::string(c.get("id"));
        let b = butce(&id);
        b > 0.0 && c_to.al(&id) >= b * 0.8
    });

    let mut o = Map::new();
    o.insert("tM".into(), js::sayi(t_m));
    o.insert("tSe".into(), js::sayi(t_se));
    o.insert("tT".into(), js::sayi(t_t));
    o.insert("cTo".into(), c_to.json());
    o.insert("eDs".into(), e_ds.json());
    o.insert("todayTopCat".into(), bugun_en);
    o.insert("monthlyInsights".into(), icgoru);
    o.insert("mIn".into(), m_in);
    o.insert("cIn".into(), c_in);
    o.insert("incMKval".into(), inc_val);
    o.insert("monthlyAiInput".into(), ai_girdi);
    o.insert("cSp".into(), js::sayi(c_sp));
    o.insert("tD".into(), js::sayi(t_d));
    o.insert("mComp".into(), Value::Array(m_comp));
    o.insert("cashflow".into(), Value::Array(nakit));
    o.insert("budgetAlert".into(), json!(butce_uyari));
    o.insert(
        "annualData".into(),
        yillik(s, kat, js::number(sec.get("nowY"))),
    );
    Value::Object(o)
}

/// `monthlyInsights`.
fn aylik_icgoru(
    s: &Value,
    kat: &[Value],
    sec: &Value,
    m_ex: &[&Value],
    t_m: f64,
    vmk: &str,
    cmk: &str,
) -> Value {
    let mut parca = vmk.split('-');
    let y = js::number(parca.next().map(|x| json!(x)).as_ref());
    let m = js::number(parca.next().map(|x| json!(x)).as_ref()) - 1.0;
    let onceki_mk = ay_anahtari(y, m - 1.0);
    let harcamalar = js::dizi(s.get("expenses"), usize::MAX);
    let onceki: Vec<&Value> = harcamalar.iter().filter(|e| ayda(e, &onceki_mk)).collect();
    let onceki_toplam = onceki.iter().fold(0.0, |t, e| t + tutar(e));
    if m_ex.is_empty() && onceki.is_empty() {
        return Value::Null;
    }
    let mut simdi_kat = Toplam::default();
    let mut onceki_kat = Toplam::default();
    let mut gunler = Toplam::default();
    for e in m_ex {
        simdi_kat.ekle(js::string(e.get("category")), tutar(e));
        gunler.ekle(js::string(e.get("date")), tutar(e));
    }
    for e in &onceki {
        onceki_kat.ekle(js::string(e.get("category")), tutar(e));
    }
    let mut ids = Toplam::default();
    for k in simdi_kat
        .anahtarlar()
        .into_iter()
        .chain(onceki_kat.anahtarlar())
    {
        if !ids.var_mi(&k) {
            ids.0.insert(k, json!(true));
        }
    }
    struct Kalem {
        id: String,
        simdi: f64,
        once: f64,
        fark: f64,
    }
    let mut kalemler: Vec<Kalem> = ids
        .anahtarlar()
        .into_iter()
        .map(|id| {
            let (simdi, once) = (simdi_kat.al(&id), onceki_kat.al(&id));
            Kalem {
                id,
                simdi,
                once,
                fark: simdi - once,
            }
        })
        .collect();
    let sira = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal);
    kalemler.sort_by(|a, b| sira(b.simdi, a.simdi));
    let kalem_json = |k: &Kalem| {
        json!({"cat": kategori(kat, &k.id), "current": js::sayi(k.simdi), "previous": js::sayi(k.once),
               "change": js::sayi(k.fark), "share": js::sayi(if t_m > 0.0 { k.simdi / t_m } else { 0.0 })})
    };
    // Kararli siralamada ilk en buyuk/en kucuk.
    let mut buyume: Option<&Kalem> = None;
    let mut dusus: Option<&Kalem> = None;
    for k in &kalemler {
        if k.fark > 0.0 && buyume.is_none_or(|b| k.fark > b.fark) {
            buyume = Some(k);
        }
        if k.fark < 0.0 && dusus.is_none_or(|b| k.fark < b.fark) {
            dusus = Some(k);
        }
    }
    let ort_islem = if m_ex.is_empty() {
        0.0
    } else {
        t_m / m_ex.len() as f64
    };
    let mut en_buyuk: Option<&Value> = None;
    for e in m_ex {
        if en_buyuk.is_none_or(|b| tutar(e) > tutar(b)) {
            en_buyuk = Some(e);
        }
    }
    let anomali = en_buyuk
        .filter(|b| tutar(b) >= js::max(ort_islem * 2.2, js::max(350.0, t_m * 0.12)))
        .map_or(
            Value::Null,
            |b| json!({"expense": b, "cat": kategori(kat, &js::string(b.get("category")))}),
        );
    let mut en_gun: Option<(String, f64)> = None;
    for g in gunler.anahtarlar() {
        let x = gunler.al(&g);
        if en_gun.as_ref().is_none_or(|e| x > e.1) {
            en_gun = Some((g, x));
        }
    }
    let en_gun = en_gun.map_or(Value::Null, |(g, x)| {
        let son: String = {
            let u: Vec<u16> = g.encode_utf16().collect();
            String::from_utf16_lossy(&u[u.len().saturating_sub(2)..])
        };
        json!({"date": g, "day": js::sayi(js::number(Some(&json!(son)))), "amount": js::sayi(x)})
    });
    let tekrar = m_ex.iter().fold(0.0, |t, e| {
        t + if js::dogru(e.get("recurringId")) || js::dogru(e.get("autoRecurring")) {
            tutar(e)
        } else {
            0.0
        }
    });
    let tekrar_pay = if t_m > 0.0 { tekrar / t_m } else { 0.0 };
    let aktif = gunler.0.len();
    let simdi_gun = if vmk == cmk {
        js::max(1.0, js::number(sec.get("nowDay")))
    } else {
        ay_gun_sayisi(y, m)
    };
    let onceki_gun = ay_gun_sayisi(y, m - 1.0);
    let gunluk = t_m / simdi_gun;
    let onceki_gunluk = if onceki_toplam > 0.0 {
        onceki_toplam / onceki_gun
    } else {
        0.0
    };
    let tempo = (onceki_gunluk > 0.0).then(|| ((gunluk - onceki_gunluk) / onceki_gunluk) * 100.0);
    let mut risk: Option<(&Value, f64, f64, f64)> = None;
    for c in kat {
        let id = js::string(c.get("id"));
        let harcanan = simdi_kat.al(&id);
        let sinir = ya_sifir(s.get("budgets").and_then(|b| b.get(&id)));
        if sinir <= 0.0 || harcanan <= 0.0 {
            continue;
        }
        let oran = harcanan / sinir;
        if risk.is_none_or(|r| oran > r.3) {
            risk = Some((c, harcanan, sinir, oran));
        }
    }
    let risk = risk.map_or(Value::Null, |(c, h, l, o)| {
        json!({"cat": c, "spent": js::sayi(h), "limit": js::sayi(l), "ratio": js::sayi(o)})
    });
    json!({
        "currentTotal": js::sayi(t_m),
        "previousTotal": js::sayi(onceki_toplam),
        "deltaAmount": js::sayi(t_m - onceki_toplam),
        "deltaPct": sayi_ya_null((onceki_toplam > 0.0).then(|| ((t_m - onceki_toplam) / onceki_toplam) * 100.0)),
        "dailyAverage": js::sayi(gunluk),
        "previousDailyAverage": js::sayi(onceki_gunluk),
        "paceDeltaPct": sayi_ya_null(tempo),
        "activeDays": aktif,
        "categoryBreakdown": kalemler.iter().map(kalem_json).collect::<Vec<_>>(),
        "topCurrent": kalemler.first().map_or(Value::Null, kalem_json),
        "topGrowth": buyume.map_or(Value::Null, kalem_json),
        "topDecline": dusus.map_or(Value::Null, kalem_json),
        "anomaly": anomali,
        "topDay": en_gun,
        "recurringTotal": js::sayi(tekrar),
        "recurringShare": js::sayi(tekrar_pay),
        "budgetRisk": risk
    })
}

/// `monthlyAiInput`.
fn ai_girdisi(mi: &Value, vmk: &str, m_in: &Value) -> Value {
    if mi.is_null() {
        return Value::Null;
    }
    let n = |v: &Value, a: &str| js::number(v.get(a));
    let mut sinyal = Vec::new();
    let mut ipucu = Vec::new();
    let degisim = n(mi, "deltaAmount");
    let buyume = &mi["topGrowth"];
    let risk = &mi["budgetRisk"];
    let pay = n(mi, "recurringShare");
    let buyume_var = !buyume.is_null() && n(buyume, "change") > 0.0;
    let risk_var = !risk.is_null() && n(risk, "ratio") >= 0.85;
    if degisim > 0.0 {
        sinyal.push("spend_up");
    }
    if degisim < 0.0 {
        sinyal.push("spend_down");
    }
    if buyume_var {
        sinyal.push("category_growth");
    }
    if !mi["anomaly"].is_null() {
        sinyal.push("large_single_expense");
    }
    if risk_var {
        sinyal.push("budget_pressure");
    }
    if pay >= 0.35 {
        sinyal.push("recurring_weight");
    }
    if buyume_var {
        ipucu.push(json!({"type": "category_focus", "category": buyume["cat"]["label"], "amount": buyume["change"]}));
    }
    if risk_var {
        ipucu.push(json!({"type": "budget_risk", "category": risk["cat"]["label"], "ratio": risk["ratio"]}));
    }
    if pay >= 0.35 {
        ipucu.push(json!({"type": "recurring_review", "sharePct": js::sayi(pay * 100.0), "total": mi["recurringTotal"]}));
    }
    let gun = &mi["topDay"];
    if !gun.is_null() {
        ipucu.push(json!({"type": "peak_day", "date": gun["date"], "amount": gun["amount"]}));
    }
    let kategoriler: Vec<Value> = mi["categoryBreakdown"]
        .as_array()
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .take(5)
        .map(|k| {
            json!({"label": k["cat"]["label"], "icon": k["cat"]["icon"], "current": k["current"], "previous": k["previous"],
                   "change": k["change"], "sharePct": js::sayi(n(k, "share") * 100.0)})
        })
        .collect();
    let an = &mi["anomaly"];
    let anomali = if an.is_null() {
        Value::Null
    } else {
        let not = &an["expense"]["note"];
        json!({"label": if js::dogru(Some(not)) { not } else { &an["cat"]["label"] },
               "amount": an["expense"]["amount"], "date": an["expense"]["date"]})
    };
    json!({
        "monthKey": vmk,
        "totals": {
            "income": m_in,
            "expense": mi["currentTotal"],
            "previousExpense": mi["previousTotal"],
            "deltaAmount": mi["deltaAmount"],
            "deltaPct": mi["deltaPct"],
            "dailyAverage": mi["dailyAverage"],
            "previousDailyAverage": mi["previousDailyAverage"],
            "paceDeltaPct": mi["paceDeltaPct"]
        },
        "topCategories": kategoriler,
        "notable": {
            "topDay": if gun.is_null() { Value::Null } else { json!({"date": gun["date"], "amount": gun["amount"]}) },
            "anomaly": anomali
        },
        "recurring": {"total": mi["recurringTotal"], "sharePct": js::sayi(pay * 100.0)},
        "budget": if risk.is_null() { Value::Null } else {
            json!({"category": risk["cat"]["label"], "spent": risk["spent"], "limit": risk["limit"], "ratio": risk["ratio"]})
        },
        "signals": sinyal,
        "recommendationHints": ipucu
    })
}

/// `mComp`: son 6 ay (eskiden yeniye).
fn alti_ay(s: &Value, sec: &Value) -> Vec<Value> {
    let y0 = js::number(sec.get("nowY"));
    let m0 = js::number(sec.get("nowM"));
    let adlar = js::dizi(sec.get("MN"), usize::MAX);
    let harcamalar = js::dizi(s.get("expenses"), usize::MAX);
    let mut aylar = Vec::new();
    for i in 0..6 {
        let toplam_ay = y0 * 12.0 + m0 - f64::from(i);
        let yil = (toplam_ay / 12.0).floor();
        let ay = toplam_ay.rem_euclid(12.0);
        let mk = ay_anahtari(yil, ay);
        let ex: Vec<&Value> = harcamalar.iter().filter(|e| ayda(e, &mk)).collect();
        let toplam = ex.iter().fold(0.0, |t, e| t + tutar(e));
        let gelir = ay_geliri(s, &mk);
        let gelir_n = js::number(Some(&gelir));
        let mut kat = Toplam::default();
        for e in &ex {
            kat.ekle(js::string(e.get("category")), tutar(e));
        }
        let mut en: (Value, f64) = (Value::Null, 0.0);
        for k in kat.anahtarlar() {
            let x = kat.al(&k);
            if x > en.1 {
                en = (json!(k), x);
            }
        }
        let ad = js::string(adlar.get(ay as usize));
        aylar.push(json!({
            "key": mk,
            "label": js::dilim(&ad, 3),
            "fullLabel": ad,
            "year": js::sayi(yil),
            "expense": js::sayi(toplam),
            "income": gelir,
            "net": js::sayi(gelir_n - toplam),
            "savingRate": if gelir_n > 0.0 { js::sayi(yuvarla(((gelir_n - toplam) / gelir_n) * 100.0)) } else { Value::Null },
            "topCat": en.0,
            "topAmt": js::sayi(en.1)
        }));
    }
    aylar.reverse();
    aylar
}

/// `annualData`: secili yilin 12 ayi.
fn yillik(s: &Value, kat: &[Value], yil: f64) -> Value {
    let harcamalar = js::dizi(s.get("expenses"), usize::MAX);
    let (mut gelir, mut gider) = (0.0, 0.0);
    let mut kat_top = Toplam::default();
    for m in 0..12 {
        let mk = ay_anahtari(yil, f64::from(m));
        let ex: Vec<&Value> = harcamalar.iter().filter(|e| ayda(e, &mk)).collect();
        gider += ex.iter().fold(0.0, |t, e| t + tutar(e));
        for e in &ex {
            kat_top.ekle(js::string(e.get("category")), tutar(e));
        }
        gelir += js::number(Some(&ay_geliri(s, &mk)));
    }
    let mut en: Option<String> = None;
    let mut en_tutar = 0.0;
    for k in kat_top.anahtarlar() {
        let x = kat_top.al(&k);
        if x > en_tutar {
            en_tutar = x;
            en = Some(k);
        }
    }
    let net = gelir - gider;
    json!({
        "income": js::sayi(gelir),
        "expense": js::sayi(gider),
        "net": js::sayi(net),
        "rate": if gelir > 0.0 { js::sayi(yuvarla((net / gelir) * 100.0)) } else { Value::Null },
        "topCat": en.map_or(Value::Null, |id| kategori(kat, &id))
    })
}

/// `monthlyAiDraftSafe`: AI girdisinden yerel taslak (baslik, ozet, maddeler, aksiyonlar).
/// `para`: JS'te `f()` ile bicimlenmis tutarlar (`exp`, `anom`, `day`); `Intl` JS'te kalir.
pub fn ai_taslak(ai: Option<&Value>, dil: &str, kip: f64, para: Option<&Value>) -> Value {
    let Some(ai) = ai.filter(|v| js::dogru(Some(v))) else {
        return Value::Null;
    };
    let tr = dil == "tr";
    let p = |a: &str| js::string(para.and_then(|x| x.get(a)));
    let n = |v: &Value, a: &str| js::number(v.get(a));
    let st = |v: &Value| js::string(Some(v));
    let r = |x: f64| js::sayi_metni(yuvarla(x));
    let top = &ai["totals"];
    let degisim = n(top, "deltaAmount");
    let gider = ya_sifir(top.get("expense"));
    let gelir = ya_sifir(top.get("income"));
    let kapsama = || r(js::min(999.0, (gider / gelir) * 100.0));
    let sec3 = |a: &str, b: &str, c: &str| {
        (if degisim > 0.0 {
            a
        } else if degisim < 0.0 {
            b
        } else {
            c
        })
        .to_string()
    };
    let fx = p("exp");
    let (baslik, ozet) = match (tr, kip as i64) {
        (true, 0) => (
            sec3(
                "Bu ay harcama temposu biraz hızlanmış görünüyor.",
                "Bu ay harcama tarafı daha kontrollü ilerliyor.",
                "Bu ay genel harcama dengesi korunmuş görünüyor.",
            ),
            format!(
                "Bu ay toplam {fx} harcandı{}",
                if gelir > 0.0 {
                    format!(
                        ". Gelirin yaklaşık %{} kadarlık kısmı kullanıldı.",
                        kapsama()
                    )
                } else {
                    ".".into()
                }
            ),
        ),
        (true, 1) => (
            sec3(
                "Bu ay para akışında biraz daha dikkat isteyen bir tablo var.",
                "Bu ay para yönetimi geçen aya göre daha rahat görünüyor.",
                "Bu ay para akışı dengeli bir çizgide ilerliyor.",
            ),
            format!(
                "Harcamaların ana resmi daha net: toplam gider {fx}{}",
                if gelir > 0.0 {
                    format!(" ve bu rakam gelirin %{} seviyesinde.", kapsama())
                } else {
                    ".".into()
                }
            ),
        ),
        (true, _) => (
            sec3(
                "Bu ay ufak bir kontrol hamlesi yapmak iyi gelebilir.",
                "Bu ay kontrol sende, aynı tempoyu korumak yeterli görünüyor.",
                "Bu ay ekstra bir baskı sinyali görünmüyor.",
            ),
            format!(
                "Kısa bakışta toplam gider {fx}{}",
                if gelir > 0.0 {
                    format!(
                        " ve gelirinin %{} kadarlık bölümü harcamaya gitmiş.",
                        kapsama()
                    )
                } else {
                    ".".into()
                }
            ),
        ),
        (false, k) => {
            let b = match k {
                0 => sec3(
                    "Spending pressure looks higher this month.",
                    "Spending looks more controlled this month.",
                    "Spending balance looks stable this month.",
                ),
                1 => sec3(
                    "Cash flow needs closer attention this month.",
                    "Money management looks easier than last month.",
                    "Cash flow looks balanced this month.",
                ),
                _ => sec3(
                    "A more careful pace may help this month.",
                    "You seem to be in control this month.",
                    "The overall balance is holding steady.",
                ),
            };
            let o = if k == 0 || k == 1 {
                format!(
                    "Total spending is {fx}{}",
                    if gelir > 0.0 {
                        format!(", with spending at {}% of income.", kapsama())
                    } else {
                        ".".into()
                    }
                )
            } else {
                format!(
                    "This month total spending reached {fx}{}",
                    if gelir > 0.0 {
                        format!(" and used {}% of income.", kapsama())
                    } else {
                        ".".into()
                    }
                )
            };
            (b, o)
        }
    };
    let ilk = ai["topCategories"].get(0).filter(|v| js::dogru(Some(v)));
    let notable = &ai["notable"];
    let butce = &ai["budget"];
    let butce_var = js::dogru(Some(butce));
    let tekrar_pay = n(&ai["recurring"], "sharePct");
    let mut maddeler = Vec::new();
    if let Some(k) = ilk {
        let (ad, pay) = (st(&k["label"]), r(n(k, "sharePct")));
        maddeler.push(if tr {
            format!("{ad} bu ay toplam harcamanın %{pay} kadarını oluşturuyor.")
        } else {
            format!("{ad} makes up {pay}% of this month's spending.")
        });
    }
    let an = &notable["anomaly"];
    let gun = &notable["topDay"];
    if js::dogru(Some(an)) {
        let (t, a) = (st(&an["date"]), p("anom"));
        maddeler.push(if tr {
            format!("{t} tarihinde {a} tutarında dikkat isteyen bir harcama görünüyor.")
        } else {
            format!("There is a notable {a} expense on {t}.")
        });
    } else if js::dogru(Some(gun)) {
        let (t, a) = (st(&gun["date"]), p("day"));
        maddeler.push(if tr {
            format!("{t} tarihinde {a} ile ayın en yoğun harcama günü yaşandı.")
        } else {
            format!("The heaviest spending day was {t} with {a}.")
        });
    }
    if butce_var {
        let (ad, o) = (st(&butce["category"]), r(n(butce, "ratio") * 100.0));
        maddeler.push(if tr {
            format!("{ad} bütçesi şu an %{o} seviyesinde.")
        } else {
            format!("{ad} budget usage is at {o}%.")
        });
    } else if tekrar_pay >= 35.0 {
        let o = r(tekrar_pay);
        maddeler.push(if tr {
            format!("Tekrarlayan harcamalar toplam giderin %{o} kadarını oluşturuyor.")
        } else {
            format!("Recurring expenses account for {o}% of spending.")
        });
    }
    maddeler.truncate(3);
    let mut aksiyon = Vec::new();
    if butce_var && n(butce, "ratio") >= 0.85 {
        let ad = st(&butce["category"]);
        aksiyon.push(if tr {
            format!("{ad} limitini ay bitmeden bir kez daha kontrol et.")
        } else {
            format!("Watch the {ad} budget again before month-end.")
        });
    }
    if let Some(k) = ilk {
        let ad = st(&k["label"]);
        aksiyon.push(if tr {
            format!("Tasarruf için ilk bakman gereken yer {ad} kategorisi olabilir.")
        } else {
            format!("The first place to review for savings could be {ad}.")
        });
    }
    if tekrar_pay >= 35.0 {
        aksiyon.push(
            (if tr {
                "Tekrarlayan ödemeleri tek tek gözden geçirmek faydalı olabilir."
            } else {
                "It may help to review recurring payments one by one."
            })
            .to_string(),
        );
    }
    if aksiyon.is_empty() {
        aksiyon.push(
            (if tr {
                "Belirgin bir risk görünmüyor; mevcut tempoyu koruman yeterli."
            } else {
                "There is no strong risk signal; keeping the same pace is enough."
            })
            .to_string(),
        );
    }
    aksiyon.truncate(2);
    let etiketler: [&str; 3] = if tr {
        ["Dengeli Yorum", "Analitik Yorum", "Aksiyon Odağı"]
    } else {
        ["Balanced", "Analytical", "Action"]
    };
    json!({
        "headline": baslik,
        "summary": ozet,
        "bullets": maddeler,
        "actions": aksiyon,
        "mode": js::sayi(kip),
        "modeLabel": etiketler.get(kip as usize).map_or(Value::Null, |x| json!(x))
    })
}

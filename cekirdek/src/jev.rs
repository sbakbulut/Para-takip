//! Jev (System One) yerel cekirdegi: istatistik, softmax, tipli yerel cevap, metin normalizasyonu.
//!
//! Ag yok, senkron. Uzak Jev API'si ve arayuz JS tarafinda kalir; karar hesabi buradadir.

use serde_json::{Map, Value, json};

use crate::js::{self, sayi, string};

// ─── istatistik ───

/// Hata fonksiyonu (Abramowitz-Stegun 7.1.26).
pub fn err(x: f64) -> f64 {
    let s = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0
        - ((((1.061405429 * t - 1.453152027) * t + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * (-x * x).exp();
    s * y
}

pub fn norm_cdf(z: f64) -> f64 {
    0.5 * (1.0 + err(z / std::f64::consts::SQRT_2))
}

/// P(Z > z)
pub fn norm_sf(z: f64) -> f64 {
    1.0 - norm_cdf(z)
}

pub fn toplam(a: &[f64]) -> f64 {
    a.iter().fold(0.0, |s, x| s + x)
}

pub fn ortalama(a: &[f64]) -> f64 {
    if a.is_empty() {
        0.0
    } else {
        toplam(a) / a.len() as f64
    }
}

pub fn varyans(a: &[f64], m: Option<f64>) -> f64 {
    if a.len() < 2 {
        return 0.0;
    }
    let m = m.unwrap_or_else(|| ortalama(a));
    a.iter().fold(0.0, |s, x| s + (x - m) * (x - m)) / (a.len() - 1) as f64
}

pub fn std_sapma(a: &[f64]) -> f64 {
    varyans(a, None).sqrt()
}

pub fn medyan(a: &[f64]) -> f64 {
    if a.is_empty() {
        return 0.0;
    }
    let mut b = a.to_vec();
    b.sort_by(f64::total_cmp);
    let o = b.len() / 2;
    if b.len() % 2 == 1 {
        b[o]
    } else {
        (b[o - 1] + b[o]) / 2.0
    }
}

/// Medyan mutlak sapma.
pub fn mad(a: &[f64]) -> f64 {
    if a.is_empty() {
        return 0.0;
    }
    let m = medyan(a);
    medyan(&a.iter().map(|x| (x - m).abs()).collect::<Vec<_>>())
}

/// Degistirilmis z skoru; MAD = 0 ise ortalama mutlak sapma (Iglewicz & Hoaglin).
pub fn modified_z(degerler: &[f64], x: f64) -> f64 {
    if degerler.len() < 4 {
        return 0.0;
    }
    let (m, md) = (medyan(degerler), mad(degerler));
    if md > 1e-9 {
        return 0.6745 * (x - m) / md;
    }
    let ort_mad = degerler.iter().fold(0.0, |s, v| s + (v - m).abs()) / degerler.len() as f64;
    if ort_mad > 1e-9 {
        (x - m) / (1.253 * ort_mad)
    } else {
        0.0
    }
}

pub fn log_fact(n: f64) -> f64 {
    let mut s = 0.0;
    let mut i = 2.0;
    while i <= n {
        s += f64::ln(i);
        i += 1.0;
    }
    s
}

/// P(X >= k), X ~ Poisson(lambda).
pub fn poisson_tail_ge(k: f64, lambda: f64) -> f64 {
    if lambda.is_nan() || lambda <= 0.0 {
        return if k <= 0.0 { 1.0 } else { 0.0 };
    }
    let k = js::max(0.0, (k + 0.5).floor());
    if k <= 0.0 {
        return 1.0;
    }
    if lambda > 60.0 {
        let z = (k - 0.5 - lambda) / lambda.sqrt();
        return js::max(0.0, js::min(1.0, norm_sf(z)));
    }
    let (mut cum, mut lf) = (0.0, 0.0);
    let mut i = 0.0;
    while i < k {
        if i > 0.0 {
            lf += f64::ln(i);
        }
        cum += (i * lambda.ln() - lambda - lf).exp();
        i += 1.0;
    }
    js::max(0.0, js::min(1.0, 1.0 - cum))
}

/// Wilson ust siniri (`z` varsayilan 1.645).
pub fn wilson_upper(k: f64, n: f64, z: Option<f64>) -> f64 {
    if n <= 0.0 {
        return 1.0;
    }
    let z = z.unwrap_or(1.645);
    let (p, z2) = (k / n, z * z);
    (p + z2 / (2.0 * n) + z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt()) / (1.0 + z2 / n)
}

/// Welch t testi; yetersiz veri -> `None`.
pub fn welch(a: &[f64], b: &[f64]) -> Option<Value> {
    let (na, nb) = (a.len() as f64, b.len() as f64);
    if na < 2.0 || nb < 2.0 {
        return None;
    }
    let (ma, mb) = (ortalama(a), ortalama(b));
    let (va, vb) = (varyans(a, Some(ma)), varyans(b, Some(mb)));
    let se = (va / na + vb / nb).sqrt();
    if se.is_nan() || se <= 1e-9 {
        return None;
    }
    let t = (ma - mb) / se;
    let pay = (va / na + vb / nb).powi(2);
    let payda = (va / na).powi(2) / (na - 1.0) + (vb / nb).powi(2) / (nb - 1.0);
    if payda.is_nan() || payda <= 0.0 {
        return None;
    }
    let df = pay / payda;
    if !df.is_finite() || df <= 0.0 {
        return None;
    }
    let p = js::max(0.0, js::min(1.0, 2.0 * norm_sf(t.abs())));
    Some(json!({"t": sayi(t), "df": sayi(df), "p": sayi(p), "meanA": sayi(ma), "meanB": sayi(mb)}))
}

// ─── tipli cevaplar ───

/// `null`/`undefined`/`""` -> `None`; aksi halde [0, 1]'e kirpilir.
pub fn clamp01(v: Option<&Value>) -> Option<f64> {
    if js::bos_mu(v) || v == Some(&Value::String(String::new())) {
        return None;
    }
    let n = js::sayi_mi(v).unwrap_or_else(|| js::parse_float(&string(v)));
    n.is_finite().then(|| js::max(0.0, js::min(1.0, n)))
}

pub const PROB_EPS: f64 = 1e-6;

/// KATI olasilik: aralik disi (toleransli) -> `None`.
pub fn prob01(v: Option<&Value>) -> Option<f64> {
    let ham = if js::bos_mu(v) || v == Some(&Value::String(String::new())) {
        return None;
    } else {
        js::sayi_mi(v).unwrap_or_else(|| js::parse_float(&string(v)))
    };
    if !ham.is_finite() || !(-PROB_EPS..=1.0 + PROB_EPS).contains(&ham) {
        return None;
    }
    Some(js::max(0.0, js::min(1.0, ham)))
}

/// Logitleri olasiliga cevirir; guven = top - 0.5 * ikinci.
pub fn softmax(logits: Option<&Value>) -> Value {
    let bos = json!({"probabilities": {}, "best": "", "top": 0, "second": 0, "confidence": 0, "abstain": true});
    let anahtarlar = js::anahtarlar(logits);
    let m = js::sozluk(logits);
    let deger = |k: &str| -> Option<f64> {
        m.and_then(|m| js::sayi_mi(m.get(k)))
            .filter(|x| x.is_finite())
    };
    let sonlu: Vec<&String> = anahtarlar.iter().filter(|k| deger(k).is_some()).collect();
    if sonlu.is_empty() {
        return bos;
    }
    let en = sonlu
        .iter()
        .map(|k| deger(k).expect("sonlu"))
        .fold(f64::NEG_INFINITY, f64::max);
    let mut exps: Map<String, Value> = Map::new();
    let mut top_ = 0.0;
    for k in &sonlu {
        let e = (deger(k).expect("sonlu") - en).exp();
        exps.insert((*k).clone(), json!(e));
        top_ += e;
    }
    let mut olas = Map::new();
    let (mut best, mut top, mut second) = (String::new(), 0.0f64, 0.0f64);
    for k in &anahtarlar {
        let p = exps
            .get(k)
            .and_then(Value::as_f64)
            .map_or(0.0, |e| e / top_);
        olas.insert(k.clone(), sayi(p));
        if p > top {
            second = top;
            top = p;
            best = k.clone();
        } else if p > second {
            second = p;
        }
    }
    json!({
        "probabilities": js::js_sirali(olas), "best": best, "top": sayi(top), "second": sayi(second),
        "confidence": sayi(js::max(0.0, js::min(1.0, top - 0.5 * second))), "abstain": false,
    })
}

const SORU_TIPLERI: [&str; 3] = ["choice", "score", "noul"];

fn oz<'a>(v: Option<&'a Value>, ad: &str) -> Option<&'a Value> {
    js::sozluk(v).and_then(|m| m.get(ad))
}

/// Skorlayici ham ciktisini TIPLI cevaba cevirir; gecersiz soru -> `null`.
pub fn local_answer(q: Option<&Value>, raw: Option<&Value>) -> Value {
    let tip = match oz(q, "type") {
        Some(Value::String(t)) if SORU_TIPLERI.contains(&t.as_str()) => t.clone(),
        _ => return Value::Null,
    };
    let cekimser = js::bos_mu(raw);
    let raw_logit = |anahtar: &str| -> Value {
        if cekimser {
            return Value::Null;
        }
        match js::sayi_mi(oz(oz(raw, "logits"), anahtar)) {
            Some(x) => sayi(x),
            None => Value::Null,
        }
    };
    match tip.as_str() {
        "noul" => {
            let p = if cekimser {
                None
            } else {
                match js::sayi_mi(raw) {
                    Some(x) => clamp01(Some(&sayi(x))),
                    None => clamp01(oz(raw, "p")),
                }
            };
            let Some(p) = p else {
                return json!({"type": "noul", "noul": 0.5, "confidence": 0, "valid": true, "abstain": true});
            };
            let c = if cekimser {
                None
            } else {
                js::sayi_mi(oz(raw, "confidence"))
            };
            json!({"type": "noul", "noul": sayi(p), "confidence": sayi(c.unwrap_or(0.0)), "valid": true, "abstain": false})
        }
        "choice" => {
            let kriter = oz(q, "criteria").filter(|v| js::dogru(Some(v)));
            let secenekler = js::anahtarlar(kriter);
            if secenekler.is_empty() {
                return Value::Null;
            }
            let logits: Map<String, Value> = secenekler
                .iter()
                .map(|o| (o.clone(), raw_logit(o)))
                .collect();
            let sm = softmax(Some(&Value::Object(logits)));
            if sm["abstain"] == json!(true) {
                let u: Map<String, Value> = secenekler
                    .iter()
                    .map(|o| (o.clone(), sayi(1.0 / secenekler.len() as f64)))
                    .collect();
                return json!({"type": "choice", "choice": secenekler[0], "confidence": 0,
                              "probabilities": js::js_sirali(u), "valid": true, "abstain": true});
            }
            json!({"type": "choice", "choice": sm["best"], "confidence": sm["confidence"],
                   "probabilities": sm["probabilities"], "valid": true, "abstain": false})
        }
        _ => {
            let seviyeler: Vec<Value> = match oz(q, "criteria") {
                Some(Value::Array(a)) => a.clone(),
                _ => Vec::new(),
            };
            if seviyeler.is_empty() {
                return Value::Null;
            }
            let n = seviyeler.len();
            let legend: Map<String, Value> = seviyeler
                .iter()
                .enumerate()
                .map(|(i, lv)| (i.to_string(), json!(string(Some(lv)))))
                .collect();
            let logits: Map<String, Value> = (0..n)
                .map(|i| (i.to_string(), raw_logit(&i.to_string())))
                .collect();
            let sm = softmax(Some(&Value::Object(logits)));
            if sm["abstain"] == json!(true) {
                let u: Map<String, Value> = (0..n)
                    .map(|i| (i.to_string(), sayi(1.0 / n as f64)))
                    .collect();
                return json!({"type": "score", "score": (n - 1) / 2, "confidence": 0,
                              "legend": legend, "probabilities": u, "valid": true, "abstain": true});
            }
            let skor = crate::sayi::parse_int(sm.get("best"));
            let skor = if skor.is_nan() || skor == 0.0 {
                0.0
            } else {
                skor
            };
            json!({"type": "score", "score": sayi(skor), "confidence": sm["confidence"], "legend": legend,
                   "probabilities": sm["probabilities"], "valid": true, "abstain": false})
        }
    }
}

// ─── metin ───

/// Turkce'ye duyarli normalizasyon (NFD + isaret atma + tr kucuk harf + `[^a-z0-9]` -> bosluk).
pub fn norm(s: Option<&Value>) -> String {
    let t = if js::bos_mu(s) {
        String::new()
    } else {
        string(s)
    };
    // NFD + U+0300-036F atma: yalniz ASCII harf/rakama ayrisan karakterler onemli (tablo).
    let mut ayrik = String::new();
    for c in t.chars() {
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        match crate::nfd_tablo::NFD.binary_search_by(|(k, _)| k.cmp(&c)) {
            Ok(i) => ayrik.push_str(crate::nfd_tablo::NFD[i].1),
            Err(_) => ayrik.push(c),
        }
    }
    let t = ayrik;
    let mut o = String::new();
    let mut bosluk = false;
    for c in t.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'ı' | 'İ' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ü' => 'u',
            'ö' => 'o',
            'ç' => 'c',
            d => d,
        };
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            o.push(c);
            bosluk = false;
        } else if !bosluk {
            o.push(' ');
            bosluk = true;
        }
    }
    o.trim_matches(' ').to_string()
}

const STOP: [&str; 34] = [
    "ve", "ile", "bir", "bu", "icin", "aldik", "aldim", "aldi", "alindi", "yaptim", "yaptik",
    "gittim", "geldi", "olan", "daha", "cok", "az", "tl", "try", "lira", "tane", "adet", "kadar",
    "sonra", "yeni", "ilk", "bugun", "the", "for", "and", "with", "from", "", "",
];

/// Anlamli kelimeler (>= 3 harf, durak kelime degil).
pub fn tokens(s: Option<&Value>) -> Vec<String> {
    let n = norm(s);
    if n.is_empty() {
        return Vec::new();
    }
    n.split(' ')
        .filter(|t| t.len() >= 3 && !STOP.contains(t))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn istatistik() {
        assert!((norm_cdf(0.0) - 0.5).abs() < 1e-9);
        assert!((norm_sf(1.96) - 0.025).abs() < 1e-3);
        assert_eq!(medyan(&[3.0, 1.0, 2.0, 10.0]), 2.5);
        assert_eq!(mad(&[1.0, 1.0, 2.0, 2.0, 4.0, 6.0, 9.0]), 1.0);
        assert_eq!(modified_z(&[5.0, 5.0, 5.0], 100.0), 0.0);
        assert!(modified_z(&[5.0, 5.0, 5.0, 5.0, 6.0], 100.0) > 3.5);
        assert!((poisson_tail_ge(0.0, 2.0) - 1.0).abs() < 1e-12);
        assert!(poisson_tail_ge(10.0, 1.0) < 1e-6);
        assert!(wilson_upper(0.0, 10.0, None) > 0.0);
        assert!(welch(&[1.0], &[2.0, 3.0]).is_none());
        let w = welch(&[1.0, 2.0, 3.0, 4.0], &[10.0, 11.0, 12.0, 13.0]).unwrap();
        assert!(w["p"].as_f64().unwrap() < 0.01);
    }

    #[test]
    fn softmax_ve_cevap() {
        let s = softmax(Some(&json!({"a": 2.0, "b": 0.0, "c": null})));
        assert_eq!(s["best"], json!("a"));
        assert_eq!(s["probabilities"]["c"], json!(0));
        let q = json!({"type": "choice", "criteria": {"a": "A", "b": "B"}});
        assert_eq!(local_answer(Some(&q), None)["abstain"], json!(true));
        let r = local_answer(Some(&q), Some(&json!({"logits": {"a": 0, "b": 3}})));
        assert_eq!(r["choice"], json!("b"));
        let q = json!({"type": "score", "criteria": ["Yok", "Az", "Orta", "Cok"]});
        assert_eq!(local_answer(Some(&q), None)["score"], json!(1));
        let q = json!({"type": "noul"});
        assert_eq!(local_answer(Some(&q), Some(&json!(1.7)))["noul"], json!(1));
        assert_eq!(local_answer(Some(&json!({"type": "x"})), None), Value::Null);
    }

    #[test]
    fn metin() {
        assert_eq!(
            norm(Some(&json!("İSTANBUL Kart'ı ÇOK güzel!"))),
            "istanbul kart i cok guzel"
        );
        assert_eq!(
            tokens(Some(&json!("Migros'tan süt ve ekmek aldık, 120 TL"))),
            ["migros", "tan", "sut", "ekmek", "120"]
        );
        assert_eq!(tokens(Some(&json!("odeme"))), ["odeme"]);
    }
}

//! Arayuz gorunumu (Rust): sekmelerin HTML agaci burada uretilir, React yalniz cizer.
//!
//! Cikis bicimi (JSON "sanal agac"):
//! - Oge: `["etiket", {ozellikler}, cocuk...]`
//! - Metin: JSON metni / sayisi; `null` cizilmez.
//! - Ozel nesneler (JS'te `pkGorunum` cozer):
//!   - `{"$t": "anahtar"}`  -> `t(anahtar)` (ceviri tablosu JS'te)
//!   - `{"$f": sayi}`       -> `f(sayi)` (para bicimi `Intl`, JS'te)
//!   - `{"$k": [parca...]}` -> parcalarin birlestirilmis metni
//!   - `{"$l": [oge...]}`   -> anahtarli liste (React `key`)
//!   - `{"$s": "ad", "a": [..]}` -> JS'te kalan alt gorunum (yuva)
//!   - `{"$h": "ad", "a": [..], "e": 1, "v": 1}` -> olay isleyicisi (`H[ad](...a, deger?, olay?)`)
//!   - `{"$r": "ad"}`       -> React `ref`
//!   - `{"$x": sayi, "d": n}` -> `sayi.toFixed(n)`
//!   - `{"$y": sayi, "o": {..}}` -> `sayi.toLocaleString(t("locale"), o)`
//!
//! Durum (React `useState`) ve yan etkiler JS'te kalir; gorunum ve turetilmis veriler Rust'ta.

use crate::js;
use serde_json::{Map, Value, json};

pub mod ai;
pub mod ayarlar;
pub mod borc;
pub mod butce;
pub mod harcama;
pub mod jev;
pub mod kabuk;
pub mod ozet;

/// Oge kurucu.
pub fn e(etiket: &str, ozellik: Value, cocuklar: Vec<Value>) -> Value {
    let mut v = vec![json!(etiket), ozellik];
    v.extend(cocuklar);
    Value::Array(v)
}

/// Sabit JSON metni (stil vb.). `json!` makrosu her alan icin kod uretir; metin tablosu WASM'i kucultur.
/// Metinler derleme zamaninda yazilmistir; gecersizse `null` doner (birim testi hepsini dener).
pub fn sj(metin: &str) -> Value {
    serde_json::from_str(metin).unwrap_or(Value::Null)
}

/// Sablonlu sabit JSON: `"¤N"` metin degerleri `a[N]` ile degistirilir.
pub fn sjv(metin: &str, mut a: Vec<Value>) -> Value {
    fn dolas(v: &mut Value, a: &mut [Value]) {
        match v {
            Value::String(s) => {
                if let Some(n) = s.strip_prefix('¤').and_then(|x| x.parse::<usize>().ok())
                    && let Some(y) = a.get_mut(n)
                {
                    *v = std::mem::take(y);
                }
            }
            Value::Array(l) => l.iter_mut().for_each(|x| dolas(x, a)),
            Value::Object(o) => o.values_mut().for_each(|x| dolas(x, a)),
            _ => {}
        }
    }
    let mut v = sj(metin);
    dolas(&mut v, &mut a);
    v
}

/// Ceviri.
pub fn t(k: &str) -> Value {
    json!({"$t": k})
}

/// Para bicimi.
pub fn para(n: &Value) -> Value {
    json!({"$f": n})
}

/// Metin birlestirme.
pub fn k(parcalar: Vec<Value>) -> Value {
    json!({"$k": parcalar})
}

/// Anahtarli liste.
pub fn liste(ogeler: Vec<Value>) -> Value {
    json!({"$l": ogeler})
}

/// JS yuvasi.
pub fn yuva(ad: &str, a: Vec<Value>) -> Value {
    json!({"$s": ad, "a": a})
}

/// Olay isleyicisi (argumanli).
pub fn h(ad: &str, a: Vec<Value>) -> Value {
    json!({"$h": ad, "a": a})
}

/// Olay isleyicisi: `e.target.value` eklenir.
pub fn hv(ad: &str) -> Value {
    json!({"$h": ad, "a": [], "v": 1})
}

/// Olay isleyicisi: olay nesnesi eklenir.
pub fn he(ad: &str, a: Vec<Value>) -> Value {
    json!({"$h": ad, "a": a, "e": 1})
}

/// Enter ile gonder: `submitOnEnter(e, H[ad](...a))`.
pub fn enter(ad: &str, a: Vec<Value>) -> Value {
    let mut v = vec![json!(ad)];
    v.extend(a);
    he("enter", v)
}

/// Kosullu cocuk (`kosul && oge`).
pub fn eger(kosul: bool, f: impl FnOnce() -> Value) -> Value {
    if kosul { f() } else { Value::Null }
}

/// Model okuyucu.
#[derive(Clone, Copy)]
pub struct M<'a>(pub &'a Value);

impl<'a> M<'a> {
    pub fn v(&self, a: &str) -> &'a Value {
        static BOS: Value = Value::Null;
        self.0.get(a).unwrap_or(&BOS)
    }
    pub fn m(&self, a: &str) -> M<'a> {
        M(self.v(a))
    }
    pub fn s(&self, a: &str) -> &'a str {
        self.v(a).as_str().unwrap_or("")
    }
    pub fn n(&self, a: &str) -> f64 {
        js::number(Some(self.v(a)))
    }
    pub fn b(&self, a: &str) -> bool {
        js::dogru(Some(self.v(a)))
    }
    pub fn d(&self, a: &str) -> &'a [Value] {
        self.v(a).as_array().map_or(&[], Vec::as_slice)
    }
    pub fn dm(&self, a: &str) -> Vec<M<'a>> {
        self.d(a).iter().map(M).collect()
    }
}

/// Stil nesnesi birlestirme (`Object.assign`).
pub fn birlestir(mut a: Value, b: &Value) -> Value {
    if let (Some(x), Some(y)) = (a.as_object_mut(), b.as_object()) {
        for (k, v) in y {
            x.insert(k.clone(), v.clone());
        }
    }
    a
}

/// Bos ozellik nesnesi.
pub fn bos() -> Value {
    Value::Object(Map::new())
}

/// JS `String(n).padStart(2, "0")`.
pub fn iki(n: f64) -> String {
    let s = js::sayi_metni(n);
    if s.chars().count() < 2 {
        format!("0{s}")
    } else {
        s
    }
}

/// Ada gore gorunum.
pub fn ciz(ad: &str, model: Option<&Value>) -> Result<Value, String> {
    let bos = Value::Null;
    let m = M(model.unwrap_or(&bos));
    match ad {
        "harcama" => Ok(harcama::sekme(m)),
        "tekrarlayan" => Ok(harcama::tekrarlayan(m)),
        "borc" => Ok(borc::sekme(m)),
        "butce" => Ok(butce::sekme(m)),
        "ozet" => Ok(ozet::sekme(m)),
        "kabuk" => Ok(kabuk::kabuk(m)),
        "aiSor" => Ok(ai::sor(m)),
        "aiOn" => Ok(ai::on(m)),
        "ayarlar" => Ok(ayarlar::panel(m)),
        "jevKapi" => Ok(jev::kapi(m)),
        "jevOneri" => Ok(jev::oneri(m)),
        "jevAnomali" => Ok(jev::anomali(m)),
        _ => Err(format!("tanimsiz gorunum: {ad}")),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    /// Kaynaktaki her `r##"..."##` JSON sablonu gecerli olmali (`sj` hata yerine `null` doner).
    #[test]
    fn tum_sablonlar_gecerli() {
        let kaynak = [
            include_str!("gorunum/harcama.rs"),
            include_str!("gorunum/borc.rs"),
            include_str!("gorunum/butce.rs"),
            include_str!("gorunum/ozet.rs"),
            include_str!("gorunum/kabuk.rs"),
            include_str!("gorunum/ai.rs"),
            include_str!("gorunum/jev.rs"),
            include_str!("gorunum/ayarlar.rs"),
        ]
        .concat();
        let mut n = 0;
        for parca in kaynak.split("r##\"").skip(1) {
            let metin = parca.split("\"##").next().unwrap_or("");
            assert!(
                serde_json::from_str::<Value>(metin).is_ok(),
                "gecersiz sablon: {metin}"
            );
            n += 1;
        }
        assert!(n > 100, "sablon sayisi: {n}");
    }

    #[test]
    fn sablon_yer_tutucu() {
        let v = sjv(
            r##"{"a":"¤0","b":["¤1",2],"c":"¤9"}"##,
            vec![json!(5), json!("x")],
        );
        assert_eq!(v, json!({"a":5,"b":["x",2],"c":"¤9"}));
    }
}

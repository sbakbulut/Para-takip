//! Jev mantik katmani: tipli cevap dogrulama, tutar/not ayristirma, kategori logitleri,
//! risk kapisi, anomali taramasi. ESKI JS (v12.9) ile birebir ayni sonuclari uretir
//! (bkz. tests/eski-jev-mantik.js ve tests/test-cekirdek.js).
//!
//! JS tarafinda kalanlar: `Date.now()` / `Date.parse` / `tdy()` (sarmalayici arguman olarak
//! verir), `JEV_CONFIG` esikleri (arguman), skorlayici kaydi (`jevRegisterScorer`) ve
//! uzak (ag) katman. `fmt` (Intl) kullanan `jevAnomalyText` JS'te kalir.

use crate::jev;
use crate::js::{self, sayi, string};
use crate::sayi as tarih;
use serde_json::{Map, Value, json};
use std::cmp::Ordering;

type Sonuc = Result<Value, String>;
/// Gunluk seri: (degerler, gun anahtarlari, islem adetleri).
type Seri = (Vec<f64>, Vec<String>, Vec<usize>);

static BOS: Value = Value::String(String::new());

// ─── JS deger yardimcilari ───

/// `v[anahtar]` (duz nesne ya da dizi indeksi). Diger tipler -> `undefined`.
fn oz<'a>(v: Option<&'a Value>, anahtar: &str) -> Option<&'a Value> {
    match v? {
        Value::Array(a) => {
            let i: usize = anahtar.parse().ok()?;
            (i.to_string() == anahtar).then(|| a.get(i))?
        }
        x => js::sozluk(Some(x))?.get(anahtar),
    }
    .filter(|x| !js::tanimsiz_mi(x))
}

/// JS ozellik anahtari: `String(x)`.
fn anahtar(v: Option<&Value>) -> String {
    string(v.filter(|x| !js::tanimsiz_mi(x)))
}

/// `a || b` (deger dondurur).
fn veya<'a>(a: Option<&'a Value>, b: Option<&'a Value>) -> Option<&'a Value> {
    if js::dogru(a) { a } else { b }
}

/// `undefined` korunarak JSON'a.
fn ham(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or_else(js::tanimsiz)
}

/// JS `===` (nesneler icin kimlik bilinmez -> `false`).
fn kati_esit(a: Option<&Value>, b: Option<&Value>) -> bool {
    let tanimsiz = |v: Option<&Value>| v.is_none_or(js::tanimsiz_mi);
    if tanimsiz(a) || tanimsiz(b) {
        return tanimsiz(a) && tanimsiz(b);
    }
    if let (Some(x), Some(y)) = (js::sayi_mi(a), js::sayi_mi(b)) {
        return x == y;
    }
    match (a, b) {
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        _ => false,
    }
}

/// `s_textSafe(v)`: `null`/`undefined` -> `""`, aksi halde `String(v)`.
fn metin_guvenli(v: Option<&Value>) -> String {
    if js::bos_mu(v) {
        String::new()
    } else {
        string(v)
    }
}

/// JS `Math.round`.
pub fn yuvarla(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let r = x.floor();
    if x - r >= 0.5 { r + 1.0 } else { r }
}

fn yuvarla_n(x: f64, carpan: f64) -> f64 {
    yuvarla(x * carpan) / carpan
}

/// `(+x || 0)`.
fn sayi_ya_da_sifir(v: Option<&Value>) -> f64 {
    let n = js::number(v);
    if n.is_nan() || n == 0.0 { 0.0 } else { n }
}

/// Dizi elemanlari; dizi degilse `Err` (JS `forEach` istisnasi). `undefined`/`null` -> bos.
fn dizi_ya_da_bos<'a>(v: Option<&'a Value>, ad: &str) -> Result<&'a [Value], String> {
    match v {
        _ if !js::dogru(v) => Ok(&[]),
        Some(Value::Array(a)) => Ok(a),
        _ => Err(format!("{ad}.forEach is not a function")),
    }
}

/// Nesne alani okuma; `null`/`undefined` uzerinde JS TypeError.
fn alan<'a>(v: Option<&'a Value>, ad: &str) -> Result<Option<&'a Value>, String> {
    if js::bos_mu(v) {
        return Err(format!("Cannot read properties of null (reading '{ad}')"));
    }
    Ok(oz(v, ad))
}

/// Kararli siralama (V8 TimSort, tutarli karsilastiricida ayni sonuc). NaN = esit.
fn sirala<T>(v: &mut [T], f: impl Fn(&T, &T) -> f64) {
    v.sort_by(|a, b| {
        let d = f(a, b);
        if d < 0.0 {
            Ordering::Less
        } else if d > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
}

// ─── UTF-16 metin yardimcilari (JS RegExp anlami, u bayragi yok) ───

fn bosluk16(u: u16) -> bool {
    matches!(
        u,
        0x9..=0xd
            | 0x20
            | 0xa0
            | 0x1680
            | 0x2000..=0x200a
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x3000
            | 0xfeff
    )
}

fn kelime16(u: Option<&u16>) -> bool {
    u.is_some_and(|&u| u < 128 && ((u as u8).is_ascii_alphanumeric() || u == b'_' as u16))
}

/// `\b` (ASCII kelime siniri).
fn sinir(s: &[u16], i: usize) -> bool {
    let once = i.checked_sub(1).and_then(|j| s.get(j));
    kelime16(once) != kelime16(s.get(i))
}

/// `i` bayragi (u yok): yalniz ASCII harfler buyuk/kucuk esit.
fn ascii_esit(s: &[u16], i: usize, kelime: &str) -> bool {
    let k = kelime.as_bytes();
    i + k.len() <= s.len()
        && s[i..i + k.len()]
            .iter()
            .zip(k)
            .all(|(&u, &b)| u < 128 && (u as u8).to_ascii_lowercase() == b)
}

const TL: u16 = 0x20ba;

fn bosluk_atla(s: &[u16], mut i: usize) -> usize {
    while i < s.len() && bosluk16(s[i]) {
        i += 1;
    }
    i
}

/// `/(?:tl|try|lira|₺)/i.test(s)`.
fn para_birimi_var(s: &[u16]) -> bool {
    (0..s.len()).any(|i| s[i] == TL || ["tl", "try", "lira"].iter().any(|k| ascii_esit(s, i, k)))
}

/// Genel `replace(/.../g, yeni)`: `eslestir(s, i)` -> eslesme sonu.
fn hepsini_degistir(
    s: &[u16],
    yeni: &[u16],
    eslestir: impl Fn(&[u16], usize) -> Option<usize>,
) -> Vec<u16> {
    let mut o = Vec::with_capacity(s.len());
    let mut i = 0;
    while i <= s.len() {
        match eslestir(s, i) {
            Some(son) if son > i => {
                o.extend_from_slice(yeni);
                i = son;
            }
            Some(_) => {
                o.extend_from_slice(yeni);
                if i < s.len() {
                    o.push(s[i]);
                }
                i += 1;
            }
            None => {
                if i < s.len() {
                    o.push(s[i]);
                }
                i += 1;
            }
        }
    }
    o
}

fn u16_metin(s: &[u16]) -> String {
    String::from_utf16_lossy(s)
}

// ─── tipli cevap dogrulama ───

/// `JEV_QUESTION_TYPES[tip]` (Object.prototype adlari da "dogru" doner).
fn soru_tipi_mi(tip: &str) -> bool {
    matches!(
        tip,
        "choice"
            | "score"
            | "noul"
            | "constructor"
            | "toString"
            | "toLocaleString"
            | "valueOf"
            | "hasOwnProperty"
            | "isPrototypeOf"
            | "propertyIsEnumerable"
            | "__proto__"
            | "__defineGetter__"
            | "__defineSetter__"
            | "__lookupGetter__"
            | "__lookupSetter__"
    )
}

fn secenek_sayi(x: Option<f64>) -> Value {
    x.map_or(Value::Null, sayi)
}

/// `jevNormalizeAnswers(raw, asked)`.
pub fn normalize_answers(raw: Option<&Value>, asked: Option<&Value>) -> Value {
    let cevaplar = match oz(raw, "answers") {
        c @ Some(_) if js::nesne_mi(raw) && js::nesne_mi(c) => c,
        _ => None,
    };
    let sorular = veya(asked, None);
    let mut out = Map::new();
    let mut invalid = Vec::new();
    let mut gecersiz = |k: &str, neden: &str| invalid.push(json!({"q": k, "reason": neden}));
    for k in js::anahtarlar(sorular) {
        let q = veya(oz(sorular, &k), None);
        let a = oz(cevaplar, &k);
        if !js::dogru(a) || !js::nesne_mi(a) {
            gecersiz(&k, "missing");
            continue;
        }
        let tip = anahtar(veya(veya(oz(a, "type"), oz(q, "type")), Some(&BOS)));
        if !soru_tipi_mi(&tip) {
            gecersiz(&k, "unknown_type");
            continue;
        }
        let olas_kaynak = veya(oz(a, "probabilities"), None);
        if tip == "choice" {
            let secenekler = js::anahtarlar(veya(oz(q, "criteria"), None));
            let secim = anahtar(veya(oz(a, "choice"), Some(&BOS)));
            if secenekler.is_empty() || !secenekler.contains(&secim) {
                gecersiz(&k, "choice_out_of_set");
                continue;
            }
            let mut olas = Map::new();
            let (mut kotu, mut top) = (false, 0.0);
            for o in &secenekler {
                match jev::prob01(oz(olas_kaynak, o)) {
                    Some(p) => {
                        olas.insert(o.clone(), json!(p));
                        top += p;
                    }
                    None => kotu = true,
                }
            }
            if kotu {
                gecersiz(&k, "bad_probabilities");
                continue;
            }
            if top <= 0.0 {
                gecersiz(&k, "zero_probabilities");
                continue;
            }
            let mut olas: Map<String, Value> = olas
                .into_iter()
                .map(|(o, p)| {
                    let p = p.as_f64().unwrap_or(0.0);
                    (
                        o,
                        if (top - 1.0f64).abs() > 0.02 {
                            p / top
                        } else {
                            p
                        },
                    )
                })
                .map(|(o, p)| (o, sayi(p)))
                .collect();
            olas = js::js_sirali(olas);
            let guven = jev::clamp01(oz(a, "confidence"))
                .map(sayi)
                .unwrap_or_else(|| olas.get(&secim).cloned().unwrap_or_else(js::tanimsiz));
            out.insert(
                k.clone(),
                json!({"type": "choice", "choice": secim, "confidence": guven,
                       "probabilities": olas, "valid": true, "abstain": false}),
            );
            continue;
        }
        if tip == "score" {
            let seviyeler: &[Value] = match oz(q, "criteria") {
                Some(Value::Array(s)) => s,
                _ => &[],
            };
            if seviyeler.is_empty() {
                gecersiz(&k, "no_levels");
                continue;
            }
            let sc_ham = oz(a, "score");
            let sc = js::sayi_mi(sc_ham).unwrap_or_else(|| js::parse_float(&string(sc_ham)));
            if !sc.is_finite() || sc < 0.0 || sc > (seviyeler.len() - 1) as f64 {
                gecersiz(&k, "score_out_of_range");
                continue;
            }
            let mut olas = Vec::new();
            let mut legend = Map::new();
            let (mut kotu, mut top) = (false, 0.0);
            for (i, lv) in seviyeler.iter().enumerate() {
                match jev::prob01(oz(olas_kaynak, &i.to_string())) {
                    Some(p) => {
                        olas.push(p);
                        top += p;
                        legend.insert(i.to_string(), json!(string(Some(lv))));
                    }
                    None => kotu = true,
                }
            }
            if kotu {
                gecersiz(&k, "bad_probabilities");
                continue;
            }
            if top > 0.0 && (top - 1.0f64).abs() > 0.02 {
                olas.iter_mut().for_each(|p| *p /= top);
            }
            let olas: Map<String, Value> = olas
                .iter()
                .enumerate()
                .map(|(i, p)| (i.to_string(), sayi(*p)))
                .collect();
            let guven = jev::clamp01(oz(a, "confidence")).unwrap_or(0.0);
            out.insert(
                k.clone(),
                json!({"type": "score", "score": sayi(yuvarla(sc)), "confidence": sayi(guven),
                       "legend": legend, "probabilities": olas, "valid": true, "abstain": false}),
            );
            continue;
        }
        let Some(p) = jev::prob01(oz(a, "noul")) else {
            gecersiz(&k, "bad_noul");
            continue;
        };
        out.insert(
            k.clone(),
            json!({"type": "noul", "noul": sayi(p), "confidence": secenek_sayi(jev::clamp01(oz(a, "confidence"))),
                   "valid": true, "abstain": false}),
        );
    }
    json!({"answers": js::js_sirali(out), "invalid": invalid})
}

/// `jevParseLoose(metin)` — sarmalayici nesneleri dogrudan dondurur, digerlerini `String`e cevirir.
pub fn parse_loose(metin: &str) -> Value {
    if metin.is_empty() {
        return Value::Null;
    }
    let mut s = metin.strip_prefix('\u{feff}').unwrap_or(metin);
    s = js::kirp(s);
    if let Some(r) = s.strip_prefix("```") {
        s = match r.get(..4) {
            Some(j) if j.eq_ignore_ascii_case("json") => &r[4..],
            _ => r,
        };
    }
    s = js::kirp(s.strip_suffix("```").unwrap_or(s));
    if !s.starts_with('{')
        && let (Some(i), Some(j)) = (s.find('{'), s.rfind('}'))
        && j > i
    {
        s = &s[i..=j];
    }
    serde_json::from_str(s).unwrap_or(Value::Null)
}

// ─── tutar ve not ───

/// `jevExtractAmount(metin)`.
pub fn extract_amount(metin: Option<&Value>) -> Value {
    let s: Vec<u16> = metin_guvenli(metin).encode_utf16().collect();
    let rakam = |u: u16| (b'0' as u16..=b'9' as u16).contains(&u);
    let (mut son, mut i) = (Value::Null, 0);
    while i < s.len() {
        if !rakam(s[i]) {
            i += 1;
            continue;
        }
        let bas = i;
        let mut bit = i + 1;
        while bit < s.len() && (rakam(s[bit]) || s[bit] == b'.' as u16 || s[bit] == b',' as u16) {
            bit += 1;
        }
        i = bit;
        let mut r = bit;
        while r > bas && (s[r - 1] == b'.' as u16 || s[r - 1] == b',' as u16) {
            r -= 1;
        }
        let raw: String = u16_metin(&s[bas..r]);
        let v = tarih::parse_num(Some(&json!(raw)));
        if !v.is_finite() || v <= 0.0 {
            continue;
        }
        let sonra = &s[bit..(bit + 12).min(s.len())];
        let once = &s[bas.saturating_sub(2)..bas];
        let k = bosluk_atla(sonra, 0);
        if ["adet", "tane", "kisi", "gun", "ay"]
            .iter()
            .any(|w| ascii_esit(sonra, k, w) && sinir(sonra, k + w.len()))
        {
            continue;
        }
        if tarih_gibi(raw.as_bytes()) {
            continue;
        }
        let cur = para_birimi_var(sonra) || para_birimi_var(once);
        let aday = json!({"value": sayi(v), "index": bas, "raw": raw, "currency": cur});
        if cur {
            return aday;
        }
        son = aday;
    }
    son
}

/// `/^\d{1,2}[./]\d{1,2}[./]\d{2,4}/` (ham tutar yalniz rakam . , icerir).
fn tarih_gibi(b: &[u8]) -> bool {
    let rakamlar = |i: usize| b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    let parca = |i: usize| -> Option<usize> {
        let n = rakamlar(i);
        ((1..=2).contains(&n) && b.get(i + n) == Some(&b'.')).then_some(i + n + 1)
    };
    parca(0).and_then(parca).is_some_and(|i| rakamlar(i) >= 2)
}

/// `jevCleanNote(metin, amountInfo)`.
pub fn clean_note(metin: Option<&Value>, bilgi: Option<&Value>) -> String {
    let mut s: Vec<u16> = metin_guvenli(metin).encode_utf16().collect();
    if js::dogru(bilgi) {
        let raw = oz(bilgi, "raw");
        let igne: Vec<u16> = anahtar(raw).encode_utf16().collect();
        if let Some(i) = bul16(&s, &igne) {
            let uzun = match raw {
                Some(Value::String(r)) => Some(js::uzunluk(r)),
                Some(Value::Array(a)) => Some(a.len()),
                _ => None,
            };
            let kalan = match uzun {
                Some(n) => s.get(i + n..).unwrap_or(&[]).to_vec(),
                None => s.clone(),
            };
            let mut y = s[..i].to_vec();
            y.push(b' ' as u16);
            y.extend(kalan);
            s = y;
        }
    }
    let bir = [b' ' as u16];
    // /(?:^|\s)[₺]?\s*(?:tl|try|lira)\b/gi
    s = hepsini_degistir(&s, &bir, |s, i| {
        let kelime = |q: usize| {
            let q = bosluk_atla(s, q);
            ["tl", "try", "lira"]
                .iter()
                .find(|w| ascii_esit(s, q, w) && sinir(s, q + w.len()))
                .map(|w| q + w.len())
        };
        let kalan = |q: usize| {
            (s.get(q) == Some(&TL))
                .then(|| kelime(q + 1))
                .flatten()
                .or_else(|| kelime(q))
        };
        (i == 0).then(|| kalan(0)).flatten().or_else(|| {
            (i < s.len() && bosluk16(s[i]))
                .then(|| kalan(i + 1))
                .flatten()
        })
    });
    // /\s*[₺]\s*/g
    s = hepsini_degistir(&s, &bir, |s, i| {
        let q = bosluk_atla(s, i);
        (s.get(q) == Some(&TL)).then(|| bosluk_atla(s, q + 1))
    });
    // /\b(?:fiyat[ıi]?|tutar[ıi]?|toplam)\b/gi
    s = hepsini_degistir(&s, &bir, |s, i| {
        if !sinir(s, i) {
            return None;
        }
        let i_harfi = |u: Option<&u16>| matches!(u, Some(0x69 | 0x49 | 0x131));
        for w in ["fiyat", "tutar"] {
            if ascii_esit(s, i, w) {
                let e = i + w.len();
                if i_harfi(s.get(e)) && sinir(s, e + 1) {
                    return Some(e + 1);
                }
                if sinir(s, e) {
                    return Some(e);
                }
            }
        }
        (ascii_esit(s, i, "toplam") && sinir(s, i + 6)).then_some(i + 6)
    });
    // /^[\s,;:\-–—.]+|[\s,;:\-–—.]+$/g
    let kenar =
        |u: u16| bosluk16(u) || matches!(u, 0x2c | 0x3b | 0x3a | 0x2d | 0x2013 | 0x2014 | 0x2e);
    let bas = s.iter().take_while(|u| kenar(**u)).count();
    let son = s.len() - s[bas..].iter().rev().take_while(|u| kenar(**u)).count();
    s = s[bas..son].to_vec();
    // /\s{2,}/g
    s = hepsini_degistir(&s, &bir, |s, i| {
        let e = bosluk_atla(s, i);
        (e >= i + 2).then_some(e)
    });
    // /^[,;:\-–—]\s*/
    if s.first()
        .is_some_and(|u| matches!(u, 0x2c | 0x3b | 0x3a | 0x2d | 0x2013 | 0x2014))
    {
        let e = bosluk_atla(&s, 1);
        s.drain(..e);
    }
    js::kirp(&js::dilim(&u16_metin(&s), 200)).to_string()
}

fn bul16(s: &[u16], igne: &[u16]) -> Option<usize> {
    if igne.is_empty() {
        return Some(0);
    }
    s.windows(igne.len()).position(|w| w == igne)
}

// ─── kategori (Modul 2) ───

const JEV_LEX: [(&str, &str); 12] = [
    (
        "market",
        "*migros *a101 *bim *sok *carrefour *sokmarket *metro *macrocenter *getir market supermarket manav kasap sebze meyve ekmek sut yumurta peynir zeytin makarna pirinc yag deterjan temizlik kagit havlu bakliyat kola cips biskuvi kahvaltilik konserve dondurulmus salca un seker cay kahve",
    ),
    (
        "yemek",
        "*yemeksepeti *mcdonalds *burger *starbucks *dominos *pizza *kfc lokanta restoran kafe kahve cay corba doner kebap pide lahmacun tost simit borek tatl tatli pastane buf agiz yemek ogle aksam yemegi",
    ),
    (
        "ulasim",
        "*istanbulkart *ankarakart *shell *opet *petrol *bp *total benzin motorin mazot yakit otobus metro metrobus tramvay taksi uber bitaksi dolmus bilet otopark kopru otoyol hgs ogs servis ucus ucak tren",
    ),
    (
        "fatura",
        "*elektrik *dogalgaz *dogal *su *internet *turkcell *vodafone *turk *telekom fatura abonelik sayac endeks dogalgaz kwh kw elektrik su dogal gaz telefon fatura odeme aidat",
    ),
    (
        "kira",
        "*kira kiraya ev kiralik apart daire konut mulk emlak aidat site yonetim",
    ),
    (
        "abonelik",
        "*netflix *spotify *youtube *exxen *blutv *disney *amazon *apple *icloud *google *microsoft abonelik subscription uyelik aylik paket premium dergi gazete platform",
    ),
    (
        "saglik",
        "*eczane *hastane *klinik *optik *medikal eczane ilac recete doktor muayene dis saglik tahlil laboratuvar vitamin takviye maske termometre fizyoterapi psikolog",
    ),
    (
        "giyim",
        "*trendyol *hepsiburada *zara *lcw *koton *mavi *adidas *nike *boyner *defacto tisort gomlek pantolon ayakkabi ceket mont kazak corap camasir elbise etek kaban bot kiyafet giyim",
    ),
    (
        "eglence",
        "*sinema *cinemaximum *biletix *biletinial *steam *playstation *xbox *nintendo sinema konser tiyatro festival oyun oyunu playstation kutu oyunu muzik album bar alkol bira sarap raki gezi tatil muze lunapark eglence",
    ),
    (
        "krediodeme",
        "*kredi *bank *ziraat *garanti *isbank *akbank *yapikredi *vakif *halk *qnb *teb taksit kredi karti ekstre borclanma faiz anapara odeme aidat",
    ),
    (
        "nakitavans",
        "*avans *nakit nakit avans cekim atm limit komisyon gecikme",
    ),
    ("diger", "diger cesitli muhtelif belirsiz extra ekstra"),
];

/// Sozluk listesi: (normalize anahtar kelime, agirlik).
fn sozluk_listesi(kategori: &str) -> Option<Vec<(String, f64)>> {
    let (_, liste) = JEV_LEX.iter().find(|(k, _)| *k == kategori)?;
    Some(
        liste
            .split(' ')
            .filter(|p| !p.is_empty())
            .filter_map(|p| {
                let (guclu, ham) = match p.strip_prefix('*') {
                    Some(r) => (true, r),
                    None => (false, p),
                };
                let kw = jev::norm(Some(&json!(ham)));
                (!kw.is_empty()).then_some((kw, if guclu { 1.8 } else { 1.0 }))
            })
            .collect(),
    )
}

/// `jevHistoryStats(expenses, cats)`; `simdi` = `Date.now()`, `zamanlar[i]` = `Date.parse(e.date||"")`.
pub fn history_stats(
    harcamalar: Option<&Value>,
    kategoriler: Option<&Value>,
    simdi: f64,
    zamanlar: &[f64],
) -> Sonuc {
    let kesim = simdi - 90.0 * 24.0 * 60.0 * 60.0 * 1000.0;
    let kats = dizi_ya_da_bos(kategoriler, "cats")?;
    let mut pay: Map<String, Value> = Map::new();
    let mut paylar: Map<String, Value> = Map::new();
    for c in kats {
        let id = anahtar(alan(Some(c), "id")?);
        paylar.insert(id.clone(), json!(0.0));
        pay.insert(id, json!(0));
    }
    let mut ciftler: Map<String, Value> = Map::new();
    let mut top = 0.0;
    for (i, e) in dizi_ya_da_bos(harcamalar, "expenses")?.iter().enumerate() {
        let kat = oz(Some(e), "category");
        if !js::dogru(Some(e)) || !js::dogru(kat) {
            continue;
        }
        let kat = anahtar(kat);
        if !paylar.contains_key(&kat) {
            continue;
        }
        let ts = zamanlar.get(i).copied().unwrap_or(f64::NAN);
        if !ts.is_nan() && ts < kesim {
            continue;
        }
        let tutar = sayi_ya_da_sifir(oz(Some(e), "amount"));
        let eski = paylar[&kat].as_f64().unwrap_or(0.0);
        paylar.insert(kat.clone(), json!(eski + tutar));
        top += tutar;
        let not = veya(oz(Some(e), "note"), Some(&BOS));
        for tk in jev::tokens(not) {
            if tk == "constructor" {
                continue; // JS: Object.prototype.constructor zaten "dogru" (yeni nesne kurulmaz)
            }
            let m = ciftler
                .entry(tk)
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .expect("nesne");
            let n = m.get(&kat).and_then(Value::as_f64).unwrap_or(0.0);
            m.insert(kat.clone(), json!(n + 1.0));
        }
    }
    let n = kats.len() as f64;
    let mut prior = Map::new();
    for c in kats {
        let id = anahtar(oz(Some(c), "id"));
        let p = if top > 0.0 {
            paylar[&id].as_f64().unwrap_or(0.0) / top
        } else {
            1.0 / n.max(1.0)
        };
        prior.insert(id, sayi(p));
    }
    let share: Map<String, Value> = paylar
        .into_iter()
        .map(|(k, v)| (k, sayi(v.as_f64().unwrap_or(0.0))))
        .collect();
    let ciftler: Map<String, Value> = ciftler
        .into_iter()
        .map(|(k, v)| match v {
            Value::Object(m) => (k, Value::Object(js::js_sirali(m))),
            v => (k, v),
        })
        .collect();
    Ok(
        json!({"prior": js::js_sirali(prior), "pairs": js::js_sirali(ciftler),
              "share": js::js_sirali(share), "total": sayi(top)}),
    )
}

/// `jevKeywordHits(text, list)`.
pub fn keyword_hits(metin: Option<&Value>, liste: Option<&Value>) -> Result<f64, String> {
    let n = jev::norm(metin);
    if n.is_empty() {
        return Ok(0.0);
    }
    let mut isabet = 0.0;
    for k in dizi_ya_da_bos(liste, "list")? {
        let kk = jev::norm(Some(k));
        if !kk.is_empty() && n.contains(&kk) {
            isabet += 1.0;
        }
    }
    Ok(isabet)
}

const PRIOR_MASS: f64 = 0.85;

fn metin_dizisi<'a>(v: Option<&'a Value>, ad: &str) -> Result<Vec<&'a str>, String> {
    dizi_ya_da_bos(v, ad)?
        .iter()
        .map(|x| x.as_str().ok_or_else(|| format!("{ad}: metin degil")))
        .collect()
}

/// `jevCategoryLogits(state)`.
pub fn category_logits(durum: Option<&Value>) -> Sonuc {
    let kats = dizi_ya_da_bos(alan(durum, "cats")?, "cats")?;
    let tokenler = metin_dizisi(oz(durum, "tokens"), "tokens")?;
    let hist = veya(oz(durum, "hist"), None);
    let prior = veya(oz(hist, "prior"), None);
    let ciftler = veya(oz(hist, "pairs"), None);
    let n = kats.len() as f64;
    let mut logits = Map::new();
    let mut kanit_var = false;
    for c in kats {
        let id_ham = alan(Some(c), "id")?;
        let id = anahtar(id_ham);
        let pr = js::sayi_mi(oz(prior, &id)).unwrap_or(1.0 / n.max(1.0));
        let skor = js::max(pr * PRIOR_MASS, 0.002).ln();
        let mut kanit = 0.0;
        if let Some(liste) = sozluk_listesi(&id)
            && !tokenler.is_empty()
        {
            for tk in &tokenler {
                for (kw, w) in &liste {
                    if tk == kw {
                        kanit += 2.2 * w;
                    } else if kw.len() >= 4 && tk.starts_with(kw.as_str()) {
                        kanit += 1.8 * w;
                    } else if js::uzunluk(tk) >= 4 && kw.starts_with(tk) {
                        kanit += 1.4 * w;
                    }
                }
            }
        }
        let etiket = veya(oz(Some(c), "label"), Some(&BOS));
        let lbl = jev::norm(etiket);
        if !lbl.is_empty() {
            for t in &tokenler {
                if *t == lbl {
                    kanit += 2.6;
                } else if lbl.len() >= 4 && t.starts_with(lbl.as_str()) {
                    kanit += 1.6;
                }
            }
        }
        if js::dogru(ciftler) && !tokenler.is_empty() {
            let mut en = 0.0;
            for t in &tokenler {
                let p = oz(ciftler, t);
                let v = oz(p, &id);
                if js::dogru(p) && js::dogru(v) {
                    en = js::max(en, js::min(3.0, js::number(v)));
                }
            }
            kanit += 1.2 * en;
        }
        if kanit > 0.0 {
            kanit_var = true;
        }
        logits.insert(id, sayi(skor + kanit));
    }
    logits.insert(
        "__none__".into(),
        sayi(0.15f64.ln() + if kanit_var { 0.0 } else { 2.0 }),
    );
    Ok(Value::Object(js::js_sirali(logits)))
}

fn sayi_alani(v: Option<&Value>, ad: &str) -> f64 {
    js::number(oz(v, ad))
}

fn kirp_p(p: f64, alt: f64, ust: f64) -> f64 {
    js::max(alt, js::min(ust, yuvarla_n(p, 1000.0)))
}

/// Yerlesik skorlayicilar (`jevRegisterScorer` ile JS'te kaydedilir).
pub fn skorla(ad: &str, st: Option<&Value>) -> Sonuc {
    if js::bos_mu(st) {
        return Err("Cannot read properties of undefined".into());
    }
    let f = |k: &str| sayi_alani(st, k);
    Ok(match ad {
        "catPick" => json!({"logits": category_logits(st)?}),
        "catReview" => {
            let lg = category_logits(st)?;
            let m = lg.as_object().expect("nesne");
            let deger = |k: &str| js::number(m.get(k));
            let mut anahtarlar: Vec<&String> = m.keys().filter(|k| *k != "__none__").collect();
            sirala(&mut anahtarlar, |a, b| deger(b) - deger(a));
            let top = anahtarlar.first().map_or(f64::NAN, |k| deger(k));
            let ikinci = anahtarlar.get(1).map_or(top, |k| deger(k));
            let mut p = 1.0 / (1.0 + ((top - ikinci) - 0.9).exp());
            if top <= 0.13f64.ln() {
                p = js::max(p, 0.8);
            }
            json!({"p": sayi(yuvarla_n(p, 1000.0))})
        }
        "gateBudgetFit" => {
            let mut p;
            if f("budget") > 0.0 {
                let r = f("budgetUsedRatio");
                p = 1.0 / (1.0 + ((r - 0.92) / 0.10).exp());
            } else {
                let i = f("amountToIncomeRatio");
                p = if i <= 0.05 {
                    0.92
                } else if i <= 0.12 {
                    0.65
                } else {
                    0.35
                };
                if i <= 0.0 {
                    p = 0.85;
                }
            }
            if f("repeatWords") > 0.0 {
                p -= 0.12;
            }
            if f("essentialWords") > 0.0 {
                p += 0.10;
            }
            if f("luxuryWords") > 0.0 {
                p -= 0.08;
            }
            json!({"p": sayi(kirp_p(p, 0.02, 0.98))})
        }
        "gateRisk" => {
            let (mut safe, mut watch, mut strain, mut breach);
            if f("budget") > 0.0 {
                let r = f("budgetUsedRatio");
                safe = 2.2 * (0.95 - r);
                watch = 2.2 * (1.0 - (r - 0.74).abs() / 0.26);
                strain = 2.4 * (1.0 - (r - 0.95).abs() / 0.17);
                breach = 3.0 * (r - 1.0);
            } else {
                let i = f("amountToIncomeRatio");
                safe = 2.0 * (0.08 - i) * 10.0;
                watch = 1.8 * (1.0 - (i - 0.06).abs() / 0.06);
                strain = 2.0 * (1.0 - (i - 0.14).abs() / 0.10);
                breach = -1.2;
            }
            if f("essentialWords") > 0.0 {
                safe += 0.35;
                breach -= 0.25;
            }
            if f("luxuryWords") > 0.0 {
                watch += 0.3;
                strain += 0.2;
            }
            json!({"logits": {"safe": sayi(safe), "watch": sayi(watch), "strain": sayi(strain), "breach": sayi(breach)}})
        }
        "gateRepeat" => {
            let mut p = 0.06;
            let rw = f("repeatWords");
            if rw > 0.0 {
                p += 0.45 + 0.12 * js::min(3.0, rw);
            }
            let (onceki, tutar) = (f("prevMonthSameCategory"), f("amount"));
            if onceki > 0.0 && tutar > 0.0 {
                let benzer = 1.0
                    - js::min(
                        1.0,
                        (onceki - tutar).abs() / js::max(js::max(tutar, onceki), 1.0),
                    );
                p += 0.35 * benzer;
            }
            json!({"p": sayi(kirp_p(p, 0.02, 0.97))})
        }
        "gateEssential" => {
            let p = 0.35 + 0.22 * js::min(3.0, f("essentialWords"))
                - 0.25 * js::min(3.0, f("luxuryWords"));
            json!({"p": sayi(kirp_p(p, 0.03, 0.97))})
        }
        _ => return Err(format!("bilinmeyen skorlayici: {ad}")),
    })
}

fn tr_mi(dil: Option<&Value>) -> bool {
    dil.and_then(Value::as_str) == Some("tr")
}

/// `jevCategoryQuestions(cats, lang)`.
pub fn category_questions(kategoriler: Option<&Value>, dil: Option<&Value>) -> Sonuc {
    let tr = tr_mi(dil);
    let mut kriter = Map::new();
    for c in dizi_ya_da_bos(kategoriler, "cats")? {
        let id = anahtar(alan(Some(c), "id")?);
        let ikon = oz(Some(c), "icon");
        let on = if js::dogru(ikon) {
            format!("{} ", string(ikon))
        } else {
            String::new()
        };
        kriter.insert(id, json!(on + &string(oz(Some(c), "label"))));
    }
    kriter.insert(
        "__none__".into(),
        json!(if tr {
            "Harcama degil / alakasiz metin"
        } else {
            "Not an expense / unrelated text"
        }),
    );
    Ok(json!({
        "category": {
            "type": "choice",
            "instructions": {
                "question": if tr { "Bu metin hangi harcama kategorisine ait?" } else { "Which spending category does this text belong to?" },
                "focus": if tr { "Isletme/urun adlarina ve harcama turune bak; tutar ve tarih kategoriyi belirlemez." } else { "Look at merchant/product names and the type of spending; amounts and dates do not decide the category." }
            },
            "criteria": js::js_sirali(kriter)
        },
        "needs_review": {
            "type": "noul",
            "instructions": if tr { "Metin birden fazla kategoriye uyuyor ya da kategori belirsiz" } else { "The text fits several categories or the category is ambiguous" }
        }
    }))
}

/// `jevCategorizeCompose(text, cats, res, lang, amountInfo)`; `esik` = `JEV_CONFIG.reviewThreshold`.
pub fn categorize_compose(
    metin: Option<&Value>,
    res: Option<&Value>,
    dil: Option<&Value>,
    bilgi: Option<&Value>,
    esik: f64,
) -> Value {
    let tr = tr_mi(dil);
    let var_mi = js::dogru(bilgi);
    let mut out = json!({
        "ok": true,
        "text": metin_guvenli(metin),
        "category": null,
        "confidence": 0,
        "requiresManualReview": true,
        "amount": if var_mi { ham(oz(bilgi, "value")) } else { Value::Null },
        "amountRaw": if var_mi { ham(oz(bilgi, "raw")) } else { Value::Null },
        "note": clean_note(metin, bilgi),
        "alternatives": [],
        "engine": if js::dogru(res) { ham(oz(res, "engine")) } else { json!("local") },
        "latencyMs": if js::dogru(res) { ham(oz(res, "latencyMs")) } else { json!(0) },
        "error": null
    });
    let cevaplar = if js::dogru(res) {
        oz(res, "answers")
    } else {
        None
    };
    let secim = if js::dogru(cevaplar) {
        oz(cevaplar, "category")
    } else {
        None
    };
    if !js::dogru(secim)
        || js::dogru(oz(secim, "abstain"))
        || js::number(oz(secim, "confidence")) <= 0.0
    {
        out["error"] = json!(if tr {
            "Kategori icin guvenilir karar yok; sen sec."
        } else {
            "No confident category decision; please choose."
        });
        return out;
    }
    let olas = veya(oz(secim, "probabilities"), None);
    let mut sirali: Vec<(String, f64)> = js::anahtarlar(olas)
        .into_iter()
        .map(|k| {
            let p = js::number(oz(olas, &k));
            (k, p)
        })
        .collect();
    sirala(&mut sirali, |a, b| b.1 - a.1);
    let alternatifler: Vec<Value> = sirali
        .iter()
        .take(3)
        .map(|(k, p)| {
            json!({"category": if k == "__none__" { Value::Null } else { json!(k) },
                   "probability": sayi(yuvarla_n(*p, 1000.0))})
        })
        .collect();
    let inceleme = if js::dogru(cevaplar) {
        oz(cevaplar, "needs_review")
    } else {
        None
    };
    let inceleme_p = if js::dogru(inceleme) && !js::dogru(oz(inceleme, "abstain")) {
        js::number(oz(inceleme, "noul"))
    } else {
        0.5
    };
    let ikinci = alternatifler
        .get(1)
        .map_or(0.0, |a| js::number(a.get("probability")));
    out["alternatives"] = json!(alternatifler);
    let secilen = oz(secim, "choice");
    let guven = oz(secim, "confidence");
    if kati_esit(secilen, Some(&json!("__none__"))) {
        out["confidence"] = ham(guven);
        out["error"] = json!(if tr {
            "Metin bir harcama gibi gorunmuyor."
        } else {
            "This text does not look like an expense."
        });
        return out;
    }
    out["category"] = ham(secilen);
    out["confidence"] = ham(guven);
    let top_p = sayi_ya_da_sifir_ham(oz(olas, &anahtar(secilen)));
    out["requiresManualReview"] = json!(
        js::number(guven) < esik || inceleme_p >= 0.6 || (top_p > 0.0 && ikinci / top_p > 0.75)
    );
    out
}

/// `(x || 0)` sayisal baglamda.
fn sayi_ya_da_sifir_ham(v: Option<&Value>) -> f64 {
    if js::dogru(v) { js::number(v) } else { 0.0 }
}

// ─── risk kapisi (Modul 1) ───

const KW_REPEAT: [&str; 11] = [
    "taksit",
    "aidat",
    "abonelik",
    "her ay",
    "aylik",
    "kira",
    "fatura",
    "senet",
    "vade",
    "otomatik odeme",
    "yenileme",
];
const KW_ESSENTIAL: [&str; 21] = [
    "market",
    "gida",
    "ekmek",
    "sut",
    "yumurta",
    "ilac",
    "eczane",
    "kira",
    "fatura",
    "elektrik",
    "su",
    "dogalgaz",
    "internet",
    "ulasim",
    "benzin",
    "otobus",
    "okul",
    "kitap",
    "bebek",
    "mama",
    "kirtasiye",
];
const KW_LUXURY: [&str; 12] = [
    "tatil",
    "oyun",
    "konser",
    "sinema",
    "hediye",
    "lüks",
    "alkol",
    "sigara",
    "kumar",
    "takı",
    "mücevher",
    "abonelik",
];

fn isabet(not: Option<&Value>, liste: &[&str]) -> f64 {
    keyword_hits(not, Some(&json!(liste))).unwrap_or(0.0)
}

/// `jevGateState(input)`.
pub fn gate_state(girdi: Option<&Value>) -> Sonuc {
    alan(girdi, "amount")?;
    let f = |k: &str| sayi_ya_da_sifir(oz(girdi, k));
    let (tutar, butce, harcanan) = (f("amount"), f("budget"), f("spent"));
    let sonra = harcanan + tutar;
    let acik = if butce > 0.0 {
        js::max(0.0, sonra - butce)
    } else {
        0.0
    };
    let oran = if butce > 0.0 { sonra / butce } else { 0.0 };
    let gun = |k: &str, v: f64| {
        let x = f(k);
        js::max(1.0, if x == 0.0 { v } else { x })
    };
    let dom = gun("dayOfMonth", 1.0);
    let dim = gun("daysInMonth", 30.0);
    let kalan = js::max(0.0, dim - dom);
    let gunluk = if dom > 0.0 { harcanan / dom } else { 0.0 };
    let tahmin = if butce > 0.0 {
        yuvarla(sonra + gunluk * kalan)
    } else {
        0.0
    };
    let gelir = js::number(oz(girdi, "monthIncome"));
    let gelir_orani = if gelir > 0.0 { tutar / gelir } else { 0.0 };
    let not = oz(girdi, "note");
    let r2 = |x: f64| sayi(yuvarla_n(x, 100.0));
    Ok(json!({
        "amount": r2(tutar),
        "category": ham(veya(veya(oz(girdi, "catLabel"), oz(girdi, "categoryId")), Some(&BOS))),
        "note": js::dilim(&metin_guvenli(not), 120),
        "budget": r2(butce),
        "spentThisMonth": r2(harcanan),
        "spentAfter": r2(sonra),
        "deficit": r2(acik),
        "budgetUsedRatio": sayi(yuvarla_n(oran, 1000.0)),
        "dayOfMonth": sayi(dom),
        "daysInMonth": sayi(dim),
        "projectedMonthEnd": sayi(tahmin),
        "monthIncome": r2(f("monthIncome")),
        "monthExpense": r2(f("monthExpense")),
        "amountToIncomeRatio": sayi(yuvarla_n(gelir_orani, 1000.0)),
        "prevMonthSameCategory": r2(f("prevMonthSpent")),
        "repeatWords": sayi(isabet(not, &KW_REPEAT)),
        "essentialWords": sayi(isabet(not, &KW_ESSENTIAL)),
        "luxuryWords": sayi(isabet(not, &KW_LUXURY)),
    }))
}

/// `jevGateQuestions(lang)`.
pub fn gate_questions(dil: Option<&Value>) -> Value {
    let tr = tr_mi(dil);
    let s = |a: &str, b: &str| json!(if tr { a } else { b });
    json!({
        "budget_fit": {"type": "noul", "instructions": s("state.amount tutarindaki bu harcama, state.budget butcesini asmadan karsilanabilir", "This expense of state.amount fits within state.budget without exceeding it")},
        "risk_class": {
            "type": "choice",
            "instructions": {
                "question": s("Bu harcamanin butce riski hangi sinifta?", "Which risk class does this expense fall into?"),
                "focus": s("state.budgetUsedRatio, state.deficit ve state.projectedMonthEnd alanlarina bak.", "Look at state.budgetUsedRatio, state.deficit and state.projectedMonthEnd.")
            },
            "criteria": {
                "safe": s("Butce rahat; sorun yok", "Budget is comfortable; no concern"),
                "watch": s("Butce icinde ama takip edilmeli", "Within budget but worth watching"),
                "strain": s("Butceyi zorluyor; ay sonu riskli", "Straining the budget; month-end looks risky"),
                "breach": s("Butce asiliyor", "Budget is exceeded")
            }
        },
        "repeat_risk": {"type": "noul", "instructions": s("Bu harcamanin tekrarlayan bir odeme olmasi muhtemel (taksit, aidat, abonelik vb.)", "This expense is likely a recurring payment (installment, dues, subscription, etc.)")},
        "essential": {"type": "noul", "instructions": s("Bu harcama zorunlu/temel bir ihtiyac (market, ilac, kira, fatura, ulasim)", "This expense is a necessary/essential need (groceries, medicine, rent, bills, transport)")}
    })
}

const RISK: [&str; 4] = ["safe", "watch", "strain", "breach"];

fn risk_sira(v: Option<&Value>) -> usize {
    v.and_then(Value::as_str)
        .and_then(|s| RISK.iter().position(|r| *r == s))
        .unwrap_or(0)
}

/// `jevComposeGateVerdict(input, res, lang)`.
pub fn compose_gate_verdict(girdi: Option<&Value>, res: Option<&Value>) -> Sonuc {
    let st = gate_state(girdi)?;
    let g = |k: &str| js::number(st.get(k));
    let res_var = js::dogru(res);
    let motor = if res_var {
        ham(oz(res, "engine"))
    } else {
        json!("local")
    };
    let (butce, acik, oran, gelir_orani) = (
        g("budget"),
        g("deficit"),
        g("budgetUsedRatio"),
        g("amountToIncomeRatio"),
    );
    let kod_seviye = if butce > 0.0 {
        if acik > 0.0 {
            "breach"
        } else if oran >= 0.9 {
            "strain"
        } else if oran >= 0.72 {
            "watch"
        } else {
            "safe"
        }
    } else if gelir_orani >= 0.15 {
        "strain"
    } else if gelir_orani >= 0.07 {
        "watch"
    } else {
        "safe"
    };
    let a = if res_var {
        veya(oz(res, "answers"), None)
    } else {
        None
    };
    let cevap = |k: &str| oz(a, k);
    let gecerli = |v: Option<&Value>| js::dogru(v) && !js::dogru(oz(v, "abstain"));
    let (risk, uyum, tekrar, temel) = (
        cevap("risk_class"),
        cevap("budget_fit"),
        cevap("repeat_risk"),
        cevap("essential"),
    );
    let mut model_seviye: Option<Value> = None;
    let mut model_guven = 0.0;
    if gecerli(risk) && js::number(oz(risk, "confidence")) > 0.0 {
        let mut s = ham(oz(risk, "choice"));
        model_guven = js::number(oz(risk, "confidence"));
        if butce <= 0.0 && s == json!("breach") {
            s = json!("strain");
        }
        model_seviye = Some(s);
    }
    let model_dogru = js::dogru(model_seviye.as_ref());
    let mut son = json!(kod_seviye);
    if model_dogru && model_guven >= 0.2 {
        let m = model_seviye.clone().expect("var");
        if risk_sira(Some(&son)) < risk_sira(Some(&m)) {
            son = m;
        }
    }
    let mut kaynak = json!("code");
    if model_dogru {
        kaynak = motor.clone();
    }
    let mut sebepler: Vec<&str> = Vec::new();
    if butce <= 0.0 {
        sebepler.push("no_budget");
    }
    if acik > 0.0 {
        sebepler.push("over_budget");
    } else if butce > 0.0 && oran >= 0.9 {
        sebepler.push("near_limit");
    }
    if butce > 0.0 && g("projectedMonthEnd") > butce {
        sebepler.push("projection_over");
    }
    if gecerli(uyum) && js::number(oz(uyum, "noul")) < 0.3 && butce > 0.0 {
        sebepler.push("model_veto");
    }
    let mut tekrar_riski = Value::Null;
    if gecerli(tekrar) && js::number(oz(tekrar, "noul")) >= 0.6 {
        sebepler.push("likely_recurring");
        tekrar_riski = ham(oz(tekrar, "noul"));
    }
    let mut temel_v = Value::Null;
    if gecerli(temel) {
        temel_v = ham(oz(temel, "noul"));
        if js::number(oz(temel, "noul")) < 0.3 {
            sebepler.push("non_essential");
        }
    }
    let izin = son != json!("breach") && !sebepler.contains(&"model_veto");
    if !model_dogru || model_guven <= 0.0 {
        kaynak = json!("code");
    }
    Ok(json!({
        "ok": true,
        "isAllowed": izin,
        "riskLevel": son,
        "deficitAmount": st["deficit"],
        "confidence": sayi(if model_guven > 0.0 { js::min(1.0, model_guven) } else { 0.0 }),
        "source": kaynak,
        "reasons": sebepler,
        "projectedMonthEnd": st["projectedMonthEnd"],
        "repeatRisk": tekrar_riski,
        "essential": temel_v,
        "amount": st["amount"],
        "budget": st["budget"],
        "spentAfter": st["spentAfter"],
        "budgetUsedRatio": st["budgetUsedRatio"],
        "engine": motor,
        "latencyMs": if res_var { ham(oz(res, "latencyMs")) } else { json!(0) },
        "error": null
    }))
}

// ─── takvim (JS `new Date(y, m, d)` yerel tarih aritmetigi) ───

fn gunler_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_gunler(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `new Date(y, m, d)` -> (yil, ay 1..12, gun); gecersiz -> `None`.
fn tarih_kur(y: f64, m: f64, d: f64) -> Option<(i64, i64, i64)> {
    if !(y.is_finite() && m.is_finite() && d.is_finite()) {
        return None;
    }
    let mut y = y.trunc();
    if (0.0..=99.0).contains(&y) {
        y += 1900.0;
    }
    let (m, d) = (m.trunc(), d.trunc());
    if y.abs() > 1e6 || m.abs() > 1e8 || d.abs() > 1e9 {
        return None;
    }
    let ym = y as i64 + (m / 12.0).floor() as i64;
    let mn = (m as i64).rem_euclid(12);
    let gun = gunler_civil(ym, mn + 1, 1) + d as i64 - 1;
    if gun.abs() > 100_000_000 {
        return None;
    }
    Some(civil_gunler(gun))
}

fn iki(n: i64) -> String {
    format!("{n:02}")
}

fn tarih_anahtari(t: Option<(i64, i64, i64)>) -> String {
    match t {
        Some((y, m, d)) => format!("{y}-{}-{}", iki(m), iki(d)),
        None => "NaN-NaN-NaN".into(),
    }
}

fn prd(bugun: &str) -> (f64, f64, f64) {
    let p = tarih::prd(bugun);
    let f = |k: &str| js::number(p.get(k));
    (f("y"), f("m"), f("d"))
}

// ─── anomali taramasi (Modul 3) ───

fn gecerli_gun(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// `jevDayList(expenses)`.
pub fn day_list(harcamalar: Option<&Value>) -> Result<Map<String, Value>, String> {
    let mut gunler: Map<String, Value> = Map::new();
    for e in dizi_ya_da_bos(harcamalar, "expenses")? {
        let t = if js::dogru(Some(e)) {
            oz(Some(e), "date")
        } else {
            None
        };
        let d = js::dilim(&metin_guvenli(veya(t, None)), 10);
        if !gecerli_gun(&d) {
            continue;
        }
        gunler
            .entry(d)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("dizi")
            .push(e.clone());
    }
    Ok(gunler)
}

fn gun_kayitlari<'a>(gunler: Option<&'a Value>, k: &str) -> Result<&'a [Value], String> {
    dizi_ya_da_bos(oz(gunler, k), "byDay[k]")
}

fn kategori_toplami(kayitlar: &[Value], kat: Option<&Value>) -> Result<(f64, usize), String> {
    let (mut s, mut n) = (0.0, 0);
    for e in kayitlar {
        if kati_esit(alan(Some(e), "category")?, kat) {
            s += sayi_ya_da_sifir(oz(Some(e), "amount"));
            n += 1;
        }
    }
    Ok((s, n))
}

/// `jevDailySeries(byDay, catId, days, todayKey)` -> (degerler, anahtarlar, adetler).
fn daily_series(
    gunler: Option<&Value>,
    kat: Option<&Value>,
    gun_sayisi: f64,
    bugun: &str,
) -> Result<Seri, String> {
    let (y, m, d) = prd(bugun);
    let (mut degerler, mut anahtarlar, mut adetler) = (Vec::new(), Vec::new(), Vec::new());
    let mut i = gun_sayisi - 1.0;
    while i >= 0.0 {
        let k = tarih_anahtari(tarih_kur(y, m, d - i));
        let (s, n) = kategori_toplami(gun_kayitlari(gunler, &k)?, kat)?;
        degerler.push(s);
        adetler.push(n);
        anahtarlar.push(k);
        i -= 1.0;
    }
    Ok((degerler, anahtarlar, adetler))
}

/// `jevDailySeries` disa acik bicimi.
pub fn daily_series_json(
    gunler: Option<&Value>,
    kat: Option<&Value>,
    gun_sayisi: f64,
    bugun: Option<&Value>,
) -> Sonuc {
    let bugun = bugun
        .and_then(Value::as_str)
        .ok_or("s.split is not a function")?;
    let (v, k, _) = daily_series(gunler, kat, gun_sayisi, bugun)?;
    Ok(json!({"values": v.into_iter().map(sayi).collect::<Vec<_>>(), "keys": k}))
}

struct Anomali {
    tur: &'static str,
    onem: &'static str,
    kat: Value,
    skor: f64,
    deger: Value,
}

fn anomali(
    tur: &'static str,
    onem: &'static str,
    kat: Option<&Value>,
    skor: f64,
    p: f64,
    veri: Value,
    simdi: f64,
) -> Anomali {
    let gun = veri.get("dayKey").filter(|v| js::dogru(Some(v)));
    let gun = gun.map_or(String::new(), |v| string(Some(v)));
    let skor = yuvarla_n(skor, 1000.0);
    let deger = json!({
        "id": format!("{tur}|{}|{gun}", anahtar(kat)),
        "kind": tur,
        "severity": onem,
        "categoryId": ham(kat),
        "score": sayi(skor),
        "pValue": sayi(yuvarla_n(p, 100_000.0)),
        "data": veri,
        "ts": sayi(simdi),
    });
    Anomali {
        tur,
        onem,
        kat: ham(kat),
        skor,
        deger,
    }
}

fn utf16_kucuk(a: &str, b: &str) -> bool {
    a.encode_utf16().cmp(b.encode_utf16()) == Ordering::Less
}

/// `jevScanAnomalies(tc, lang, todayKey)`; `simdi` = `Date.now()`, `azami` = `JEV_CONFIG.maxAnomalies`.
pub fn scan_anomalies(tc: Option<&Value>, bugun: Option<&Value>, simdi: f64, azami: f64) -> Sonuc {
    let tc_var = js::dogru(tc);
    let al = |k: &str| if tc_var { veya(oz(tc, k), None) } else { None };
    let (harcama_v, kat_v, butceler) = (al("expenses"), al("categories"), al("budgets"));
    let uzun = |v: Option<&Value>| {
        if js::dogru(v) {
            js::length(v).map_or(f64::NAN, |n| n as f64)
        } else {
            0.0
        }
    };
    if uzun(harcama_v) < 6.0 || uzun(kat_v) == 0.0 {
        return Ok(json!([]));
    }
    let harcamalar = dizi_ya_da_bos(harcama_v, "expenses")?;
    let kats = dizi_ya_da_bos(kat_v, "categories")?;
    let bugun = bugun
        .and_then(Value::as_str)
        .ok_or("s.split is not a function")?;
    let gunler = Value::Object(day_list(harcama_v)?);
    let gunler = Some(&gunler);
    let (ty, tm, td) = prd(bugun);
    let ay_gunu = |y: f64, m: f64| tarih_kur(y, m + 1.0, 0.0).map_or(f64::NAN, |t| t.2 as f64);
    let dim = ay_gunu(ty, tm);
    let mk = js::dilim(bugun, 7);
    let onceki = tarih_kur(ty, tm - 1.0, 1.0);
    let onceki_mk = match onceki {
        Some((y, m, _)) => format!("{y}-{}", iki(m)),
        None => "NaN-NaN".into(),
    };
    let dom = td;
    let mut out: Vec<Anomali> = Vec::new();
    let r2 = |x: f64| sayi(yuvarla_n(x, 100.0));
    let r3 = |x: f64| sayi(yuvarla_n(x, 1000.0));

    for c in kats {
        let kat = alan(Some(c), "id")?;
        let (degerler, anahtarlar, adetler) = daily_series(gunler, kat, 30.0, bugun)?;
        let onceki_d = &degerler[..degerler.len() - 1];
        let bugun_v = degerler
            .last()
            .copied()
            .filter(|v| *v != 0.0 && !v.is_nan())
            .unwrap_or(0.0);
        let (_, bugun_adet) = kategori_toplami(gun_kayitlari(gunler, bugun)?, kat)?;

        // A1) gunluk sicrama
        let sifir_disi: Vec<f64> = onceki_d.iter().copied().filter(|v| *v > 0.0).collect();
        if sifir_disi.len() >= 5 && bugun_v > 0.0 {
            let z = jev::modified_z(onceki_d, bugun_v);
            let med = jev::medyan(&sifir_disi);
            if z.abs() >= 3.5 && bugun_v > med * 1.8 {
                let p = jev::norm_sf(z.abs());
                if p <= 0.02 {
                    out.push(anomali(
                        "cat_daily_spike",
                        if z.abs() >= 5.0 { "high" } else { "warn" },
                        kat,
                        z,
                        p,
                        json!({"today": r2(bugun_v), "typical": r2(med), "dayKey": bugun}),
                        simdi,
                    ));
                }
            }
        }

        // A2) islem sikligi
        let toplam_islem: usize = adetler.iter().sum();
        let aktif = adetler.iter().filter(|n| **n > 0).count();
        if aktif >= 5 && bugun_adet >= 3 {
            let lambda = toplam_islem as f64 / js::max(1.0, anahtarlar.len() as f64);
            let pf = jev::poisson_tail_ge(bugun_adet as f64, lambda);
            if pf <= 0.01 {
                out.push(anomali(
                    "freq_spike",
                    if pf <= 0.001 { "high" } else { "warn" },
                    kat,
                    js::min(9.0, -js::max(pf, 1e-9).log10()),
                    pf,
                    json!({"todayCount": bugun_adet, "expected": r2(lambda), "dayKey": bugun}),
                    simdi,
                ));
            }
        }

        // A3) ay sonu projeksiyonu
        let butce = sayi_ya_da_sifir(oz(butceler, &anahtar(kat)));
        let harcanan = jev::toplam(&degerler);
        let kalan_gun = js::max(0.0, dim - dom);
        let gunluk_ort = harcanan / js::max(1.0, dom);
        let tahmin = harcanan + gunluk_ort * kalan_gun;
        if butce > 0.0 {
            let mut asim_p = 0.0;
            if harcanan >= butce {
                asim_p = 1.0;
            } else if gunluk_ort > 0.0 && kalan_gun > 0.0 {
                let mu = gunluk_ort * kalan_gun;
                let sd = js::max(js::max(gunluk_ort * 0.5, butce * 0.03), 1.0) * kalan_gun.sqrt();
                asim_p = jev::norm_sf((butce - harcanan - mu) / sd);
            }
            if tahmin > butce && asim_p >= 0.6 {
                out.push(anomali(
                    "budget_projection",
                    if asim_p >= 0.8 { "high" } else { "warn" },
                    kat,
                    asim_p,
                    1.0 - asim_p,
                    json!({"budget": r2(butce), "projected": r2(tahmin), "spent": r2(harcanan),
                           "breachProbability": r3(asim_p), "dayKey": bugun}),
                    simdi,
                ));
            }
        }

        // A3b) sik asim orani (Wilson)
        if butce > 0.0 && dim > 0.0 {
            let tavan = butce / dim;
            let n = degerler.len();
            let pencere = &degerler[n.saturating_sub(15)..n - 1];
            if pencere.len() >= 7 {
                let asan = pencere.iter().filter(|v| **v > tavan * 1.4).count();
                let ust = jev::wilson_upper(asan as f64, pencere.len() as f64, Some(1.645));
                if ust >= 0.4 && asan >= 3 {
                    out.push(anomali(
                        "overspend_rate",
                        if ust >= 0.6 { "high" } else { "warn" },
                        kat,
                        ust,
                        1.0 - ust,
                        json!({"daysOver": asan, "daysChecked": pencere.len(), "dailyCap": r2(tavan),
                               "upperRate": r3(ust), "dayKey": bugun}),
                        simdi,
                    ));
                }
            }
        }

        // A4) ay-ay sapma (Welch)
        let onceki_gun = match onceki {
            Some((y, m, _)) => ay_gunu(y as f64, (m - 1) as f64),
            None => f64::NAN,
        };
        let on8 = js::dilim(bugun, 8);
        let mut bu_ay = Vec::new();
        let mut i = 0.0;
        while i < dom {
            let k = format!("{on8}{}", iki(i as i64 + 1));
            bu_ay.push(kategori_toplami(gun_kayitlari(gunler, &k)?, kat)?.0);
            i += 1.0;
        }
        let mut gecen_ay = Vec::new();
        let mut j = 0.0;
        while j < onceki_gun {
            let k = format!("{onceki_mk}-{}", iki(j as i64 + 1));
            gecen_ay.push(kategori_toplami(gun_kayitlari(gunler, &k)?, kat)?.0);
            j += 1.0;
        }
        if let Some(w) = jev::welch(&bu_ay, &gecen_ay) {
            let wf = |k: &str| js::number(w.get(k));
            let (p, ma, mb) = (wf("p"), wf("meanA"), wf("meanB"));
            if p <= 0.05 && ma > mb && ma > 0.0 {
                out.push(anomali(
                    "mom_shift",
                    if p <= 0.01 { "high" } else { "warn" },
                    kat,
                    js::min(9.0, wf("t").abs()),
                    p,
                    json!({"thisMonthDailyAvg": r2(ma), "lastMonthDailyAvg": r2(mb), "dayKey": mk}),
                    simdi,
                ));
            }
        }

        // A5) tek tutar aykirisi (log-normal)
        let mut tutarlar = Vec::new();
        for e in harcamalar {
            if kati_esit(alan(Some(e), "category")?, kat) {
                let v = sayi_ya_da_sifir(oz(Some(e), "amount"));
                if v > 0.0 {
                    tutarlar.push(v);
                }
            }
        }
        if tutarlar.len() >= 8 {
            let loglar: Vec<f64> = tutarlar.iter().map(|v| v.ln()).collect();
            let lm = jev::ortalama(&loglar);
            let lsd = js::max(jev::std_sapma(&loglar), 1e-6);
            for e in gun_kayitlari(gunler, bugun)? {
                if !kati_esit(oz(Some(e), "category"), kat) {
                    continue;
                }
                let v = sayi_ya_da_sifir(oz(Some(e), "amount"));
                if v <= 0.0 {
                    continue;
                }
                let z = (v.ln() - lm) / lsd;
                if z >= 3.0 {
                    out.push(anomali(
                        "amount_outlier",
                        if z >= 4.0 { "high" } else { "warn" },
                        kat,
                        z,
                        jev::norm_sf(z),
                        json!({"amount": r2(v), "typical": r2(lm.exp()),
                               "note": js::dilim(&metin_guvenli(oz(Some(e), "note")), 80), "dayKey": bugun}),
                        simdi,
                    ));
                }
            }
        }
    }

    // B) sessiz tekrarlayan odeme
    struct Imza {
        aylar: Vec<String>,
        kat: Value,
        not: String,
        tutar: f64,
        son_gun: String,
    }
    let mut imzalar: Vec<(String, Imza)> = Vec::new();
    for e in harcamalar {
        let not = alan(Some(e), "note")?;
        let n = jev::norm(veya(not, Some(&BOS)));
        if n.is_empty() || js::uzunluk(&n) < 4 {
            continue;
        }
        let tutar = yuvarla(sayi_ya_da_sifir(oz(Some(e), "amount")));
        if tutar <= 0.0 {
            continue;
        }
        let k = format!("{n}|{}", js::sayi_metni(tutar));
        let i = match imzalar.iter().position(|(x, _)| *x == k) {
            Some(i) => i,
            None => {
                imzalar.push((
                    k,
                    Imza {
                        aylar: Vec::new(),
                        kat: ham(oz(Some(e), "category")),
                        not: js::dilim(&metin_guvenli(not), 60),
                        tutar,
                        son_gun: String::new(),
                    },
                ));
                imzalar.len() - 1
            }
        };
        let tarih_m = metin_guvenli(veya(oz(Some(e), "date"), Some(&BOS)));
        let imza = &mut imzalar[i].1;
        let ay = js::dilim(&tarih_m, 7);
        let ab = ay.as_bytes();
        if ab.len() == 7
            && ab.iter().enumerate().all(|(i, c)| {
                if i == 4 {
                    *c == b'-'
                } else {
                    c.is_ascii_digit()
                }
            })
            && !imza.aylar.contains(&ay)
        {
            imza.aylar.push(ay);
        }
        let gun = js::dilim(&tarih_m, 10);
        if utf16_kucuk(&imza.son_gun, &gun) {
            imza.son_gun = gun;
        }
    }
    for (_, s) in &imzalar {
        let ay = s.aylar.len() as f64;
        if ay >= 3.0 && js::dogru(Some(&s.kat)) {
            out.push(anomali(
                "silent_recurring",
                if ay >= 5.0 { "high" } else { "info" },
                Some(&s.kat),
                ay,
                0.5f64.powf(ay - 2.0),
                json!({"note": s.not, "amount": sayi(s.tutar), "months": sayi(ay), "dayKey": s.son_gun}),
                simdi,
            ));
        }
    }

    // Onem sirasi: high -> warn -> info (v13.1: eski `(rank || 9)` "high"i sona atiyordu).
    let sira = |o: &str| match o {
        "high" => 0.0,
        "warn" => 1.0,
        "info" => 2.0,
        _ => 9.0,
    };
    sirala(&mut out, |a, b| {
        let r = sira(a.onem) - sira(b.onem);
        if r != 0.0 { r } else { b.skor - a.skor }
    });
    let mut gorulen: Vec<String> = Vec::new();
    let mut tekil = Vec::new();
    for a in out {
        let k = format!("{}|{}", a.tur, anahtar(Some(&a.kat)));
        if gorulen.contains(&k) {
            continue;
        }
        gorulen.push(k);
        tekil.push(a.deger);
    }
    let n = tekil.len() as f64;
    let azami = if azami.is_nan() { 0.0 } else { azami.trunc() };
    let son = if azami < 0.0 {
        js::max(0.0, n + azami)
    } else {
        js::min(n, azami)
    };
    tekil.truncate(son as usize);
    Ok(Value::Array(tekil))
}

/// `jevAnomalyToPrompt(a, catLabel, lang)`.
pub fn anomaly_to_prompt(a: Option<&Value>, etiket: Option<&Value>, dil: Option<&Value>) -> String {
    if !js::dogru(a) {
        return String::new();
    }
    let tr = tr_mi(dil);
    let d = veya(oz(a, "data"), None);
    let bas = if tr {
        "Jev arka plan taramasi su anormalligi buldu. Nedenini ve ne yapmam gerektigini kisaca acikla."
    } else {
        "The Jev background scan found this anomaly. Briefly explain why and what I should do."
    };
    let mut satirlar = vec![
        bas.to_string(),
        String::new(),
        format!("kind: {}", string(oz(a, "kind"))),
        format!("severity: {}", string(oz(a, "severity"))),
        format!(
            "category: {}",
            string(etiket.filter(|v| !js::tanimsiz_mi(v)))
        ),
        format!("score: {}", string(oz(a, "score"))),
        format!("p_value: {}", string(oz(a, "pValue"))),
    ];
    for k in js::anahtarlar(d) {
        satirlar.push(format!("{k}: {}", string(oz(d, &k))));
    }
    satirlar.join("\n")
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tutar_ve_not() {
        let a = extract_amount(Some(&json!("Trendyol'dan kulaklik aldik, 1200 TL")));
        assert_eq!(a["value"], json!(1200));
        assert_eq!(a["currency"], json!(true));
        assert_eq!(
            clean_note(
                Some(&json!("Trendyol'dan kulaklik aldik, 1200 TL")),
                Some(&a)
            ),
            "Trendyol'dan kulaklik aldik"
        );
        assert_eq!(extract_amount(Some(&json!("3 adet"))), Value::Null);
        assert_eq!(extract_amount(Some(&json!("12.03.2026"))), Value::Null);
        assert_eq!(
            clean_note(Some(&json!("- fiyatı 50 ₺ toplam")), None),
            "ı 50"
        );
    }

    #[test]
    fn tarih() {
        assert_eq!(tarih_anahtari(tarih_kur(2026.0, 2.0, 0.0)), "2026-02-28");
        assert_eq!(tarih_anahtari(tarih_kur(2024.0, 0.0, 60.0)), "2024-02-29");
        assert_eq!(tarih_anahtari(tarih_kur(2026.0, -1.0, 1.0)), "2025-12-01");
        assert_eq!(tarih_anahtari(tarih_kur(50.0, 0.0, 1.0)), "1950-01-01");
        assert_eq!(tarih_anahtari(tarih_kur(f64::NAN, 0.0, 1.0)), "NaN-NaN-NaN");
    }

    #[test]
    fn onem_sirasi_high_once() {
        let mut ex = Vec::new();
        for ay in 1..=6 {
            ex.push(json!({"category": "abonelik", "amount": 99, "note": "Netflix uyelik", "date": format!("2026-0{ay}-05")}));
            ex.push(json!({"category": "kira", "amount": 50, "note": "site aidati", "date": format!("2026-0{}-07", ay.min(3))}));
        }
        let tc = json!({"expenses": ex, "categories": [{"id": "abonelik"}, {"id": "kira"}], "budgets": {}});
        let o = scan_anomalies(Some(&tc), Some(&json!("2026-06-20")), 0.0, 12.0).unwrap();
        let onem: Vec<&str> = o
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["severity"].as_str().unwrap())
            .collect();
        assert_eq!(onem, ["high", "info"]);
    }

    #[test]
    fn ayristirma() {
        assert_eq!(parse_loose("```json\n{\"a\":1}\n```"), json!({"a": 1}));
        assert_eq!(parse_loose("sonuc: {\"a\":2} bitti"), json!({"a": 2}));
        assert_eq!(parse_loose("{bu json degil"), Value::Null);
    }
}

//! Para Kontrol cekirdegi (Rust -> WebAssembly).
//!
//! Arayuz (React/htm), `Intl` bicimleme, WebCrypto ve ag JS tarafinda kalir; saf hesaplama burada:
//!
//! - `sayi`    : `parseNum`, ay/tarih yardimcilari
//! - `temizle` : uzak (Drive) veri temizligi + veri kaybi korumasi
//! - `jev`     : Jev yerel cekirdegi (istatistik, softmax, tipli cevap, metin normalizasyonu)
//!
//! WASM arayuzu tek giristir: `pk_cagir(ad, argumanlar_json) -> sonuc_json`. JSON'da olmayan
//! `undefined` / `NaN` / `Infinity` JS yukleyicisinde nobetci nesnelere cevrilir (bkz. `js`).

pub mod gorunum;
pub mod jev;
pub mod jev_mantik;
pub mod js;
mod nfd_tablo;
pub mod sayi;
pub mod temizle;
pub mod turet;

use serde_json::{Value, json};

fn sayilar(v: Option<&Value>) -> Vec<f64> {
    match v {
        Some(Value::Array(a)) => a.iter().map(|x| js::number(Some(x))).collect(),
        _ => Vec::new(),
    }
}

fn secenek(x: Option<f64>) -> Value {
    x.map_or(Value::Null, js::sayi)
}

/// Ada gore cekirdek fonksiyonunu calistirir; `args` JS argumanlarinin dizisidir.
pub fn cagir(ad: &str, args: &[Value]) -> Result<Value, String> {
    let a = |i: usize| args.get(i).filter(|v| !js::tanimsiz_mi(v));
    let n = |i: usize| js::number(a(i));
    Ok(match ad {
        "parseNum" => js::sayi(sayi::parse_num(a(0))),
        "mkk" => json!(sayi::mkk(a(0), a(1))),
        "dueDateForMonth" => json!(sayi::due_date_for_month(a(0), a(1), a(2))),
        "dueDateForMonthKey" => json!(sayi::due_date_for_month_key(&js::string(a(0)), a(1))),
        "prd" => sayi::prd(&js::string(a(0))),
        "sStr" => json!(temizle::s_str(a(0), n(1) as usize)),
        "sText" => json!(temizle::s_text(a(0), n(1) as usize)),
        "sIcon" => json!(temizle::s_icon(a(0))),
        "sId" => json!(temizle::s_id(a(0))),
        "sColor" => json!(temizle::s_color(a(0))),
        "sNum" => secenek(temizle::s_num(a(0), n(1), n(2))),
        "sDateStr" => json!(temizle::s_date_str(a(0))),
        "sMonthKey" => json!(temizle::s_month_key(a(0))),
        "sanitizeRemote" => temizle::sanitize_remote(
            a(0),
            args.get(1).unwrap_or(&Value::Null),
            args.get(2).unwrap_or(&Value::Null),
            n(3),
        ),
        "remoteSuspicious" => json!(temizle::remote_suspicious(a(0), a(1))),
        "stateRecordCount" => json!(temizle::state_record_count(a(0))),
        "drivePushBlocked" => json!(temizle::drive_push_blocked(a(0), js::dogru(a(1)))),
        "jevErr" => js::sayi(jev::err(n(0))),
        "jevNormCdf" => js::sayi(jev::norm_cdf(n(0))),
        "jevNormSf" => js::sayi(jev::norm_sf(n(0))),
        "jevSum" => js::sayi(jev::toplam(&sayilar(a(0)))),
        "jevMean" => js::sayi(jev::ortalama(&sayilar(a(0)))),
        "jevVariance" => js::sayi(jev::varyans(&sayilar(a(0)), js::sayi_mi(a(1)))),
        "jevStd" => js::sayi(jev::std_sapma(&sayilar(a(0)))),
        "jevMedian" => js::sayi(jev::medyan(&sayilar(a(0)))),
        "jevMad" => js::sayi(jev::mad(&sayilar(a(0)))),
        "jevModifiedZ" => js::sayi(jev::modified_z(&sayilar(a(0)), n(1))),
        "jevLogFact" => js::sayi(jev::log_fact(n(0))),
        "jevPoissonTailGe" => js::sayi(jev::poisson_tail_ge(n(0), n(1))),
        "jevWilsonUpper" => js::sayi(jev::wilson_upper(n(0), n(1), js::sayi_mi(a(2)))),
        "jevWelch" => jev::welch(&sayilar(a(0)), &sayilar(a(1))).unwrap_or(Value::Null),
        "jevClamp01" => secenek(jev::clamp01(a(0))),
        "jevProb01" => secenek(jev::prob01(a(0))),
        "jevSoftmax" => jev::softmax(a(0)),
        "jevLocalAnswer" => jev::local_answer(a(0), a(1)),
        "jevNorm" => json!(jev::norm(a(0))),
        "jevTokens" => json!(jev::tokens(a(0))),
        "gorunum" => gorunum::ciz(&js::string(a(0)), a(1))?,
        "turet" => turet::turet(a(0), a(1), a(2)),
        "aiTaslak" => turet::ai_taslak(a(0), &js::string(a(1)), n(2), a(3)),
        "jevNormalizeAnswers" => jev_mantik::normalize_answers(a(0), a(1)),
        "jevParseLoose" => jev_mantik::parse_loose(&js::string(a(0))),
        "jevExtractAmount" => jev_mantik::extract_amount(a(0)),
        "jevCleanNote" => json!(jev_mantik::clean_note(a(0), a(1))),
        "jevHistoryStats" => jev_mantik::history_stats(a(0), a(1), n(2), &sayilar(a(3)))?,
        "jevKeywordHits" => js::sayi(jev_mantik::keyword_hits(a(0), a(1))?),
        "jevCategoryLogits" => jev_mantik::category_logits(a(0))?,
        "jevScorer" => jev_mantik::skorla(&js::string(a(0)), a(1))?,
        "jevCategoryQuestions" => jev_mantik::category_questions(a(0), a(1))?,
        "jevCategorizeCompose" => jev_mantik::categorize_compose(a(0), a(2), a(3), a(4), n(5)),
        "jevGateState" => jev_mantik::gate_state(a(0))?,
        "jevGateQuestions" => jev_mantik::gate_questions(a(0)),
        "jevComposeGateVerdict" => jev_mantik::compose_gate_verdict(a(0), a(1))?,
        "jevDayList" => Value::Object(jev_mantik::day_list(a(0))?),
        "jevDailySeries" => jev_mantik::daily_series_json(a(0), a(1), n(2), a(3))?,
        "jevScanAnomalies" => jev_mantik::scan_anomalies(a(0), a(2), n(3), n(4))?,
        "jevAnomalyToPrompt" => json!(jev_mantik::anomaly_to_prompt(a(0), a(1), a(2))),
        _ => return Err(format!("bilinmeyen cekirdek fonksiyonu: {ad}")),
    })
}

/// Tum cagrilabilir fonksiyon adlari (JS sarmalayicilari bu listeden kurulur).
pub const FONKSIYONLAR: &[&str] = &[
    "parseNum",
    "mkk",
    "dueDateForMonth",
    "dueDateForMonthKey",
    "prd",
    "sStr",
    "sText",
    "sIcon",
    "sId",
    "sColor",
    "sNum",
    "sDateStr",
    "sMonthKey",
    "sanitizeRemote",
    "remoteSuspicious",
    "stateRecordCount",
    "drivePushBlocked",
    "jevErr",
    "jevNormCdf",
    "jevNormSf",
    "jevSum",
    "jevMean",
    "jevVariance",
    "jevStd",
    "jevMedian",
    "jevMad",
    "jevModifiedZ",
    "jevLogFact",
    "jevPoissonTailGe",
    "jevWilsonUpper",
    "jevWelch",
    "jevClamp01",
    "jevProb01",
    "jevSoftmax",
    "jevLocalAnswer",
    "jevNorm",
    "jevTokens",
    "jevNormalizeAnswers",
    "jevParseLoose",
    "jevExtractAmount",
    "jevCleanNote",
    "jevHistoryStats",
    "jevKeywordHits",
    "jevCategoryLogits",
    "jevScorer",
    "jevCategoryQuestions",
    "jevCategorizeCompose",
    "jevGateState",
    "jevGateQuestions",
    "jevComposeGateVerdict",
    "jevDayList",
    "jevDailySeries",
    "jevScanAnomalies",
    "jevAnomalyToPrompt",
    "gorunum",
    "turet",
    "aiTaslak",
];

// ─── WASM disa aktarimi ───

/// `n` baytlik tampon ayirir (JS bu tampona girdi yazar).
#[unsafe(no_mangle)]
pub extern "C" fn pk_ayir(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// `pk_ayir` / `pk_cagir` tamponunu birakir.
///
/// # Safety
/// `p`, `pk_ayir(n)` ya da `pk_cagir` sonucundan gelmeli ve bir kez birakilmali.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pk_birak(p: *mut u8, n: usize) {
    if !p.is_null() {
        drop(unsafe { Vec::from_raw_parts(p, 0, n.max(1)) });
    }
}

/// Girdi: `{"ad": "...", "args": [...]}` (UTF-8 JSON). Cikti: `{"ok": deger}` ya da `{"hata": "..."}`.
/// Donus: `(isaretci << 32) | uzunluk` (cikti tamponu `pk_birak` ile birakilir).
///
/// # Safety
/// `p`/`n`, JS'in `pk_ayir` ile ayirip doldurdugu tampon olmali.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pk_cagir(p: *const u8, n: usize) -> u64 {
    let girdi = unsafe { std::slice::from_raw_parts(p, n) };
    let cikti = match serde_json::from_slice::<Value>(girdi) {
        Ok(v) => {
            let ad = v["ad"].as_str().unwrap_or_default();
            let args = v["args"].as_array().cloned().unwrap_or_default();
            match cagir(ad, &args) {
                Ok(s) => json!({"ok": s}),
                Err(e) => json!({"hata": e}),
            }
        }
        Err(e) => json!({"hata": format!("gecersiz JSON: {e}")}),
    };
    let mut b = serde_json::to_vec(&cikti)
        .unwrap_or_default()
        .into_boxed_slice();
    let (ptr, len) = (b.as_mut_ptr(), b.len());
    std::mem::forget(b);
    ((ptr as u64) << 32) | len as u64
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn her_fonksiyon_cagrilabilir() {
        // Bos argumanla JS de istisna atabilir (ör. `state.cats`); yalniz "bilinmeyen" olmamali.
        for ad in FONKSIYONLAR {
            if let Err(e) = cagir(ad, &[]) {
                assert!(!e.starts_with("bilinmeyen"), "{ad}: {e}");
            }
        }
        assert!(cagir("yok", &[]).is_err());
    }
}

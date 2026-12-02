//! Tutar okuma (`parseNum`) ve ay/tarih yardimcilari (`mkk`, `dueDateForMonth`, `prd`).

use serde_json::{Value, json};

use crate::js::{self, number, sayi, string};

/// JS `parseInt(x, 10)`.
pub fn parse_int(v: Option<&Value>) -> f64 {
    let s = string(v);
    let s = js::kirp(&s);
    let (isaret, govde) = match s.as_bytes().first() {
        Some(b'-') => (-1.0, &s[1..]),
        Some(b'+') => (1.0, &s[1..]),
        _ => (1.0, s),
    };
    let rakam: String = govde.chars().take_while(char::is_ascii_digit).collect();
    if rakam.is_empty() {
        return f64::NAN;
    }
    isaret * rakam.parse::<f64>().unwrap_or(f64::NAN)
}

/// "1.234,56" (TR) ve "1,234.56" (EN) bicimlerinin ikisini de okur; okunamazsa `NaN`.
///
/// Ayirici tek ve 3 hane varsa binlik kabul edilir; "0.500" gibi tam kismi 0 olan deger ondalik.
pub fn parse_num(girdi: Option<&Value>) -> f64 {
    if let Some(x) = js::sayi_mi(girdi) {
        return if x.is_finite() { x } else { f64::NAN };
    }
    if js::bos_mu(girdi) {
        return f64::NAN;
    }
    let ham = string(girdi);
    let s = js::kirp(&ham);
    if s.is_empty() {
        return f64::NAN;
    }
    let mut s: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
        .collect();
    if s.is_empty() || matches!(s.as_str(), "-" | "-." | "-,") {
        return f64::NAN;
    }
    let son_virgul = s.rfind(',');
    let son_nokta = s.rfind('.');
    match (son_virgul, son_nokta) {
        (Some(v), Some(n)) => {
            if v > n {
                s = s.replace('.', "").replacen(',', ".", 1);
            } else {
                s = s.replace(',', "");
            }
        }
        _ => {
            let ayirici = if son_virgul.is_some() {
                Some(',')
            } else if son_nokta.is_some() {
                Some('.')
            } else {
                None
            };
            if let Some(a) = ayirici {
                let parcalar: Vec<&str> = s.split(a).collect();
                let tam = parcalar[0].replacen('-', "", 1);
                let son = parcalar[parcalar.len() - 1];
                let binlik = parcalar.len() > 1
                    && (parcalar.len() > 2 || (son.len() == 3 && !tam.is_empty() && tam != "0"));
                if binlik {
                    s = parcalar.concat();
                } else if parcalar.len() == 2 {
                    s = format!("{}.{}", parcalar[0], parcalar[1]);
                }
            }
        }
    }
    js::parse_float(&s)
}

fn iki_hane(x: f64) -> String {
    let m = js::sayi_metni(x);
    if js::uzunluk(&m) < 2 {
        format!("0{m}")
    } else {
        m
    }
}

/// `y-MM` ay anahtari (`m` 0 tabanli).
pub fn mkk(y: Option<&Value>, m: Option<&Value>) -> String {
    format!("{}-{}", string(y), iki_hane(number(m) + 1.0))
}

/// JS `new Date(y, m + 1, 0).getDate()`: ayin gun sayisi (ay tasmasi normalize edilir).
pub fn ay_gun_sayisi(y: f64, m: f64) -> f64 {
    if !y.is_finite() || !m.is_finite() {
        return f64::NAN;
    }
    let toplam = y.trunc() * 12.0 + m.trunc();
    let yil = (toplam / 12.0).floor() as i64;
    let ay = toplam.rem_euclid(12.0) as u32 + 1;
    let artik = (yil % 4 == 0 && yil % 100 != 0) || yil % 400 == 0;
    match ay {
        2 if artik => 29.0,
        2 => 28.0,
        4 | 6 | 9 | 11 => 30.0,
        _ => 31.0,
    }
}

/// Ayin `day`. gunu (ay sonuna kirpilir): `y-MM-DD`.
pub fn due_date_for_month(y: Option<&Value>, m: Option<&Value>, day: Option<&Value>) -> String {
    let (yn, mn) = (number(y), number(m));
    let en_cok = ay_gun_sayisi(yn, mn);
    let g = parse_int(day);
    let g = if g.is_nan() || g == 0.0 { 1.0 } else { g };
    let gun = js::min(en_cok, js::max(1.0, g));
    format!("{}-{}-{}", string(y), iki_hane(mn + 1.0), iki_hane(gun))
}

/// `due_date_for_month`, `y-MM` anahtariyla.
pub fn due_date_for_month_key(mk: &str, day: Option<&Value>) -> String {
    let p: Vec<&str> = mk.split('-').collect();
    let y = number(p.first().map(|s| Value::String(s.to_string())).as_ref());
    let m = number(p.get(1).map(|s| Value::String(s.to_string())).as_ref()) - 1.0;
    due_date_for_month(Some(&sayi(y)), Some(&sayi(m)), day)
}

/// `y-MM-DD` -> `{y, m (0 tabanli), d}`.
pub fn prd(s: &str) -> Value {
    let p: Vec<&str> = s.split('-').collect();
    let al = |i: usize| match p.get(i) {
        Some(x) => number(Some(&Value::String(x.to_string()))),
        None => f64::NAN,
    };
    json!({"y": sayi(al(0)), "m": sayi(al(1) - 1.0), "d": sayi(al(2))})
}

#[cfg(test)]
mod testler {
    use super::*;

    fn pn(s: &str) -> f64 {
        parse_num(Some(&json!(s)))
    }

    #[test]
    fn parse_num_python_testleri() {
        assert_eq!(pn("1.234,56"), 1234.56);
        assert_eq!(pn("1,234.56"), 1234.56);
        assert_eq!(pn("850"), 850.0);
        assert_eq!(pn("12,50"), 12.5);
        assert_eq!(pn("0.500"), 0.5);
        assert_eq!(pn("₺ 1.200"), 1200.0);
        assert!(pn("abc").is_nan() && pn("").is_nan() && pn("-").is_nan());
        assert_eq!(parse_num(Some(&json!(42.5))), 42.5);
        assert_eq!(pn("1.234.567"), 1234567.0);
        assert_eq!(pn("-1,5"), -1.5);
    }

    #[test]
    fn tarih_yardimcilari() {
        assert_eq!(mkk(Some(&json!(2026)), Some(&json!(0))), "2026-01");
        assert_eq!(
            due_date_for_month(Some(&json!(2026)), Some(&json!(1)), Some(&json!(31))),
            "2026-02-28"
        );
        assert_eq!(
            due_date_for_month(Some(&json!(2024)), Some(&json!(1)), Some(&json!("31"))),
            "2024-02-29"
        );
        assert_eq!(
            due_date_for_month(Some(&json!(2026)), Some(&json!(3)), Some(&json!(0))),
            "2026-04-01"
        );
        assert_eq!(
            due_date_for_month_key("2026-12", Some(&json!(15))),
            "2026-12-15"
        );
        assert_eq!(prd("2026-03-09"), json!({"y": 2026, "m": 2, "d": 9}));
    }
}

//! Uygulama kabugu (App'in donus agaci): baslik, demo uyarisi, ozet kartlari, bugunun kategorisi,
//! geri al bildirimi ve alt sekme cubugu.
//!
//! Yuvalar (JS): `ayarlar` (ayarlar paneli), `harcama`/`borc`/`butce`/`ozet` (etkin sekme; kendi Rust
//! gorunumu ile cizilir, her biri ayri konumda),
//! `aiAsk` ve `aiPre` (AI pencereleri).

use super::{M, e, eger, h, liste, para, sj, sjv, t, yuva};
use crate::js;
use serde_json::{Value, json};

fn d(tr: bool, a: &str, b: &str) -> Value {
    json!(if tr { a } else { b })
}

/// Senkron rozetinin aciklamasi, rengi ve simgesi (eski JS ile ayni durum tablosu).
fn senkron_rozeti(m: M, tr: bool) -> Value {
    let s = m.s("syncStatus");
    let baslik = match s {
        "ok" => d(tr, "Drive ile senkron", "In sync with Drive"),
        "syncing" => d(tr, "Senkronize ediliyor…", "Syncing…"),
        "offline" => d(
            tr,
            "Çevrimdışı — bağlantı gelince devam",
            "Offline — will resume",
        ),
        "unauth" => d(tr, "Token hatalı", "Bad token"),
        "conflict" => d(
            tr,
            "Uzak veri şüpheli — ayarlardan onayla",
            "Remote data suspicious — confirm in settings",
        ),
        _ => d(tr, "Beklemede", "Idle"),
    };
    let hata = s == "unauth" || s == "error";
    let (arka, cizgi, renk) = if s == "ok" {
        (
            "rgba(6,255,165,0.12)",
            "rgba(6,255,165,0.3)",
            "var(--green)",
        )
    } else if s == "syncing" {
        (
            "rgba(59,130,246,0.12)",
            "rgba(59,130,246,0.3)",
            "var(--blue2)",
        )
    } else if hata {
        (
            "rgba(255,68,102,0.12)",
            "rgba(255,68,102,0.3)",
            "var(--red)",
        )
    } else {
        (
            "rgba(245,158,11,0.12)",
            "rgba(245,158,11,0.3)",
            "var(--amber)",
        )
    };
    let simge = match s {
        "ok" => "✓",
        "syncing" => "⟳",
        "unauth" | "error" | "conflict" => "⚠",
        _ => "☁",
    };
    let yazi = match s {
        "ok" => d(tr, "Senkron", "Sync"),
        "syncing" => d(tr, "Eşitleniyor", "Syncing"),
        "unauth" => json!("Token?"),
        "conflict" => d(tr, "Onay?", "Confirm?"),
        _ => d(tr, "Çevrimdışı", "Offline"),
    };
    e(
        "div",
        sjv(
            r##"{"title":"¤0","style":{"display":"flex","alignItems":"center","gap":4,"padding":"4px 8px","borderRadius":999,"background":"¤1","border":"¤2","fontSize":10,"fontWeight":700,"color":"¤3"}}"##,
            vec![
                baslik,
                json!(arka),
                json!(format!("1px solid {cizgi}")),
                json!(renk),
            ],
        ),
        vec![
            e(
                "span",
                sjv(
                    r##"{"style":{"fontSize":12,"lineHeight":1,"display":"inline-block","animation":"¤0"}}"##,
                    vec![json!(if s == "syncing" {
                        "spin 0.9s linear infinite"
                    } else {
                        "none"
                    })],
                ),
                vec![json!(simge)],
            ),
            e("span", json!({}), vec![yazi]),
        ],
    )
}

fn baslik(m: M, tr: bool) -> Value {
    let dk = m.b("dk");
    let mn = m.d("MN");
    let ay = m.n("month");
    let ay_adi = if ay >= 0.0 && ay.fract() == 0.0 {
        mn.get(ay as usize)
            .map_or("undefined".into(), |x| js::string(Some(x)))
    } else {
        "undefined".into()
    };
    let tarih = format!(
        "{} {ay_adi} {}",
        js::sayi_metni(m.n("today")),
        js::sayi_metni(m.n("year"))
    );
    let kare = r##"{"onClick":"¤0","style":{"width":36,"height":36,"borderRadius":10,"background":"var(--card)","border":"1px solid var(--border)","display":"flex","alignItems":"center","justifyContent":"center","fontSize":15,"color":"¤1"}}"##;
    e(
        "div",
        sj(r##"{"style":{"padding":"52px 20px 16px","position":"relative"}}"##),
        vec![e(
            "div",
            sj(
                r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"flex-start"}}"##,
            ),
            vec![
                e(
                    "div",
                    json!({}),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"display":"flex","alignItems":"center","gap":10,"marginBottom":4}}"##,
                            ),
                            vec![
                                e(
                                    "div",
                                    sj(
                                        r##"{"style":{"width":40,"height":40,"borderRadius":12,"background":"linear-gradient(135deg,#3b82f6,#8b5cf6)","display":"flex","alignItems":"center","justifyContent":"center","fontSize":20,"boxShadow":"0 4px 20px rgba(59,130,246,0.4)"}}"##,
                                    ),
                                    vec![json!("💸")],
                                ),
                                e(
                                    "h1",
                                    sj(
                                        r##"{"style":{"fontSize":22,"fontWeight":800,"letterSpacing":"-0.02em"}}"##,
                                    ),
                                    vec![json!("Para Kontrol")],
                                ),
                            ],
                        ),
                        e(
                            "p",
                            sj(
                                r##"{"style":{"fontSize":12,"color":"var(--sub)","paddingLeft":2,"fontWeight":500}}"##,
                            ),
                            vec![json!(tarih)],
                        ),
                        e(
                            "p",
                            sj(
                                r##"{"style":{"fontSize":12,"color":"var(--sub)","paddingLeft":2,"fontWeight":600,"marginTop":6,"letterSpacing":"0.01em"}}"##,
                            ),
                            vec![d(
                                tr,
                                "Tutarı yaz, kategori seç, kaydet.",
                                "Type amount, choose category, save.",
                            )],
                        ),
                    ],
                ),
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","gap":8,"alignItems":"center","paddingTop":4}}"##,
                    ),
                    vec![
                        if m.b("driveUrl") {
                            senkron_rozeti(m, tr)
                        } else {
                            Value::Null
                        },
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"width":44,"height":26,"borderRadius":13,"background":"¤1","position":"relative","border":"1px solid var(--border)","cursor":"pointer"}}"##,
                                vec![
                                    h("toggleTheme", vec![]),
                                    json!(if dk {
                                        "rgba(255,255,255,0.1)"
                                    } else {
                                        "rgba(0,0,0,0.1)"
                                    }),
                                ],
                            ),
                            vec![e(
                                "div",
                                sjv(
                                    r##"{"style":{"width":20,"height":20,"borderRadius":10,"background":"¤0","position":"absolute","top":2,"left":"¤1","transition":"left 0.25s cubic-bezier(0.34,1.56,0.64,1)","display":"flex","alignItems":"center","justifyContent":"center","fontSize":11,"boxShadow":"0 2px 8px rgba(0,0,0,0.3)"}}"##,
                                    vec![
                                        json!(if dk { "rgba(59,130,246,0.9)" } else { "#fff" }),
                                        json!(if dk { 2 } else { 20 }),
                                    ],
                                ),
                                vec![json!(if dk { "🌙" } else { "☀️" })],
                            )],
                        ),
                        e(
                            "button",
                            sjv(kare, vec![h("toggleSet", vec![]), json!("var(--sub)")]),
                            vec![json!("⚙️")],
                        ),
                        e(
                            "button",
                            sjv(kare, vec![h("resetAll", vec![]), json!("var(--dim)")]),
                            vec![json!("🗑️")],
                        ),
                    ],
                ),
            ],
        )],
    )
}

fn demo_uyarisi(tr: bool) -> Value {
    e(
        "div",
        sj(
            r##"{"style":{"margin":"0 16px 16px","padding":"12px 14px","borderRadius":"var(--radius-sm)","background":"rgba(245,158,11,0.08)","border":"1px solid rgba(245,158,11,0.25)","display":"flex","alignItems":"center","gap":10}}"##,
        ),
        vec![
            e(
                "span",
                sj(r##"{"style":{"fontSize":16}}"##),
                vec![json!("🧪")],
            ),
            e(
                "div",
                sj(
                    r##"{"style":{"flex":1,"fontSize":11,"color":"var(--amber)","lineHeight":1.45,"fontWeight":600}}"##,
                ),
                vec![d(
                    tr,
                    "Şu an örnek (demo) veriler gösteriliyor. İlk kendi kaydını eklediğinde harcama/gelir/borç/bütçe örnekleri otomatik temizlenir; kategori ayarların korunur.",
                    "Demo data is showing. As soon as you add your first own record, the sample expenses/income/debts/budgets are cleared automatically; your category settings are kept.",
                )],
            ),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"7px 11px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(245,158,11,0.35)","background":"rgba(245,158,11,0.12)","color":"var(--amber)","fontSize":11,"fontWeight":700,"cursor":"pointer","flexShrink":0}}"##,
                    vec![h("clearDemo", vec![])],
                ),
                vec![d(tr, "Temizle", "Clear")],
            ),
        ],
    )
}

fn ozet_kartlari(m: M, tr: bool) -> Value {
    let kart = |arka: &str, golge: &str, etiket: Value, deger: Value| {
        e(
            "div",
            sjv(
                r##"{"className":"stat-card","style":{"background":"¤0","boxShadow":"¤1"}}"##,
                vec![json!(arka), json!(golge)],
            ),
            vec![
                e(
                    "span",
                    sj(
                        r##"{"style":{"fontSize":10,"opacity":0.82,"fontWeight":800,"letterSpacing":"0.04em","textTransform":"uppercase"}}"##,
                    ),
                    vec![etiket],
                ),
                e(
                    "span",
                    sj(r##"{"className":"num","style":{"fontSize":16,"fontWeight":800}}"##),
                    vec![deger],
                ),
            ],
        )
    };
    let gelir_var = m.n("cIn") > 0.0;
    e(
        "div",
        sj(
            r##"{"style":{"display":"grid","gridTemplateColumns":"1fr 1fr 1fr","gap":10,"padding":"0 16px","marginBottom":16}}"##,
        ),
        vec![
            kart(
                "linear-gradient(135deg,#1d4ed8,#4f46e5)",
                "0 8px 32px rgba(59,130,246,0.35)",
                d(tr, "Bugün Harcanan", "Today's Spending"),
                para(m.v("tT")),
            ),
            kart(
                "linear-gradient(135deg,#059669,#0d9488)",
                "0 8px 32px rgba(6,255,165,0.2)",
                d(tr, "Bu Ay Harcanan", "This Month's Spending"),
                para(m.v("cSp")),
            ),
            kart(
                "linear-gradient(135deg,#7c3aed,#be185d)",
                "0 8px 32px rgba(168,85,247,0.3)",
                if gelir_var {
                    d(tr, "Kalan Bütçe", "Remaining Budget")
                } else {
                    d(tr, "Toplam Borç", "Total Debt")
                },
                if gelir_var {
                    para(m.v("rem"))
                } else {
                    para(m.v("tD"))
                },
            ),
        ],
    )
}

fn bugun_kategori(m: M, tr: bool) -> Value {
    let tc = m.m("todayTopCat");
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px","marginBottom":14}}"##),
        vec![e(
            "div",
            sj(
                r##"{"className":"glass-sm","style":{"padding":"10px 14px","display":"flex","justifyContent":"space-between","alignItems":"center","background":"rgba(59,130,246,0.08)","borderColor":"rgba(59,130,246,0.18)"}}"##,
            ),
            vec![
                e(
                    "span",
                    sj(r##"{"style":{"fontSize":12,"fontWeight":700,"color":"var(--blue2)"}}"##),
                    vec![
                        d(tr, "Bugün en çok: ", "Top today: "),
                        json!(format!(
                            "{} {}",
                            js::string(Some(tc.v("icon"))),
                            js::string(Some(tc.v("label")))
                        )),
                    ],
                ),
                e(
                    "span",
                    sj(r##"{"className":"num num-sm","style":{"color":"var(--sub)"}}"##),
                    vec![para(tc.v("amount"))],
                ),
            ],
        )],
    )
}

fn geri_al(m: M, tr: bool) -> Value {
    let u = m.m("undo");
    let yazi = if u.b("note") {
        u.v("note").clone()
    } else {
        u.v("label").clone()
    };
    e(
        "div",
        sj(r##"{"style":{"position":"fixed","left":16,"right":16,"bottom":92,"zIndex":120}}"##),
        vec![e(
            "div",
            sj(
                r##"{"className":"glass","style":{"maxWidth":448,"margin":"0 auto","padding":"12px 14px","display":"flex","alignItems":"center","gap":10,"borderColor":"rgba(245,158,11,0.24)","background":"rgba(15,23,42,0.92)"}}"##,
            ),
            vec![
                e(
                    "div",
                    sj(r##"{"style":{"fontSize":16}}"##),
                    vec![json!("↩")],
                ),
                e(
                    "div",
                    sj(r##"{"style":{"flex":1,"minWidth":0}}"##),
                    vec![
                        e(
                            "p",
                            sj(
                                r##"{"style":{"fontSize":12,"fontWeight":700,"color":"var(--txt)"}}"##,
                            ),
                            vec![d(tr, "Harcama silindi.", "Expense deleted.")],
                        ),
                        e(
                            "p",
                            sj(r##"{"style":{"fontSize":10,"color":"var(--sub)"}}"##),
                            vec![yazi],
                        ),
                    ],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"padding":"8px 12px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#f59e0b,#f97316)","color":"#fff","fontSize":11,"fontWeight":800,"cursor":"pointer"}}"##,
                        vec![h("undoDel", vec![])],
                    ),
                    vec![d(tr, "Geri Al", "Undo")],
                ),
            ],
        )],
    )
}

fn sekme_cubugu(m: M) -> Value {
    let dk = m.b("dk");
    let tab = m.s("tab");
    let butce_uyari = m.b("budgetAlert");
    let anomali = m.n("anomalyCount") > 0.0;
    let sicak = m.n("highCount") > 0.0;
    let sekmeler = [
        ("harcama", "tab_exp", "✏️"),
        ("borc", "tab_debts", "💳"),
        ("butce", "tab_budget", "📊"),
        ("ozet", "tab_summary", "📈"),
    ];
    let dugmeler: Vec<Value> = sekmeler.iter().map(|&(id, lk, i)| {
        let act = tab == id;
        let rozet = (id == "butce" && butce_uyari && !act) || (id == "ozet" && anomali && !act);
        let rozet_sicak = id == "ozet" && sicak;
        e("button", sjv(r##"{"key":"¤0","onClick":"¤1","className":"¤2"}"##, vec![json!(id), h("setTab", vec![json!(id)]), json!(if act { "tab-btn active" } else { "tab-btn" })]), vec![
            e("div", sj(r##"{"style":{"position":"relative","display":"inline-flex","alignItems":"center","justifyContent":"center"}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":18}}"##), vec![json!(i)]),
                eger(rozet, || e("span", sjv(r##"{"className":"notif-dot","style":{"position":"absolute","top":-2,"right":-6,"background":"¤0","boxShadow":"¤1"}}"##, vec![
                    json!(if rozet_sicak { "var(--red)" } else { "var(--amber)" }),
                    json!(format!("0 0 6px {}", if rozet_sicak { "var(--redglow)" } else { "rgba(245,158,11,0.45)" })),
                ]), vec![])),
            ]),
            e("span", json!({}), vec![t(lk)]),
        ])
    }).collect();
    e(
        "div",
        sjv(
            r##"{"style":{"position":"fixed","bottom":0,"left":0,"right":0,"padding":"12px 16px 16px","zIndex":100,"background":"¤0"}}"##,
            vec![json!(if dk {
                "linear-gradient(to top, rgba(7,9,15,0.98) 60%, rgba(7,9,15,0) 100%)"
            } else {
                "linear-gradient(to top, rgba(240,237,232,0.98) 60%, rgba(240,237,232,0) 100%)"
            })],
        ),
        vec![e(
            "div",
            sj(r##"{"className":"tabbar","style":{"maxWidth":448,"margin":"0 auto"}}"##),
            vec![liste(dugmeler)],
        )],
    )
}

/// Uygulama kabugu.
pub fn kabuk(m: M) -> Value {
    let tr = m.s("lang") == "tr";
    e(
        "div",
        sj(
            r##"{"style":{"maxWidth":480,"margin":"0 auto","minHeight":"100vh","paddingBottom":88}}"##,
        ),
        vec![
            baslik(m, tr),
            eger(m.b("demo"), || demo_uyarisi(tr)),
            yuva("ayarlar", vec![]),
            ozet_kartlari(m, tr),
            eger(js::dogru(Some(m.v("todayTopCat"))), || {
                bugun_kategori(m, tr)
            }),
            // Her sekme ayri konumda (eski yapi): sekme degisince React eski DOM'u yeniden kullanmaz.
            yuva("harcama", vec![]),
            yuva("borc", vec![]),
            yuva("butce", vec![]),
            yuva("ozet", vec![]),
            eger(js::dogru(Some(m.v("undo"))), || geri_al(m, tr)),
            yuva("aiAsk", vec![]),
            yuva("aiPre", vec![]),
            sekme_cubugu(m),
        ],
    )
}

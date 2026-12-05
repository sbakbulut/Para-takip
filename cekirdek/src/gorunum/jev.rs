//! Jev panelleri: anlik risk kapisi, kategori onerisi ve ozet anomali karti
//! (eski `jevGateUi` / `jevSuggestUi` / `jevAnomalyCard` htm bloklarinin birebir karsiligi).
//! Anomali metinleri (`jevAnomalyText`, `Intl` kullanir) JS modelinde hazirlanir.

use super::{M, e, eger, h, k, liste, para, sj, sjv};
use crate::js;
use serde_json::{Value, json};

fn d(tr: bool, a: &str, b: &str) -> Value {
    json!(if tr { a } else { b })
}

fn yuvarla(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn yuzde(x: f64) -> Value {
    js::sayi(yuvarla(x * 100.0))
}

/// `jevReasonLines`: sebep kodlarindan yerel metinler (en fazla 3).
fn sebep_satirlari(v: M, tr: bool) -> Vec<Value> {
    let mut out = Vec::new();
    for kod in v.d("reasons") {
        let s = match kod.as_str().unwrap_or("") {
            "over_budget" => k(vec![
                d(tr, "Butceyi ", "Exceeds the budget by "),
                para(v.v("deficitAmount")),
                d(tr, " asiyor.", "."),
            ]),
            "near_limit" => {
                let p = yuzde(v.n("budgetUsedRatio"));
                if tr {
                    k(vec![json!("Kategori butcesinin %"), p, json!("'inde.")])
                } else {
                    k(vec![json!("At "), p, json!("% of the category budget.")])
                }
            }
            "projection_over" => k(vec![
                d(tr, "Bu hizla ay sonu ", "At this pace month-end is "),
                para(v.v("projectedMonthEnd")),
                d(tr, " olur (butce ", " (budget "),
                para(v.v("budget")),
                json!(")."),
            ]),
            "model_veto" => d(
                tr,
                "Jev bu harcamanin butceye sigmadigini dusunuyor.",
                "Jev judges this does not fit the budget.",
            ),
            "likely_recurring" => {
                let p = yuzde(v.n("repeatRisk"));
                if tr {
                    k(vec![json!("Tekrarlayan odeme gibi (%"), p, json!(").")])
                } else {
                    k(vec![json!("Looks recurring ("), p, json!("%).")])
                }
            }
            "non_essential" => d(
                tr,
                "Zorunlu bir harcama gibi gorunmuyor.",
                "Does not look like an essential expense.",
            ),
            "no_budget" => d(
                tr,
                "Bu kategoride butce tanimli degil; aylik gelire gore bakildi.",
                "No budget set for this category; judged against monthly income.",
            ),
            _ => continue,
        };
        out.push(s);
    }
    out.truncate(3);
    out
}

/// MODUL 1 — anlik risk kapisi (`jevGateVerdict`).
pub fn kapi(m: M) -> Value {
    let v = m.m("verdict");
    if !v.0.is_object() {
        return Value::Null;
    }
    let tr = m.s("lang") == "tr";
    let seviye = v.s("riskLevel");
    let kotu = seviye == "breach";
    let uyari = seviye == "strain" || seviye == "watch";
    if !kotu && !uyari && v.d("reasons").is_empty() {
        return Value::Null;
    }
    let satirlar = sebep_satirlari(v, tr);
    let sec = |a: &'static str, b: &'static str, c: &'static str| {
        json!(if kotu {
            a
        } else if uyari {
            b
        } else {
            c
        })
    };
    let renk = sec("var(--red)", "var(--amber)", "var(--green)");
    let baslik = if kotu {
        d(tr, "BUTCENI ASIYOR", "OVER BUDGET")
    } else if uyari {
        d(tr, "BUTCEYI ZORLUYOR", "STRAINING THE BUDGET")
    } else {
        d(tr, "BUTCE ICINDE", "WITHIN BUDGET")
    };
    let kaynak = if v.s("source") == "code" {
        d(tr, "yerel kural", "local rule")
    } else {
        json!("jev")
    };
    let guven = v.n("confidence");
    let etiket = if guven > 0.0 {
        k(vec![kaynak, json!(" "), yuzde(guven), json!("%")])
    } else {
        kaynak
    };
    let oran_ham = v.n("budgetUsedRatio");
    let oran = js::max(0.0, js::min(1.0, oran_ham));
    let cubuk = sec(
        "linear-gradient(90deg,#ff4466,#ff8da1)",
        "linear-gradient(90deg,#f59e0b,#fbbf24)",
        "linear-gradient(90deg,#06ffa5,#00d084)",
    );
    e(
        "div",
        sjv(
            r##"{"style":{"padding":"10px 12px","borderRadius":"var(--radius-sm)","marginBottom":14,"background":"¤0","border":"¤1"}}"##,
            vec![
                sec(
                    "rgba(255,68,102,0.10)",
                    "rgba(245,158,11,0.10)",
                    "rgba(6,255,165,0.06)",
                ),
                sec(
                    "1px solid rgba(255,68,102,0.3)",
                    "1px solid rgba(245,158,11,0.28)",
                    "1px solid rgba(6,255,165,0.22)",
                ),
            ],
        ),
        vec![
            e(
                "div",
                sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8}}"##),
                vec![
                    e(
                        "span",
                        sjv(
                            r##"{"style":{"width":24,"height":24,"borderRadius":12,"display":"flex","alignItems":"center","justifyContent":"center","fontSize":12,"flexShrink":0,"background":"¤0"}}"##,
                            vec![sec(
                                "rgba(255,68,102,0.14)",
                                "rgba(245,158,11,0.14)",
                                "rgba(6,255,165,0.10)",
                            )],
                        ),
                        vec![sec("⛔", "⚠️", "✓")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"flex":1,"minWidth":0}}"##),
                        vec![
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"fontSize":8,"fontWeight":800,"color":"var(--dim)","letterSpacing":"0.1em","textTransform":"uppercase"}}"##,
                                ),
                                vec![d(tr, "⚡ Jev anlik analiz", "⚡ Jev live analysis")],
                            ),
                            e(
                                "div",
                                sjv(
                                    r##"{"style":{"fontSize":11,"fontWeight":800,"color":"¤0","letterSpacing":"0.02em","marginTop":2}}"##,
                                    vec![renk],
                                ),
                                vec![baslik],
                            ),
                        ],
                    ),
                    e(
                        "span",
                        sj(
                            r##"{"style":{"fontSize":8,"fontWeight":700,"color":"var(--dim)","fontFamily":"var(--mono)","border":"1px solid var(--border)","borderRadius":999,"padding":"2px 6px","flexShrink":0}}"##,
                        ),
                        vec![etiket],
                    ),
                ],
            ),
            eger(v.n("budget") > 0.0, || {
                e(
                    "div",
                    sj(r##"{"style":{"marginTop":8}}"##),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"height":5,"borderRadius":3,"background":"rgba(255,255,255,0.07)","overflow":"hidden"}}"##,
                            ),
                            vec![e(
                                "div",
                                sjv(
                                    r##"{"style":{"height":"100%","width":"¤0","borderRadius":3,"background":"¤1","transition":"width 0.35s ease"}}"##,
                                    vec![
                                        json!(format!("{}%", js::to_fixed(oran * 100.0, 1))),
                                        cubuk,
                                    ],
                                ),
                                vec![],
                            )],
                        ),
                        e(
                            "div",
                            sj(
                                r##"{"style":{"display":"flex","justifyContent":"space-between","marginTop":4,"fontSize":9,"color":"var(--dim)","fontFamily":"var(--mono)","fontWeight":700}}"##,
                            ),
                            vec![
                                e(
                                    "span",
                                    json!({}),
                                    vec![k(vec![
                                        para(v.v("spentAfter")),
                                        json!(" / "),
                                        para(v.v("budget")),
                                    ])],
                                ),
                                e(
                                    "span",
                                    json!({}),
                                    vec![k(vec![json!("%"), yuzde(oran_ham)])],
                                ),
                            ],
                        ),
                    ],
                )
            }),
            eger(!satirlar.is_empty(), || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"fontSize":10,"color":"var(--sub)","lineHeight":1.55,"marginTop":7}}"##,
                    ),
                    vec![liste(
                        satirlar
                            .into_iter()
                            .take(2)
                            .enumerate()
                            .map(|(i, s)| {
                                e(
                                    "div",
                                    json!({"key": format!("jgr{i}")}),
                                    vec![json!("• "), s],
                                )
                            })
                            .collect(),
                    )],
                )
            }),
            eger(kotu, || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"fontSize":9,"color":"var(--dim)","marginTop":5,"lineHeight":1.4}}"##,
                    ),
                    vec![d(
                        tr,
                        "Yine de ekleyebilirsin — bu yalnizca bir uyari.",
                        "You can still add it — this is only a warning.",
                    )],
                )
            }),
        ],
    )
}

/// MODUL 2 — nottan kategori onerisi.
pub fn oneri(m: M) -> Value {
    let s = m.m("sug");
    if !s.0.is_object() {
        return Value::Null;
    }
    let tutar_var = !js::bos_mu(Some(s.v("amount")));
    if !s.b("category") && !tutar_var {
        return Value::Null;
    }
    let tr = m.s("lang") == "tr";
    let yuz = yuzde(s.n("confidence"));
    let elle = s.b("requiresManualReview");
    let renk = if elle { "var(--amber)" } else { "var(--blue2)" };
    let vurgu = if elle {
        "rgba(245,158,11,"
    } else {
        "rgba(59,130,246,"
    };
    let kat = m.m("cat");
    let kat_metni = if kat.0.is_object() {
        k(vec![
            kat.v("icon").clone(),
            json!(" "),
            kat.v("label").clone(),
        ])
    } else {
        d(tr, "Kategori belirsiz", "Category unclear")
    };
    e(
        "div",
        sjv(
            r##"{"style":{"padding":"10px 12px","borderRadius":"var(--radius-sm)","marginBottom":8,"background":"¤0","border":"¤1"}}"##,
            vec![
                json!(format!("{vurgu}0.08)")),
                json!(format!("1px solid {vurgu}0.25)")),
            ],
        ),
        vec![e(
            "div",
            sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8}}"##),
            vec![
                e(
                    "span",
                    sjv(
                        r##"{"style":{"width":24,"height":24,"borderRadius":12,"display":"flex","alignItems":"center","justifyContent":"center","fontSize":12,"flexShrink":0,"background":"¤0"}}"##,
                        vec![json!(format!("{vurgu}0.14)"))],
                    ),
                    vec![json!(if elle { "🤔" } else { "🪄" })],
                ),
                e(
                    "div",
                    sj(r##"{"style":{"flex":1,"minWidth":0}}"##),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"fontSize":8,"fontWeight":800,"color":"var(--dim)","letterSpacing":"0.1em","textTransform":"uppercase"}}"##,
                            ),
                            vec![d(
                                tr,
                                "🏷️ Jev kategori onerisi",
                                "🏷️ Jev category suggestion",
                            )],
                        ),
                        e(
                            "div",
                            sjv(
                                r##"{"style":{"fontSize":11,"fontWeight":800,"color":"¤0","marginTop":2,"overflow":"hidden","textOverflow":"ellipsis","whiteSpace":"nowrap"}}"##,
                                vec![json!(renk)],
                            ),
                            vec![
                                kat_metni,
                                if tutar_var {
                                    e(
                                        "span",
                                        sj(
                                            r##"{"style":{"color":"var(--sub)","fontWeight":700}}"##,
                                        ),
                                        vec![json!(" · "), para(s.v("amount"))],
                                    )
                                } else {
                                    Value::Null
                                },
                            ],
                        ),
                        e(
                            "div",
                            sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","marginTop":1}}"##),
                            vec![
                                if elle {
                                    d(
                                        tr,
                                        "Jev emin degil — kontrol et",
                                        "Jev is not confident — review",
                                    )
                                } else {
                                    d(tr, "Notundan cikardi", "Extracted from your note")
                                },
                                json!(if s.s("engine") == "typesafe" {
                                    " · Jev API"
                                } else {
                                    ""
                                }),
                                k(vec![json!(" · %"), yuz]),
                            ],
                        ),
                    ],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"padding":"7px 11px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#3b82f6,#6366f1)","color":"#fff","fontSize":10,"fontWeight":800,"cursor":"pointer","flexShrink":0}}"##,
                        vec![h("jevFill", vec![])],
                    ),
                    vec![d(tr, "Doldur", "Fill")],
                ),
                eger(m.b("typesafe"), || {
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","title":"¤1","style":{"padding":"7px 9px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":700,"cursor":"pointer","flexShrink":0}}"##,
                            vec![
                                h("jevRefine", vec![]),
                                d(tr, "Jev API ile tekrar sor", "Ask Jev API again"),
                            ],
                        ),
                        vec![json!("↻")],
                    )
                }),
            ],
        )],
    )
}

/// MODUL 3 — ozet sekmesindeki anomali karti.
pub fn anomali(m: M) -> Value {
    let liste_a = m.dm("anomalies");
    if liste_a.is_empty() {
        return Value::Null;
    }
    let tr = m.s("lang") == "tr";
    let sicak = m.n("highCount") > 0.0;
    let sec = |a: &'static str, b: &'static str| json!(if sicak { a } else { b });
    let n = liste_a.len();
    let satirlar: Vec<Value> = liste_a
        .iter()
        .take(4)
        .enumerate()
        .map(|(i, a)| {
            e(
                "div",
                sjv(
                    r##"{"key":"¤0","style":{"display":"flex","alignItems":"flex-start","gap":9,"padding":"10px 11px","borderRadius":"var(--radius-sm)","background":"var(--card2)","border":"1px solid var(--border)","marginBottom":6}}"##,
                    vec![a.v("id").clone()],
                ),
                vec![
                    e("span", sj(r##"{"style":{"fontSize":15,"lineHeight":"1.3"}}"##), vec![a.v("icon").clone()]),
                    e(
                        "div",
                        sj(r##"{"style":{"flex":1,"minWidth":0}}"##),
                        vec![
                            e(
                                "div",
                                sjv(
                                    r##"{"style":{"fontSize":11,"fontWeight":800,"color":"¤0","lineHeight":1.4}}"##,
                                    vec![a.v("color").clone()],
                                ),
                                vec![a.v("title").clone()],
                            ),
                            e(
                                "div",
                                sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","lineHeight":1.5,"marginTop":2}}"##),
                                vec![a.v("detail").clone()],
                            ),
                            e(
                                "div",
                                sj(r##"{"style":{"display":"flex","gap":6,"marginTop":7,"flexWrap":"wrap"}}"##),
                                vec![
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","style":{"padding":"5px 9px","borderRadius":999,"border":"1px solid rgba(168,85,247,0.32)","background":"rgba(168,85,247,0.10)","color":"#d8b4fe","fontSize":10,"fontWeight":800,"cursor":"pointer"}}"##,
                                            vec![h("jevAskAnom", vec![json!(i)])],
                                        ),
                                        vec![d(tr, "DeepSeek'e sor", "Ask DeepSeek")],
                                    ),
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","style":{"padding":"5px 9px","borderRadius":999,"border":"1px solid var(--border)","background":"var(--card)","color":"var(--sub)","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                            vec![h("jevDismiss", vec![json!(i)])],
                                        ),
                                        vec![d(tr, "Gordum", "Dismiss")],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        })
        .collect();
    e(
        "div",
        sjv(
            r##"{"className":"glass","style":{"padding":16,"marginBottom":16,"borderColor":"¤0","background":"¤1"}}"##,
            vec![
                sec("rgba(255,68,102,0.24)", "rgba(245,158,11,0.22)"),
                sec(
                    "linear-gradient(145deg,rgba(255,68,102,0.07),rgba(255,255,255,0.02))",
                    "linear-gradient(145deg,rgba(245,158,11,0.06),rgba(255,255,255,0.02))",
                ),
            ],
        ),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","alignItems":"center","gap":8,"marginBottom":10}}"##,
                ),
                vec![
                    e(
                        "span",
                        sj(r##"{"style":{"fontSize":18}}"##),
                        vec![json!("🛰️")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"flex":1}}"##),
                        vec![
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"fontSize":13,"fontWeight":800,"color":"var(--txt)"}}"##,
                                ),
                                vec![d(tr, "Jev Arka Plan Taramasi", "Jev Background Scan")],
                            ),
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"fontSize":9,"color":"var(--dim)","marginTop":1}}"##,
                                ),
                                vec![d(
                                    tr,
                                    "Olasilik testleriyle bulunan sapmalar",
                                    "Deviations found by probability tests",
                                )],
                            ),
                        ],
                    ),
                    e(
                        "span",
                        sjv(
                            r##"{"style":{"fontSize":11,"fontWeight":800,"padding":"3px 9px","borderRadius":999,"background":"¤0","color":"¤1"}}"##,
                            vec![
                                sec("rgba(255,68,102,0.16)", "rgba(245,158,11,0.16)"),
                                sec("var(--red)", "var(--amber)"),
                            ],
                        ),
                        vec![json!(n)],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","title":"¤1","style":{"padding":"6px 8px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":11,"cursor":"pointer"}}"##,
                            vec![h("jevScan", vec![]), d(tr, "Yeniden tara", "Rescan")],
                        ),
                        vec![json!("↻")],
                    ),
                ],
            ),
            liste(satirlar),
            eger(n > 4, || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"fontSize":10,"color":"var(--dim)","textAlign":"center","paddingTop":2}}"##,
                    ),
                    vec![k(vec![
                        json!("+"),
                        json!(n - 4),
                        d(tr, " tane daha", " more"),
                    ])],
                )
            }),
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginTop":8}}"##,
                ),
                vec![
                    e(
                        "span",
                        sj(r##"{"style":{"fontSize":9,"color":"var(--dim)"}}"##),
                        vec![d(
                            tr,
                            "Anomali = istatistiksel sapma, kesin hata degil.",
                            "Anomaly = statistical deviation, not a confirmed error.",
                        )],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"padding":"4px 8px","borderRadius":999,"border":"none","background":"none","color":"var(--dim)","fontSize":9,"fontWeight":700,"cursor":"pointer","textDecoration":"underline"}}"##,
                            vec![h("jevClear", vec![])],
                        ),
                        vec![d(tr, "Tumunu temizle", "Clear all")],
                    ),
                ],
            ),
        ],
    )
}

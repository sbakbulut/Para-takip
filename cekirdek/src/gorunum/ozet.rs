//! Ozet sekmesi gorunumu (eski `tab==="ozet"` htm blogunun birebir karsiligi).
//!
//! Bu surumde (v13.5): ay gezinme, ozet kartlari, canli AI paneli, akilli ozet, AI taslak karti
//! ve gunluk limit karti Rust'ta. Grafikler ve sonraki bolumler `ozetGrafik` yuvasinda (JS).
//! Tarih/saat bicimleri (`toLocaleTimeString`, `toLocaleString`) JS'ten hazir metin gelir.

use super::{M, e, eger, h, k, liste, para, sj, sjv, t, yuva};
use crate::js;
use serde_json::{Value, json};

/// Dil secimi: `lang==="tr" ? a : b`.
fn d<'a>(tr: bool, a: &'a str, b: &'a str) -> Value {
    json!(if tr { a } else { b })
}

/// JS `Math.round`.
fn yuvarla(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// JS metin birlestirme icin sayi/metin.
fn metin(v: &Value) -> Value {
    json!(js::string(Some(v)))
}

const BASLIK: &str = r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--sub)","letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":"¤0"}}"##;

fn baslik(alt: i64, ic: Value) -> Value {
    e("p", sjv(BASLIK, vec![json!(alt)]), vec![ic])
}

fn ay_gezinme(m: M) -> Value {
    let avm = m.d("avM");
    let vmk = m.v("vMK");
    let idx = avm.iter().position(|x| x == vmk).map_or(-1, |i| i as i64);
    let son = idx == 0;
    let mn = m.d("MN");
    let vm = m.m("vm");
    let ay = vm.n("m");
    let ay_adi = if ay >= 0.0 && ay.fract() == 0.0 {
        mn.get(ay as usize)
            .map_or("undefined".into(), |x| js::string(Some(x)))
    } else {
        "undefined".into()
    };
    let ok = r##"{"onClick":"¤0","style":{"width":34,"height":34,"borderRadius":8,"background":"var(--card)","border":"1px solid var(--border)","color":"var(--sub)","fontSize":14,"display":"flex","alignItems":"center","justifyContent":"center","cursor":"pointer"}}"##;
    let mut ileri = sjv(ok, vec![h("ozNext", vec![])]);
    if let Some(o) = ileri.as_object_mut() {
        if let Some(s) = o.get_mut("style").and_then(Value::as_object_mut) {
            s.insert("opacity".into(), json!(if son { 0.2 } else { 1.0 }));
        }
        o.insert("disabled".into(), json!(son));
    }
    e(
        "div",
        sj(
            r##"{"style":{"display":"flex","alignItems":"center","justifyContent":"center","gap":12,"marginBottom":16}}"##,
        ),
        vec![
            e(
                "button",
                sjv(ok, vec![h("ozPrev", vec![])]),
                vec![json!("◀")],
            ),
            e(
                "span",
                sj(r##"{"style":{"fontSize":17,"fontWeight":800,"letterSpacing":"-0.02em"}}"##),
                vec![json!(format!("{ay_adi} {}", js::string(Some(vm.v("y")))))],
            ),
            e("button", ileri, vec![json!("▶")]),
        ],
    )
}

fn kartlar(m: M) -> Value {
    let m_in = m.n("mIn");
    let tm = m.n("tM");
    let fark = m_in - tm;
    let tire = || json!("—");
    let gunluk = if m.n("mExLen") > 0.0 {
        let bol = if m.b("isCM") {
            m.n("today")
        } else {
            m.n("dim")
        };
        para(&js::sayi(tm / bol))
    } else {
        tire()
    };
    let ogeler = [
        (
            "s_income",
            if m_in > 0.0 { para(m.v("mIn")) } else { tire() },
            "var(--green)",
            "var(--greenglow)",
        ),
        ("s_expense", para(m.v("tM")), "var(--red)", "var(--redglow)"),
        (
            "s_remaining",
            if m_in > 0.0 {
                para(&js::sayi(fark))
            } else {
                tire()
            },
            if fark >= 0.0 {
                "var(--green)"
            } else {
                "var(--red)"
            },
            if fark >= 0.0 {
                "var(--greenglow)"
            } else {
                "var(--redglow)"
            },
        ),
        ("s_daily", gunluk, "var(--amber)", "rgba(245,158,11,0.3)"),
    ];
    e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"1fr 1fr","gap":8,"marginBottom":16}}"##), vec![liste(ogeler.into_iter().map(|(l, v, col, glow)| {
        e("div", sjv(r##"{"key":"¤0","className":"glass","style":{"padding":16,"display":"flex","flexDirection":"column","gap":5}}"##, vec![json!(l)]), vec![
            e("span", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":700,"letterSpacing":"0.06em","textTransform":"uppercase"}}"##), vec![t(l)]),
            e("span", sjv(r##"{"className":"num num-md","style":{"color":"¤0","textShadow":"¤1"}}"##, vec![json!(col), json!(format!("0 0 16px {glow}"))]), vec![v]),
        ])
    }).collect())])
}

fn canli_ai(m: M, tr: bool) -> Value {
    let yuk = m.b("aiLoading");
    let hata = m.v("aiErr");
    let canli = m.v("aiLive");
    let imlec = if yuk { "wait" } else { "pointer" };
    let opak = if yuk { 0.6 } else { 1.0 };
    e(
        "div",
        sj(
            r##"{"style":{"marginBottom":14,"padding":14,"borderRadius":"var(--radius-sm)","background":"linear-gradient(145deg,rgba(168,85,247,0.10),rgba(59,130,246,0.08))","border":"1px solid rgba(168,85,247,0.22)"}}"##,
        ),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":10,"flexWrap":"wrap","gap":8}}"##,
                ),
                vec![
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8}}"##),
                        vec![
                            e(
                                "span",
                                sj(r##"{"style":{"fontSize":14}}"##),
                                vec![json!("🤖")],
                            ),
                            e(
                                "span",
                                sj(
                                    r##"{"style":{"fontSize":12,"fontWeight":800,"color":"var(--txt)"}}"##,
                                ),
                                vec![d(
                                    tr,
                                    "DeepSeek V4.1 Flash Canlı Yorum",
                                    "DeepSeek V4.1 Flash Live Insight",
                                )],
                            ),
                            e(
                                "span",
                                sj(
                                    r##"{"style":{"fontSize":9,"fontWeight":800,"padding":"3px 7px","borderRadius":999,"background":"rgba(168,85,247,0.18)","border":"1px solid rgba(168,85,247,0.32)","color":"#d8b4fe","letterSpacing":"0.04em"}}"##,
                                ),
                                vec![json!("LIVE")],
                            ),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":6}}"##),
                        vec![
                            e(
                                "button",
                                sjv(
                                    r##"{"disabled":"¤0","onClick":"¤1","style":{"padding":"8px 11px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(168,85,247,0.32)","background":"¤2","color":"#fff","fontSize":11,"fontWeight":800,"cursor":"¤3","opacity":"¤4"}}"##,
                                    vec![
                                        json!(yuk),
                                        h("regenAi", vec![]),
                                        json!(if yuk {
                                            "var(--card2)"
                                        } else {
                                            "linear-gradient(135deg,#a855f7,#6366f1)"
                                        }),
                                        json!(imlec),
                                        json!(opak),
                                    ],
                                ),
                                vec![if yuk {
                                    d(tr, "Yorumlanıyor…", "Thinking…")
                                } else {
                                    d(tr, "🪄 AI ile Yorumla", "🪄 Analyze with AI")
                                }],
                            ),
                            e(
                                "button",
                                sjv(
                                    r##"{"disabled":"¤0","onClick":"¤1","style":{"padding":"8px 11px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(59,130,246,0.32)","background":"linear-gradient(135deg,#3b82f6,#2563eb)","color":"#fff","fontSize":11,"fontWeight":800,"cursor":"¤2","opacity":"¤3"}}"##,
                                    vec![json!(yuk), h("askAi", vec![]), json!(imlec), json!(opak)],
                                ),
                                vec![json!("💬 "), d(tr, "AI'ya Sor", "Ask AI")],
                            ),
                        ],
                    ),
                ],
            ),
            if js::dogru(Some(hata)) {
                e(
                    "div",
                    sj(
                        r##"{"style":{"padding":"10px 12px","borderRadius":8,"background":"rgba(255,68,102,0.10)","border":"1px solid rgba(255,68,102,0.24)","color":"var(--red)","fontSize":11,"marginBottom":10,"lineHeight":1.5}}"##,
                    ),
                    vec![
                        e("strong", json!({}), vec![d(tr, "Hata:", "Error:")]),
                        json!(" "),
                        hata.clone(),
                        e(
                            "div",
                            sj(r##"{"style":{"marginTop":6,"fontSize":10,"color":"var(--sub)"}}"##),
                            vec![d(
                                tr,
                                "İpucu: Sayfayı yenilemeyi veya birkaç saniye sonra tekrar denemeyi dene.",
                                "Tip: try refreshing the page or waiting a few seconds.",
                            )],
                        ),
                    ],
                )
            } else {
                hata.clone()
            },
            eger(yuk, || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","alignItems":"center","gap":8,"padding":"10px 12px","borderRadius":8,"background":"rgba(168,85,247,0.08)","border":"1px solid rgba(168,85,247,0.18)","fontSize":11,"color":"var(--sub)"}}"##,
                    ),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"width":14,"height":14,"borderRadius":7,"border":"2px solid rgba(168,85,247,0.3)","borderTopColor":"#a855f7","animation":"spin 0.8s linear infinite"}}"##,
                            ),
                            vec![],
                        ),
                        d(
                            tr,
                            "DeepSeek V4.1 Flash düşünüyor…",
                            "DeepSeek V4.1 Flash is thinking…",
                        ),
                    ],
                )
            }),
            eger(js::dogru(Some(canli)) && !yuk, || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"padding":"12px 14px","borderRadius":"var(--radius-sm)","background":"rgba(255,255,255,0.04)","border":"1px solid rgba(255,255,255,0.06)"}}"##,
                    ),
                    vec![
                        e(
                            "p",
                            sj(
                                r##"{"style":{"fontSize":13,"lineHeight":1.7,"color":"var(--txt)","whiteSpace":"pre-wrap","marginBottom":8}}"##,
                            ),
                            vec![canli.get("text").cloned().unwrap_or(Value::Null)],
                        ),
                        e(
                            "p",
                            sj(
                                r##"{"style":{"fontSize":9,"color":"var(--dim)","fontWeight":600}}"##,
                            ),
                            vec![
                                d(tr, "Son güncelleme: ", "Last updated: "),
                                m.v("aiLiveTime").clone(),
                            ],
                        ),
                    ],
                )
            }),
            eger(
                !js::dogru(Some(canli)) && !yuk && !js::dogru(Some(hata)),
                || {
                    e(
                        "div",
                        sj(
                            r##"{"style":{"padding":"10px 12px","borderRadius":8,"background":"rgba(255,255,255,0.03)","border":"1px dashed var(--border)","fontSize":11,"color":"var(--sub)","lineHeight":1.5}}"##,
                        ),
                        vec![d(
                            tr,
                            "AI ile Yorumla butonuna basarak DeepSeek V4.1 Flash'e bu ayın harcamalarını yorumlatabilir, ya da AI'ya Sor ile serbest soru sorabilirsin.",
                            "Hit Analyze with AI to get a live DeepSeek V4.1 Flash reading, or Ask AI for any free-form question.",
                        )],
                    )
                },
            ),
        ],
    )
}

/// `monthlyInsights` metinleri (eski JS ile ayni kurallar).
fn icgoru_metinleri(mi: M, tr: bool) -> [Value; 4] {
    let s = |x: &str| json!(x);
    let lbl = |o: M| json!(js::string(Some(o.v("label"))));
    let fmut = |x: f64| para(&js::sayi(x.abs()));
    let pct = if mi.v("deltaPct").is_null() {
        json!("null")
    } else {
        k(vec![
            json!({"$y": js::sayi(mi.n("deltaPct").abs()), "o": {"maximumFractionDigits": 1}}),
            s("%"),
        ])
    };
    let da = mi.n("deltaAmount");
    let durum = if mi.n("previousTotal") > 0.0 {
        if da > 0.0 {
            if tr {
                k(vec![
                    s("Bu ay harcama geçen aya göre "),
                    fmut(da),
                    s(" ("),
                    pct,
                    s(") arttı."),
                ])
            } else {
                k(vec![
                    s("Spending is up "),
                    fmut(da),
                    s(" ("),
                    pct,
                    s(") versus last month."),
                ])
            }
        } else if da < 0.0 {
            if tr {
                k(vec![
                    s("Bu ay harcama geçen aya göre "),
                    fmut(da),
                    s(" ("),
                    pct,
                    s(") azaldı."),
                ])
            } else {
                k(vec![
                    s("Spending is down "),
                    fmut(da),
                    s(" ("),
                    pct,
                    s(") versus last month."),
                ])
            }
        } else {
            d(
                tr,
                "Bu ay harcama geçen ayla aynı seviyede.",
                "Spending is flat versus last month.",
            )
        }
    } else {
        d(
            tr,
            "Bu ay için kayıt var, önceki ay kıyası henüz oluşmadı.",
            "This month has data, but there is not enough previous-month history yet.",
        )
    };
    let tg = mi.m("topGrowth");
    let tc = mi.m("topCurrent");
    let kategori = if js::dogru(Some(tg.0)) {
        if tr {
            k(vec![
                s("En çok yükselen kategori "),
                lbl(tg),
                s("; artış "),
                para(tg.v("change")),
                s("."),
            ])
        } else {
            k(vec![
                s("The fastest-growing category is "),
                lbl(tg),
                s(" with an increase of "),
                para(tg.v("change")),
                s("."),
            ])
        }
    } else if js::dogru(Some(tc.0)) {
        if tr {
            k(vec![
                s("Bu ay en büyük pay "),
                lbl(tc),
                s(" kategorisinde."),
            ])
        } else {
            k(vec![
                s("The largest share this month is in "),
                lbl(tc),
                s("."),
            ])
        }
    } else {
        d(
            tr,
            "Kategori bazlı belirgin bir hareket görünmüyor.",
            "There is no strong category movement yet.",
        )
    };
    let an = mi.m("anomaly");
    let td = mi.m("topDay");
    let dikkat = if js::dogru(Some(an.0)) {
        let ad = if an.b("note") {
            metin(an.v("note"))
        } else {
            lbl(an)
        };
        if tr {
            k(vec![
                s("Dikkat çeken tekil harcama: "),
                ad,
                s(" için "),
                para(an.v("amount")),
                s("."),
            ])
        } else {
            k(vec![
                s("Notable one-off expense: "),
                ad,
                s(" for "),
                para(an.v("amount")),
                s("."),
            ])
        }
    } else if js::dogru(Some(td.0)) {
        if tr {
            k(vec![
                s("En yoğun gün "),
                metin(td.v("day")),
                s(". gün; toplam "),
                para(td.v("amount")),
                s(" harcandı."),
            ])
        } else {
            k(vec![
                s("The busiest day was day "),
                metin(td.v("day")),
                s(" with "),
                para(td.v("amount")),
                s(" spent."),
            ])
        }
    } else {
        d(
            tr,
            "Bu ay dikkat çeken olağandışı büyük bir harcama görünmüyor.",
            "No unusually large single expense stands out this month.",
        )
    };
    let br = mi.m("budgetRisk");
    let br_var = js::dogru(Some(br.0));
    let oneri = if mi.n("recurringShare") >= 0.45 && mi.n("recurringTotal") > 0.0 {
        let y = js::sayi_metni(yuvarla(mi.n("recurringShare") * 100.0));
        json!(if tr {
            format!(
                "Tekrarlayan harcamalar toplam giderin %{y} kadarını oluşturuyor; ilk kontrol edilecek alan burası."
            )
        } else {
            format!(
                "Recurring expenses make up about {y}% of spending; this is the first area to review."
            )
        })
    } else if br_var && br.n("ratio") > 1.0 {
        let l = js::string(Some(br.v("label")));
        json!(if tr {
            format!("{l} limiti aşıldı; ilk kısılacak alan olarak burayı düşün.")
        } else {
            format!("The {l} budget is over limit; this is the first place to tighten.")
        })
    } else if br_var && br.n("ratio") >= 0.85 {
        let l = js::string(Some(br.v("label")));
        json!(if tr {
            format!("{l} limiti kritik seviyeye geldi; ay bitmeden kontrol etmek iyi olur.")
        } else {
            format!(
                "The {l} budget is close to its limit; it is worth controlling before month-end."
            )
        })
    } else if js::dogru(Some(tg.0)) && tg.n("change") > 0.0 {
        let l = js::string(Some(tg.v("label")));
        json!(if tr {
            format!(
                "Hızlı tasarruf için önce {l} kategorisini kontrol etmek en etkili adım görünüyor."
            )
        } else {
            format!("For a quick saving win, start by reviewing {l}.")
        })
    } else {
        d(
            tr,
            "Harcama temposu dengeli görünüyor; aynı çizgiyi korumak yeterli.",
            "Spending looks balanced; keeping the same pace is enough.",
        )
    };
    [durum, kategori, dikkat, oneri]
}

fn akilli_ozet(m: M, tr: bool) -> Value {
    let mi = m.m("mi");
    let n = js::sayi_metni(m.n("aiSig"));
    let [durum, kategori, dikkat, oneri] = icgoru_metinleri(mi, tr);
    let ogeler = [
        (d(tr, "Genel Durum", "Overall"), durum, "var(--blue2)"),
        (
            d(tr, "Kategori Hareketi", "Category Move"),
            kategori,
            "var(--purple)",
        ),
        (d(tr, "Dikkat Çeken", "Notable"), dikkat, "var(--amber)"),
        (
            d(tr, "İlk Öneri", "First Recommendation"),
            oneri,
            "var(--green)",
        ),
    ];
    e("div", sj(r##"{"className":"glass","style":{"padding":18,"marginBottom":16,"borderColor":"rgba(59,130,246,0.18)","background":"linear-gradient(180deg,rgba(59,130,246,0.08),rgba(255,255,255,0.03))"}}"##), vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"flex-start","gap":12,"marginBottom":14}}"##), vec![
            e("div", json!({}), vec![
                e("p", sj(r##"{"style":{"fontSize":14,"fontWeight":800,"marginBottom":4}}"##), vec![d(tr, "Akıllı Özet", "Smart Summary")]),
                e("p", sj(r##"{"style":{"fontSize":11,"color":"var(--sub)","lineHeight":1.45}}"##), vec![json!(if tr { format!("AI yorumuna temel olacak {n} içgörü hazır.") } else { format!("There are {n} core insights ready for AI analysis.") })]),
            ]),
            e("span", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--blue2)","background":"rgba(59,130,246,0.12)","border":"1px solid rgba(59,130,246,0.2)","padding":"4px 8px","borderRadius":999,"letterSpacing":"0.04em","textTransform":"uppercase"}}"##), vec![json!(format!("{n} {}", if tr { "sinyal" } else { "signals" }))]),
        ]),
        e("div", sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":10}}"##), vec![liste(ogeler.into_iter().map(|(ttl, txt, col)| {
            e("div", sjv(r##"{"key":"¤0","style":{"padding":"10px 12px","borderRadius":"var(--radius-sm)","background":"var(--card2)","border":"1px solid var(--border)"}}"##, vec![ttl.clone()]), vec![
                e("p", sjv(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"¤0","letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":4}}"##, vec![json!(col)]), vec![ttl]),
                e("p", sj(r##"{"style":{"fontSize":12,"lineHeight":1.5,"color":"var(--txt)"}}"##), vec![txt]),
            ])
        }).collect())]),
    ])
}

const DUGME_KUCUK: &str = r##"{"onClick":"¤0","style":{"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--txt)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##;

fn ai_taslak(m: M, tr: bool) -> Value {
    let dr = m.m("draft");
    let prompt = m.v("prompt");
    let kayitli = m.dm("savedAi");
    let rozet = r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--sub)","letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":"¤0"}}"##;
    e("div", sj(r##"{"className":"glass","style":{"padding":18,"marginBottom":16,"borderColor":"rgba(6,255,165,0.14)","background":"linear-gradient(145deg,rgba(6,255,165,0.08),rgba(59,130,246,0.06) 52%,rgba(255,255,255,0.03))","boxShadow":"0 18px 40px rgba(6,255,165,0.06), 0 0 0 1px rgba(255,255,255,0.02) inset"}}"##), vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"flex-start","gap":12,"marginBottom":14}}"##), vec![
            e("div", json!({}), vec![
                e("span", sj(r##"{"style":{"display":"inline-flex","alignItems":"center","gap":6,"padding":"5px 9px","borderRadius":999,"background":"rgba(6,255,165,0.1)","border":"1px solid rgba(6,255,165,0.14)","fontSize":10,"fontWeight":800,"color":"var(--green)","letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":10}}"##), vec![d(tr, "AI İçgörü", "AI Insight")]),
                e("p", sj(r##"{"style":{"fontSize":18,"fontWeight":800,"letterSpacing":"-0.03em","marginBottom":6}}"##), vec![d(tr, "Bu Ayın AI Yorumu", "AI Reading for This Month")]),
                e("p", sj(r##"{"style":{"fontSize":12,"color":"var(--sub)","lineHeight":1.6,"maxWidth":280}}"##), vec![dr.v("headline").clone()]),
            ]),
            e("div", sj(r##"{"style":{"display":"flex","flexDirection":"column","alignItems":"flex-end","gap":6}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--green)","background":"rgba(6,255,165,0.1)","border":"1px solid rgba(6,255,165,0.18)","padding":"4px 8px","borderRadius":999,"letterSpacing":"0.04em","textTransform":"uppercase"}}"##), vec![d(tr, "Hazır Taslak", "Draft Ready")]),
                e("span", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--txt)","background":"rgba(255,255,255,0.05)","padding":"5px 8px","borderRadius":999,"border":"1px solid var(--border)"}}"##), vec![dr.v("modeLabel").clone()]),
            ]),
        ]),
        e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"1.3fr 0.7fr","gap":10,"marginBottom":12}}"##), vec![
            e("div", sj(r##"{"style":{"padding":"14px 15px","borderRadius":"var(--radius-sm)","background":"rgba(255,255,255,0.04)","border":"1px solid rgba(255,255,255,0.06)"}}"##), vec![
                e("p", sjv(rozet, vec![json!(7)]), vec![d(tr, "Kısa Bakış", "Quick Read")]),
                e("p", sj(r##"{"style":{"fontSize":13,"lineHeight":1.65,"color":"var(--txt)"}}"##), vec![dr.v("summary").clone()]),
            ]),
            e("div", sj(r##"{"style":{"display":"grid","gap":8}}"##), vec![
                e("div", sj(r##"{"style":{"padding":"12px 13px","borderRadius":"var(--radius-sm)","background":"rgba(6,255,165,0.08)","border":"1px solid rgba(6,255,165,0.14)"}}"##), vec![
                    e("p", sjv(rozet, vec![json!(5)]), vec![d(tr, "Sinyal", "Signals")]),
                    e("p", sj(r##"{"className":"num","style":{"fontSize":16,"color":"var(--green)"}}"##), vec![m.v("aiSig").clone()]),
                ]),
                e("div", sj(r##"{"style":{"padding":"12px 13px","borderRadius":"var(--radius-sm)","background":"rgba(59,130,246,0.08)","border":"1px solid rgba(59,130,246,0.14)"}}"##), vec![
                    e("p", sjv(rozet, vec![json!(5)]), vec![d(tr, "Mod", "Mode")]),
                    e("p", sj(r##"{"style":{"fontSize":11,"fontWeight":800,"color":"var(--txt)","lineHeight":1.4}}"##), vec![dr.v("modeLabel").clone()]),
                ]),
            ]),
        ]),
        e("div", sj(r##"{"style":{"display":"flex","flexWrap":"wrap","gap":8,"marginBottom":12}}"##), vec![
            e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"9px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(6,255,165,0.18)","background":"linear-gradient(135deg,rgba(6,255,165,0.14),rgba(6,255,165,0.05))","color":"var(--green)","fontSize":11,"fontWeight":800,"cursor":"pointer"}}"##, vec![h("aiVer", vec![])]), vec![d(tr, "Yorumu Yenile", "Refresh Reading")]),
            e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"9px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(59,130,246,0.18)","background":"linear-gradient(135deg,rgba(59,130,246,0.14),rgba(59,130,246,0.05))","color":"var(--blue2)","fontSize":11,"fontWeight":800,"cursor":"pointer"}}"##, vec![h("saveAiSnap", vec![])]), vec![d(tr, "Not Olarak Kaydet", "Save as Note")]),
            e("button", sjv(DUGME_KUCUK, vec![h("togglePrompt", vec![])]), vec![if m.b("showAiPrompt") { d(tr, "Promptu Gizle", "Hide Prompt") } else { d(tr, "Promptu Gör", "Show Prompt") }]),
            e("button", sjv(DUGME_KUCUK, vec![h("copyPrompt", vec![])]), vec![d(tr, "Promptu Kopyala", "Copy Prompt")]),
        ]),
        e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","justifyContent":"space-between","gap":10,"marginBottom":8}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--sub)","letterSpacing":"0.05em","textTransform":"uppercase"}}"##), vec![d(tr, "Öne Çıkanlar", "Key Points")]),
            e("p", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)"}}"##), vec![d(tr, "Kısa ve net yorum", "Short and clear reading")]),
        ]),
        e("div", sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8,"marginBottom":12}}"##), vec![liste(dr.d("bullets").iter().enumerate().map(|(i, metin)| {
            e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","gap":10,"alignItems":"flex-start","padding":"10px 12px","borderRadius":"var(--radius-sm)","background":"var(--card2)","border":"1px solid var(--border)"}}"##, vec![json!(format!("ai_b_{i}"))]), vec![
                e("span", sj(r##"{"style":{"minWidth":22,"height":22,"borderRadius":11,"display":"inline-flex","alignItems":"center","justifyContent":"center","fontSize":11,"fontWeight":800,"color":"#02140f","background":"var(--green)","marginTop":1}}"##), vec![json!(i + 1)]),
                e("p", sj(r##"{"style":{"fontSize":12,"lineHeight":1.5,"color":"var(--txt)"}}"##), vec![metin.clone()]),
            ])
        }).collect())]),
        e("div", sj(r##"{"style":{"marginBottom":12}}"##), vec![
            baslik(8, d(tr, "İlk Adımlar", "Suggested Next Steps")),
            e("div", sj(r##"{"style":{"display":"flex","flexWrap":"wrap","gap":8}}"##), vec![liste(dr.d("actions").iter().enumerate().map(|(i, metin)| {
                e("span", sjv(r##"{"key":"¤0","style":{"display":"inline-flex","alignItems":"center","padding":"9px 11px","borderRadius":999,"background":"rgba(255,255,255,0.05)","border":"1px solid rgba(255,255,255,0.08)","fontSize":11,"fontWeight":700,"color":"var(--txt)"}}"##, vec![json!(format!("ai_a_{i}"))]), vec![metin.clone()])
            }).collect())]),
        ]),
        eger(m.b("showAiPrompt") && js::dogru(Some(prompt)), || e("div", sj(r##"{"style":{"marginTop":12,"padding":"12px 14px","borderRadius":"var(--radius-sm)","background":"#0b1020","border":"1px solid rgba(59,130,246,0.18)"}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--blue2)","letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":8}}"##), vec![d(tr, "AI Prompt Taslağı", "AI Prompt Draft")]),
            e("pre", sj(r##"{"style":{"whiteSpace":"pre-wrap","wordBreak":"break-word","fontSize":11,"lineHeight":1.55,"color":"#dbe7ff","fontFamily":"var(--mono)","maxHeight":240,"overflow":"auto"}}"##), vec![prompt.clone()]),
        ])),
        eger(!kayitli.is_empty(), || e("div", sj(r##"{"style":{"marginTop":12,"display":"flex","flexDirection":"column","gap":8}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"var(--sub)","letterSpacing":"0.05em","textTransform":"uppercase"}}"##), vec![d(tr, "Kaydedilen AI Notları", "Saved AI Notes")]),
            liste(kayitli.iter().map(|it| {
                e("div", sjv(r##"{"key":"¤0","style":{"padding":"12px 14px","borderRadius":"var(--radius-sm)","background":"rgba(255,255,255,0.03)","border":"1px solid var(--border)"}}"##, vec![it.v("id").clone()]), vec![
                    e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"flex-start","gap":10,"marginBottom":8}}"##), vec![
                        e("div", json!({}), vec![
                            e("p", sj(r##"{"style":{"fontSize":12,"fontWeight":800,"color":"var(--txt)","marginBottom":3}}"##), vec![it.v("headline").clone()]),
                            e("p", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)"}}"##), vec![json!(format!("{} • {}", js::string(Some(it.v("tsText"))), js::string(Some(it.v("mode")))))]),
                        ]),
                        e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"5px 8px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.22)","background":"rgba(255,68,102,0.08)","color":"var(--red)","fontSize":10,"fontWeight":800,"cursor":"pointer"}}"##, vec![h("delAiSnap", vec![it.v("id").clone()])]), vec![d(tr, "Sil", "Delete")]),
                    ]),
                    e("p", sj(r##"{"style":{"fontSize":11,"lineHeight":1.55,"color":"var(--sub)"}}"##), vec![it.v("summary").clone()]),
                ])
            }).collect()),
        ])),
    ])
}

fn gunluk_limit(m: M) -> Value {
    let rem = m.n("rem");
    let kalan_gun = m.n("dim") - m.n("today");
    let ust = if rem > 0.0 {
        para(&js::sayi(rem / js::max(1.0, kalan_gun)))
    } else {
        json!(format!("0 {}", js::string(Some(m.v("sym")))))
    };
    e(
        "div",
        sj(
            r##"{"style":{"borderRadius":20,"padding":22,"textAlign":"center","background":"linear-gradient(135deg,#1d4ed8,#4f46e5)","color":"#fff","boxShadow":"0 8px 40px rgba(59,130,246,0.35)","marginBottom":16,"position":"relative","overflow":"hidden"}}"##,
        ),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"position":"absolute","top":-30,"right":-30,"width":120,"height":120,"borderRadius":"50%","background":"rgba(255,255,255,0.05)"}}"##,
                ),
                vec![],
            ),
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":11,"opacity":0.7,"fontWeight":700,"letterSpacing":"0.08em","textTransform":"uppercase","marginBottom":8}}"##,
                ),
                vec![t("daily_limit")],
            ),
            e(
                "p",
                sj(
                    r##"{"className":"num","style":{"fontSize":34,"fontWeight":800,"marginBottom":6}}"##,
                ),
                vec![ust],
            ),
            e(
                "p",
                sj(r##"{"style":{"fontSize":11,"opacity":0.6}}"##),
                vec![k(vec![
                    json!(js::sayi_metni(kalan_gun)),
                    json!(" "),
                    t("days_left"),
                ])],
            ),
        ],
    )
}

/// Ozet sekmesi.
pub fn sekme(m: M) -> Value {
    let tr = m.s("lang") == "tr";
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px"},"className":"fade-in"}"##),
        vec![
            yuva("jevAnomaly", vec![]),
            ay_gezinme(m),
            kartlar(m),
            canli_ai(m, tr),
            eger(js::dogru(Some(m.v("mi"))), || akilli_ozet(m, tr)),
            eger(js::dogru(Some(m.v("draft"))), || ai_taslak(m, tr)),
            eger(m.b("isCM") && m.n("cIn") > 0.0, || gunluk_limit(m)),
            yuva("ozetGrafik", vec![]),
        ],
    )
}

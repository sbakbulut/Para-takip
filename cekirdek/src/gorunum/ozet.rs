//! Ozet sekmesi gorunumu (eski `tab==="ozet"` htm blogunun birebir karsiligi).
//!
//! v13.5: ay gezinme, ozet kartlari, canli AI paneli, akilli ozet, AI taslak karti, gunluk limit.
//! v13.6: nakit akisi, kategori halkasi, gunluk trend, aylik karsilastirma (SVG), yillik ozet, borc durumu.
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
                        e("strong", sj(r##"{}"##), vec![d(tr, "Hata:", "Error:")]),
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
            sjv(
                r##"{"$y":"¤0","o":{"maximumFractionDigits":1}}"##,
                vec![json!(js::sayi(mi.n("deltaPct").abs()))],
            ),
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
            e("div", sj(r##"{}"##), vec![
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
            e("div", sj(r##"{}"##), vec![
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
                        e("div", sj(r##"{}"##), vec![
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
    let mut cocuklar = vec![
        yuva("jevAnomaly", vec![]),
        ay_gezinme(m),
        kartlar(m),
        canli_ai(m, tr),
        eger(js::dogru(Some(m.v("mi"))), || akilli_ozet(m, tr)),
        eger(js::dogru(Some(m.v("draft"))), || ai_taslak(m, tr)),
        eger(m.b("isCM") && m.n("cIn") > 0.0, || gunluk_limit(m)),
    ];
    cocuklar.extend(grafikler(m));
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px"},"className":"fade-in"}"##),
        cocuklar,
    )
}

// ---------------------------------------------------------------------------
// v13.6: grafikler, yillik ozet, borc durumu (eski `ozetGrafik` yuvasi).
// SVG sayilari JS ile ayni islem sirasiyla hesaplanir; React sayiyi `String(n)` ile yazar.
// ---------------------------------------------------------------------------

/// Sayi degeri (SVG ozelligi): JSON sayi, React `String(n)` yapar.
fn n(x: f64) -> Value {
    js::sayi(x)
}

/// JS `a + "," + b` gibi sayi metni.
fn sm(x: f64) -> String {
    js::sayi_metni(x)
}

const BOLUM: &str = r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--sub)","letterSpacing":"0.06em","textTransform":"uppercase","marginBottom":12}}"##;
const VERI_YOK: &str =
    r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"20px 0"}}"##;

fn lejant(renk: &str, golge: &str, etiket: &str) -> Value {
    e(
        "div",
        sj(r##"{"style":{"display":"flex","alignItems":"center","gap":5}}"##),
        vec![
            e(
                "div",
                sjv(
                    r##"{"style":{"width":10,"height":10,"borderRadius":3,"background":"¤0","boxShadow":"¤1"}}"##,
                    vec![json!(renk), json!(golge)],
                ),
                vec![],
            ),
            e(
                "span",
                sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":600}}"##),
                vec![t(etiket)],
            ),
        ],
    )
}

fn nakit_akisi(m: M) -> Value {
    let cf = m.dm("cashflow");
    let (w, hh, pad_l, pad_r, pad_t, pad_b) = (340.0, 160.0, 48.0, 12.0, 16.0, 32.0);
    let c_w = w - pad_l - pad_r;
    let c_h = hh - pad_t - pad_b;
    let mut max_abs: f64 = 0.0;
    for x in &cf {
        if x.n("net").abs() > max_abs {
            max_abs = x.n("net").abs();
        }
    }
    if max_abs == 0.0 {
        max_abs = 1.0;
    }
    let mid_y = pad_t + c_h / 2.0;
    let len = cf.len() as f64;
    let bar_w = js::min((c_w / len) * 0.55, 36.0);
    let y_grid = [
        yuvarla(max_abs),
        yuvarla(max_abs / 2.0),
        0.0,
        -yuvarla(max_abs / 2.0),
        -yuvarla(max_abs),
    ];
    let izgara: Vec<Value> = y_grid.iter().enumerate().map(|(i, &val)| {
        let y = mid_y - (val / max_abs) * (c_h / 2.0);
        let isaret = if val > 0.0 { "+" } else { "" };
        let etiket = if val.abs() >= 1000.0 { format!("{isaret}{}K", sm(yuvarla(val / 1000.0))) } else { format!("{isaret}{}", sm(val)) };
        let sifir = val == 0.0;
        e("g", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("yc{i}"))]), vec![
            e("line", sjv(r##"{"x1":"¤0","y1":"¤1","x2":"¤2","y2":"¤3","stroke":"¤4","stroke-width":"¤5","stroke-dasharray":"¤6"}"##, vec![json!(n(pad_l)), json!(n(y)), json!(n(w - pad_r)), json!(n(y)), json!(if sifir {"rgba(255,255,255,0.15)"} else {"rgba(255,255,255,0.05)"}), json!(if sifir {json!(1.5)} else {json!(1)}), json!(if sifir {""} else {"4,4"})]), vec![]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"end","fill":"var(--dim)","font-size":"8","font-family":"var(--mono)"}"##, vec![json!(n(pad_l - 6.0)), json!(n(y + 3.5))]), vec![json!(etiket)]),
        ])
    }).collect();
    let cubuklar: Vec<Value> = cf.iter().enumerate().map(|(i, x)| {
        let net = x.n("net");
        let cx = pad_l + ((c_w / len) * i as f64) + (c_w / len) / 2.0;
        let pos = net >= 0.0;
        let bar_h = js::max((net / max_abs).abs() * (c_h / 2.0), 2.0);
        let bar_y = if pos { mid_y - bar_h } else { mid_y };
        let deger = if net.abs() >= 1000.0 { json!(format!("{}K", sm(yuvarla(net.abs() / 1000.0)))) } else { sjv(r##"{"$x":"¤0","d":0}"##, vec![json!(n(net.abs()))]) };
        e("g", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("cf{i}"))]), vec![
            e("rect", sjv(r##"{"x":"¤0","y":"¤1","width":"¤2","height":"¤3","rx":"4","fill":"¤4","style":{"filter":"¤5"}}"##, vec![json!(n(cx - bar_w / 2.0)), json!(n(bar_y)), json!(n(bar_w)), json!(n(bar_h)), json!(if pos {"url(#posGrad)"} else {"url(#negGrad)"}), json!(format!("drop-shadow(0 0 6px {})", if pos {"rgba(6,255,165,0.5)"} else {"rgba(255,68,102,0.5)"}))]), vec![]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"middle","fill":"var(--sub)","font-size":"9","font-weight":"600","font-family":"var(--font)"}"##, vec![json!(n(cx)), json!(n(hh - 8.0))]), vec![x.v("label").clone()]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"middle","fill":"¤2","font-size":"8","font-weight":"700","font-family":"var(--mono)"}"##, vec![json!(n(cx)), json!(n(if pos { bar_y - 4.0 } else { bar_y + bar_h + 10.0 })), json!(if pos {"var(--green)"} else {"var(--red)"})]), vec![json!(if net >= 0.0 { "+" } else { "-" }), deger]),
        ])
    }).collect();
    e(
        "div",
        sj(r##"{"style":{"marginBottom":16}}"##),
        vec![
            e("p", sj(BOLUM), vec![t("cashflow")]),
            e(
                "div",
                sj(r##"{"className":"glass","style":{"padding":16}}"##),
                vec![
                    e(
                        "svg",
                        sj(
                            r##"{"width":"100%","viewBox":"0 0 340 160","style":{"overflow":"visible"}}"##,
                        ),
                        vec![
                            e(
                                "defs",
                                sj(r##"{}"##),
                                vec![
                                    e(
                                        "linearGradient",
                                        sj(
                                            r##"{"id":"posGrad","x1":"0","y1":"0","x2":"0","y2":"1"}"##,
                                        ),
                                        vec![
                                            e(
                                                "stop",
                                                sj(r##"{"offset":"0%","stop-color":"#06ffa5"}"##),
                                                vec![],
                                            ),
                                            e(
                                                "stop",
                                                sj(
                                                    r##"{"offset":"100%","stop-color":"#00d084","stop-opacity":"0.6"}"##,
                                                ),
                                                vec![],
                                            ),
                                        ],
                                    ),
                                    e(
                                        "linearGradient",
                                        sj(
                                            r##"{"id":"negGrad","x1":"0","y1":"0","x2":"0","y2":"1"}"##,
                                        ),
                                        vec![
                                            e(
                                                "stop",
                                                sj(
                                                    r##"{"offset":"0%","stop-color":"#ff4466","stop-opacity":"0.7"}"##,
                                                ),
                                                vec![],
                                            ),
                                            e(
                                                "stop",
                                                sj(r##"{"offset":"100%","stop-color":"#ff4466"}"##),
                                                vec![],
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            liste(izgara),
                            liste(cubuklar),
                        ],
                    ),
                    e(
                        "div",
                        sj(
                            r##"{"style":{"display":"flex","gap":16,"justifyContent":"center","marginTop":8}}"##,
                        ),
                        vec![
                            lejant("var(--green)", "0 0 6px var(--greenglow)", "pos_net"),
                            lejant("var(--red)", "0 0 6px var(--redglow)", "neg_net"),
                        ],
                    ),
                ],
            ),
        ],
    )
}

/// Harcamasi olan kategoriler, tutara gore azalan (kararli siralama, JS `sort` gibi).
fn sirali_kategoriler<'a>(m: M<'a>) -> Vec<(M<'a>, f64)> {
    let cto = m.v("cTo");
    let mut l: Vec<(M, f64)> = m
        .dm("cats")
        .into_iter()
        .filter_map(|c| {
            let v = cto.get(js::string(Some(c.v("id"))));
            js::dogru(v).then(|| (c, js::number(v)))
        })
        .collect();
    l.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    l
}

fn halka(m: M) -> Vec<Value> {
    let tm = m.n("tM");
    if tm == 0.0 {
        return vec![e(
            "p",
            sj(
                r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"20px 0"}}"##,
            ),
            vec![t("no_data")],
        )];
    }
    let sirali = sirali_kategoriler(m);
    let r = 52.0;
    let circ = 2.0 * std::f64::consts::PI * r;
    let mut offset = 0.0;
    let halkalar: Vec<Value> = sirali.iter().map(|(c, v)| {
        let pct = v / tm;
        let dash_len = pct * circ;
        let dash_off = -offset * circ;
        offset += pct;
        let renk = js::string(Some(c.v("color")));
        e("circle", sjv(r##"{"key":"¤0","cx":65,"cy":65,"r":52,"fill":"none","stroke":"¤1","stroke-width":"20","stroke-dasharray":"¤2","stroke-dashoffset":"¤3","style":{"transform":"rotate(-90deg)","transformOrigin":"65px 65px","filter":"¤4"}}"##, vec![json!(c.v("id")), json!(c.v("color")), json!(format!("{} {}", sm(dash_len), sm(circ - dash_len))), json!(n(dash_off)), json!(format!("drop-shadow(0 0 4px {renk}88)"))]), vec![])
    }).collect();
    let ad = |c: &M| {
        json!(format!(
            "{} {}",
            js::string(Some(c.v("icon"))),
            js::string(Some(c.v("label")))
        ))
    };
    let ilk6: Vec<Value> = sirali.iter().take(6).map(|(c, v)| {
        let renk = js::string(Some(c.v("color")));
        e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":6}}"##, vec![c.v("id").clone()]), vec![
            e("div", sjv(r##"{"style":{"width":8,"height":8,"borderRadius":3,"background":"¤0","flexShrink":0,"boxShadow":"¤1"}}"##, vec![c.v("color").clone(), json!(format!("0 0 4px {renk}"))]), vec![]),
            e("span", sj(r##"{"style":{"flex":1,"fontSize":11,"fontWeight":600,"overflow":"hidden","textOverflow":"ellipsis","whiteSpace":"nowrap"}}"##), vec![ad(c)]),
            e("span", sj(r##"{"className":"num","style":{"fontSize":10,"color":"var(--sub)"}}"##), vec![k(vec![sjv(r##"{"$x":"¤0","d":0}"##, vec![json!(n((v / tm) * 100.0))]), json!("%")])]),
        ])
    }).collect();
    let tum: Vec<Value> = sirali.iter().map(|(c, v)| {
        let w = (v / tm) * 100.0;
        e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":8,"padding":"8px 0","borderBottom":"1px solid var(--border)"}}"##, vec![c.v("id").clone()]), vec![
            e("div", sjv(r##"{"style":{"width":10,"height":10,"borderRadius":3,"background":"¤0","flexShrink":0}}"##, vec![c.v("color").clone()]), vec![]),
            e("span", sj(r##"{"style":{"flex":1,"fontSize":12,"fontWeight":600}}"##), vec![ad(c)]),
            e("span", sj(r##"{"className":"num num-sm","style":{"color":"var(--sub)"}}"##), vec![para(&n(*v))]),
            e("span", sj(r##"{"className":"num","style":{"fontSize":11,"color":"var(--dim)","width":36,"textAlign":"right","fontWeight":700}}"##), vec![k(vec![sjv(r##"{"$x":"¤0","d":0}"##, vec![json!(n(w))]), json!("%")])]),
        ])
    }).collect();
    vec![e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":16,"marginBottom":16}}"##),
        vec![
            e(
                "div",
                sj(r##"{"style":{"display":"flex","alignItems":"center","gap":16}}"##),
                vec![
                    e(
                        "svg",
                        sj(
                            r##"{"width":"130","height":"130","viewBox":"0 0 130 130","style":{"flexShrink":0}}"##,
                        ),
                        vec![
                            liste(halkalar),
                            e(
                                "circle",
                                sj(r##"{"cx":"65","cy":"65","r":"36","fill":"var(--bg)"}"##),
                                vec![],
                            ),
                            e(
                                "text",
                                sj(
                                    r##"{"x":"65","y":"61","text-anchor":"middle","fill":"var(--txt)","font-size":"13","font-weight":"700","font-family":"var(--mono)"}"##,
                                ),
                                vec![sjv(r##"{"$f":"¤0","p":0}"##, vec![json!(m.v("tM"))])],
                            ),
                            e(
                                "text",
                                sj(
                                    r##"{"x":"65","y":"75","text-anchor":"middle","fill":"var(--sub)","font-size":"8"}"##,
                                ),
                                vec![k(vec![
                                    json!(js::string(Some(m.v("sym")))),
                                    json!(" "),
                                    t("total_lbl"),
                                ])],
                            ),
                        ],
                    ),
                    e(
                        "div",
                        sj(
                            r##"{"style":{"flex":1,"display":"flex","flexDirection":"column","gap":5}}"##,
                        ),
                        vec![liste(ilk6)],
                    ),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"marginTop":14}}"##),
                vec![liste(tum)],
            ),
        ],
    )]
}

fn gunluk_trend(m: M) -> Value {
    if m.n("mExLen") == 0.0 {
        return e("p", sj(VERI_YOK), vec![t("no_data")]);
    }
    let eds = m.v("eDs");
    let d_count = if m.b("isCM") {
        m.n("today")
    } else {
        m.n("dim")
    };
    let mut gunler: Vec<(f64, f64)> = Vec::new();
    let mut max_v: f64 = 0.0;
    let mut i = 1.0;
    while i <= d_count {
        let v = eds
            .get(sm(i))
            .filter(|x| js::dogru(Some(x)))
            .map_or(0.0, |x| js::number(Some(x)));
        gunler.push((i, v));
        if v > max_v {
            max_v = v;
        }
        i += 1.0;
    }
    if max_v == 0.0 {
        max_v = 1.0;
    }
    let (w, hh, pad_l, pad_r, pad_t, pad_b) = (332.0, 130.0, 40.0, 8.0, 8.0, 22.0);
    let c_w = w - pad_l - pad_r;
    let c_h = hh - pad_t - pad_b;
    let len = gunler.len() as f64;
    let step = c_w / js::max(1.0, len - 1.0);
    let noktalar: Vec<String> = gunler
        .iter()
        .enumerate()
        .map(|(i, (_, v))| {
            format!(
                "{},{}",
                sm(pad_l + i as f64 * step),
                sm(pad_t + c_h - (v / max_v) * c_h)
            )
        })
        .collect();
    let mut alan = noktalar.clone();
    alan.push(format!(
        "{},{}",
        sm(pad_l + (len - 1.0) * step),
        sm(pad_t + c_h)
    ));
    alan.push(format!("{},{}", sm(pad_l), sm(pad_t + c_h)));
    let y_et = [0.0, yuvarla(max_v / 2.0), yuvarla(max_v)];
    let izgara: Vec<Value> = y_et.iter().enumerate().map(|(i, &val)| {
        let y = pad_t + c_h - (val / max_v) * c_h;
        let et = if val >= 1000.0 { k(vec![sjv(r##"{"$x":"¤0","d":0}"##, vec![json!(n(val / 1000.0))]), json!("K")]) } else { n(val) };
        e("g", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("ty{i}"))]), vec![
            e("line", sjv(r##"{"x1":"¤0","y1":"¤1","x2":"¤2","y2":"¤3","stroke":"rgba(255,255,255,0.06)","stroke-width":"1"}"##, vec![json!(n(pad_l)), json!(n(y)), json!(n(w - pad_r)), json!(n(y))]), vec![]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"end","fill":"var(--dim)","font-size":"8","font-family":"var(--mono)"}"##, vec![json!(n(pad_l - 5.0)), json!(n(y + 3.0))]), vec![et]),
        ])
    }).collect();
    let son = gunler.len().saturating_sub(1);
    let daireler: Vec<Value> = gunler.iter().enumerate().map(|(i, (_, v))| {
        if *v == 0.0 {
            return Value::Null;
        }
        e("circle", sjv(r##"{"key":"¤0","cx":"¤1","cy":"¤2","r":"3.5","fill":"#3b82f6","stroke":"var(--bg)","stroke-width":"2","style":{"filter":"drop-shadow(0 0 4px rgba(59,130,246,0.9))"}}"##, vec![json!(format!("td{i}")), json!(n(pad_l + i as f64 * step)), json!(n(pad_t + c_h - (v / max_v) * c_h))]), vec![])
    }).collect();
    let etiketler: Vec<Value> = gunler.iter().enumerate().filter(|(i, _)| *i == 0 || *i == son || i % 5 == 4).map(|(_, (d, _))| {
        e("text", sjv(r##"{"key":"¤0","x":"¤1","y":"¤2","text-anchor":"middle","fill":"var(--dim)","font-size":"8","font-family":"var(--mono)"}"##, vec![json!(format!("tx{}", sm(*d))), json!(n(pad_l + (d - 1.0) * step)), json!(n(hh - 4.0))]), vec![n(*d)])
    }).collect();
    e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":16,"marginBottom":16}}"##),
        vec![e(
            "svg",
            sj(r##"{"width":"100%","viewBox":"0 0 332 130","style":{"overflow":"visible"}}"##),
            vec![
                e(
                    "defs",
                    sj(r##"{}"##),
                    vec![e(
                        "linearGradient",
                        sj(r##"{"id":"trendGrad","x1":"0","y1":"0","x2":"0","y2":"1"}"##),
                        vec![
                            e(
                                "stop",
                                sj(
                                    r##"{"offset":"0%","stop-color":"#3b82f6","stop-opacity":"0.4"}"##,
                                ),
                                vec![],
                            ),
                            e(
                                "stop",
                                sj(
                                    r##"{"offset":"100%","stop-color":"#3b82f6","stop-opacity":"0"}"##,
                                ),
                                vec![],
                            ),
                        ],
                    )],
                ),
                liste(izgara),
                e(
                    "polygon",
                    sjv(
                        r##"{"points":"¤0","fill":"url(#trendGrad)"}"##,
                        vec![json!(alan.join(" "))],
                    ),
                    vec![],
                ),
                e(
                    "polyline",
                    sjv(
                        r##"{"points":"¤0","fill":"none","stroke":"#3b82f6","stroke-width":"2.5","stroke-linecap":"round","stroke-linejoin":"round","style":{"filter":"drop-shadow(0 0 4px rgba(59,130,246,0.8))"}}"##,
                        vec![json!(noktalar.join(" "))],
                    ),
                    vec![],
                ),
                liste(daireler),
                liste(etiketler),
            ],
        )],
    )
}

fn aylik_karsilastirma(m: M) -> Value {
    let veri: Vec<M> = m
        .dm("mComp")
        .into_iter()
        .filter(|x| x.n("expense") > 0.0 || x.n("income") > 0.0)
        .collect();
    if veri.len() < 2 {
        return e(
            "p",
            sj(
                r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"16px 0"}}"##,
            ),
            vec![t("need_2m")],
        );
    }
    let mut max_v: f64 = 0.0;
    for x in &veri {
        if x.n("expense") > max_v {
            max_v = x.n("expense");
        }
        if x.n("income") > max_v {
            max_v = x.n("income");
        }
    }
    if max_v == 0.0 {
        max_v = 1.0;
    }
    let (w, hh, pad_l, pad_r, pad_t, pad_b) = (332.0, 170.0, 44.0, 8.0, 12.0, 32.0);
    let c_w = w - pad_l - pad_r;
    let c_h = hh - pad_t - pad_b;
    let bar_gap = c_w / veri.len() as f64;
    let bar_w = js::min(bar_gap * 0.35, 26.0);
    let y_et = [0.0, yuvarla(max_v / 2.0), yuvarla(max_v)];
    let izgara: Vec<Value> = y_et.iter().enumerate().map(|(i, &val)| {
        let y = pad_t + c_h - (val / max_v) * c_h;
        let et = if val >= 1000.0 { k(vec![sjv(r##"{"$x":"¤0","d":0}"##, vec![json!(n(val / 1000.0))]), json!("K")]) } else { n(val) };
        e("g", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("my{i}"))]), vec![
            e("line", sjv(r##"{"x1":"¤0","y1":"¤1","x2":"¤2","y2":"¤3","stroke":"rgba(255,255,255,0.06)","stroke-width":"1"}"##, vec![json!(n(pad_l)), json!(n(y)), json!(n(w - pad_r)), json!(n(y))]), vec![]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"end","fill":"var(--dim)","font-size":"8","font-family":"var(--mono)"}"##, vec![json!(n(pad_l - 5.0)), json!(n(y + 3.0))]), vec![et]),
        ])
    }).collect();
    let cubuklar: Vec<Value> = veri.iter().enumerate().map(|(i, x)| {
        let cx = pad_l + bar_gap * i as f64 + bar_gap / 2.0;
        let h_exp = (x.n("expense") / max_v) * c_h;
        let h_inc = (x.n("income") / max_v) * c_h;
        e("g", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("mb{i}"))]), vec![
            eger(x.n("income") > 0.0, || e("rect", sjv(r##"{"x":"¤0","y":"¤1","width":"¤2","height":"¤3","rx":"4","fill":"#06ffa5","opacity":"0.7","style":{"filter":"drop-shadow(0 0 4px rgba(6,255,165,0.4))"}}"##, vec![json!(n(cx - bar_w - 1.0)), json!(n(pad_t + c_h - h_inc)), json!(n(bar_w)), json!(n(h_inc))]), vec![])),
            e("rect", sjv(r##"{"x":"¤0","y":"¤1","width":"¤2","height":"¤3","rx":"4","fill":"#3b82f6","style":{"filter":"drop-shadow(0 0 4px rgba(59,130,246,0.4))"}}"##, vec![json!(n(cx + 1.0)), json!(n(pad_t + c_h - h_exp)), json!(n(bar_w)), json!(n(js::max(h_exp, 2.0)))]), vec![]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"middle","fill":"var(--sub)","font-size":"9","font-weight":"700","font-family":"var(--font)"}"##, vec![json!(n(cx)), json!(n(hh - 16.0))]), vec![x.v("label").clone()]),
            e("text", sjv(r##"{"x":"¤0","y":"¤1","text-anchor":"middle","fill":"var(--dim)","font-size":"7","font-family":"var(--font)"}"##, vec![json!(n(cx)), json!(n(hh - 4.0))]), vec![x.v("year").clone()]),
        ])
    }).collect();
    let satirlar: Vec<Value> = veri.iter().map(|x| {
        let sr = x.v("savingRate");
        e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":8,"padding":"5px 0","borderBottom":"1px solid var(--border)"}}"##, vec![x.v("key").clone()]), vec![
            e("span", sj(r##"{"className":"num","style":{"fontSize":10,"fontWeight":700,"width":30,"color":"var(--sub)"}}"##), vec![x.v("label").clone()]),
            e("span", sj(r##"{"className":"num","style":{"fontSize":10,"color":"var(--green)","width":70}}"##), vec![if x.n("income") > 0.0 { para(x.v("income")) } else { json!("—") }]),
            e("span", sj(r##"{"className":"num","style":{"fontSize":10,"color":"var(--red)","flex":1}}"##), vec![para(x.v("expense"))]),
            eger(!sr.is_null(), || e("span", sjv(r##"{"className":"num","style":{"fontSize":10,"fontWeight":700,"color":"¤0"}}"##, vec![json!(if js::number(Some(sr)) >= 0.0 { "var(--green)" } else { "var(--red)" })]), vec![json!("%"), sr.clone()])),
        ])
    }).collect();
    e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":16,"marginBottom":16}}"##),
        vec![
            e(
                "svg",
                sj(r##"{"width":"100%","viewBox":"0 0 332 170","style":{"overflow":"visible"}}"##),
                vec![liste(izgara), liste(cubuklar)],
            ),
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","gap":16,"justifyContent":"center","marginTop":8}}"##,
                ),
                vec![
                    lejant("var(--green)", "0 0 4px var(--greenglow)", "income_label"),
                    lejant("var(--blue)", "0 0 4px var(--blueglow)", "expense_label"),
                ],
            ),
            e(
                "div",
                sj(
                    r##"{"style":{"marginTop":12,"display":"flex","flexDirection":"column","gap":3}}"##,
                ),
                vec![liste(satirlar)],
            ),
        ],
    )
}

fn yillik(m: M) -> Value {
    let a = m.m("annual");
    if !(a.n("income") > 0.0 || a.n("expense") > 0.0) {
        return Value::Null;
    }
    let kutu = |etiket: &str, ic: Value, renk: &str| {
        e(
            "div",
            sj(r##"{}"##),
            vec![
                e(
                    "p",
                    sj(
                        r##"{"style":{"fontSize":10,"color":"rgba(255,255,255,0.5)","fontWeight":600,"marginBottom":3}}"##,
                    ),
                    vec![t(etiket)],
                ),
                e(
                    "p",
                    sjv(
                        r##"{"className":"num","style":{"fontSize":16,"fontWeight":800,"color":"¤0"}}"##,
                        vec![json!(renk)],
                    ),
                    vec![ic],
                ),
            ],
        )
    };
    let net_pos = a.n("net") >= 0.0;
    let oran = a.v("rate");
    let tc = a.m("topCat");
    e(
        "div",
        sj(r##"{"className":"annual-card","style":{"marginBottom":16}}"##),
        vec![
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":11,"fontWeight":700,"color":"rgba(255,255,255,0.5)","letterSpacing":"0.06em","textTransform":"uppercase","marginBottom":14}}"##,
                ),
                vec![k(vec![
                    json!(js::string(Some(m.v("year")))),
                    json!(" — "),
                    t("annual_summary"),
                ])],
            ),
            e(
                "div",
                sj(
                    r##"{"style":{"display":"grid","gridTemplateColumns":"1fr 1fr","gap":8,"marginBottom":12}}"##,
                ),
                vec![
                    kutu("annual_income", para(a.v("income")), "#06ffa5"),
                    kutu("annual_expense", para(a.v("expense")), "#ff4466"),
                    kutu(
                        "annual_savings",
                        para(a.v("net")),
                        if net_pos { "#06ffa5" } else { "#ff4466" },
                    ),
                    kutu(
                        "savings_rate",
                        if oran.is_null() {
                            json!("—")
                        } else {
                            json!(format!("%{}", js::string(Some(oran))))
                        },
                        "#f59e0b",
                    ),
                ],
            ),
            eger(js::dogru(Some(tc.0)), || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","alignItems":"center","gap":8,"padding":"8px 12px","borderRadius":"var(--radius-xs)","background":"rgba(255,255,255,0.07)"}}"##,
                    ),
                    vec![
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":16}}"##),
                            vec![tc.v("icon").clone()],
                        ),
                        e(
                            "span",
                            sj(
                                r##"{"style":{"fontSize":11,"color":"rgba(255,255,255,0.7)","fontWeight":600}}"##,
                            ),
                            vec![k(vec![t("top_cat"), json!(": ")])],
                        ),
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":12,"color":"#fff","fontWeight":700}}"##),
                            vec![tc.v("label").clone()],
                        ),
                    ],
                )
            }),
        ],
    )
}

fn borc_durumu(m: M) -> Vec<Value> {
    let kartlar: Vec<Value> = m.dm("debts").iter().map(|b| {
        let total = b.n("total");
        let p = if total > 0.0 { js::min(100.0, (b.n("paid") / total) * 100.0) } else { 0.0 };
        e("div", sjv(r##"{"key":"¤0","className":"glass","style":{"padding":14,"marginBottom":8}}"##, vec![b.v("id").clone()]), vec![
            e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","marginBottom":8}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":13,"fontWeight":700}}"##), vec![json!(format!("{} {}", js::string(Some(b.v("icon"))), js::string(Some(b.v("label")))))]),
                e("span", sj(r##"{"className":"num glow-green","style":{"fontSize":12,"fontWeight":700}}"##), vec![k(vec![sjv(r##"{"$x":"¤0","d":1}"##, vec![json!(n(p))]), json!("%")])]),
            ]),
            e("div", sj(r##"{"style":{"height":8,"background":"var(--card2)","borderRadius":4,"overflow":"hidden","marginBottom":8}}"##), vec![
                e("div", sjv(r##"{"style":{"height":"100%","width":"¤0","background":"linear-gradient(90deg,var(--green),#00d084)","borderRadius":4,"transition":"width 0.5s","boxShadow":"0 0 8px rgba(6,255,165,0.4)"}}"##, vec![json!(format!("{}%", sm(p)))]), vec![]),
            ]),
            e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between"}}"##), vec![
                e("span", sj(r##"{"className":"num","style":{"fontSize":11,"color":"var(--green)"}}"##), vec![k(vec![para(b.v("paid")), json!(" "), t("paid_sfx")])]),
                e("span", sj(r##"{"className":"num","style":{"fontSize":11,"color":"var(--red)"}}"##), vec![k(vec![para(&n(js::max(0.0, total - b.n("paid")))), json!(" "), t("left_sfx")])]),
            ]),
        ])
    }).collect();
    vec![e("p", sj(BOLUM), vec![t("debt_status")]), liste(kartlar)]
}

/// Grafik bolumleri (eski `ozetGrafikUi` parcasi): ozet sekmesinin kalan cocuklari.
fn grafikler(m: M) -> Vec<Value> {
    let mut v = vec![
        eger(m.d("cashflow").len() >= 2, || nakit_akisi(m)),
        e("p", sj(BOLUM), vec![t("cat_dist")]),
    ];
    v.extend(halka(m));
    v.push(e("p", sj(BOLUM), vec![t("daily_trend")]));
    v.push(gunluk_trend(m));
    v.push(e("p", sj(BOLUM), vec![t("monthly_comp")]));
    v.push(aylik_karsilastirma(m));
    v.push(yillik(m));
    v.extend(borc_durumu(m));
    v.push(e("div", sj(r##"{"style":{"height":16}}"##), vec![]));
    v
}

//! AI pencereleri: "AI'a Sor" sohbeti ve harcama oncesi "Akil Danisma" (eski `aiAskModal` /
//! `aiPreModal` htm bloklarinin birebir karsiligi). Ag cagrilari ve klavye/odak davranisi JS'te kalir.

use super::{M, e, eger, h, he, hv, liste, sj, sjv};
use crate::js;
use serde_json::{Value, json};

fn d(tr: bool, a: &str, b: &str) -> Value {
    json!(if tr { a } else { b })
}

fn nokta(gecikme: &str) -> Value {
    e(
        "div",
        sjv(
            r##"{"style":{"width":6,"height":6,"borderRadius":3,"background":"var(--purple)","animation":"¤0"}}"##,
            vec![json!(format!("pulse 0.9s{gecikme} infinite"))],
        ),
        vec![],
    )
}

/// "AI'a Sor" penceresi.
pub fn sor(m: M) -> Value {
    if !m.b("aiAskModal") {
        return json!(false);
    }
    let tr = m.s("lang") == "tr";
    let dk = m.b("dk");
    let kb = m.n("kbHeight");
    let yuk = m.b("aiLoading");
    let konusma = m.dm("aiAskConv");
    let girdi_bos = js::kirp(m.s("aiAskInput")).is_empty();
    let kapali = girdi_bos || yuk;
    let genis = m.b("wide");
    let mesajlar: Vec<Value> = konusma.iter().enumerate().map(|(i, x)| {
        let kul = x.s("role") == "user";
        e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","justifyContent":"¤1"}}"##, vec![json!(i), json!(if kul { "flex-end" } else { "flex-start" })]), vec![
            e("div", sjv(r##"{"style":{"maxWidth":"85%","padding":"10px 13px","borderRadius":"¤0","background":"¤1","border":"¤2","color":"¤3","fontSize":12,"lineHeight":1.55,"whiteSpace":"pre-wrap"}}"##, vec![
                json!(if kul { "14px 14px 4px 14px" } else { "14px 14px 14px 4px" }),
                json!(if kul { "linear-gradient(135deg,#a855f7,#6366f1)" } else { "var(--card2)" }),
                json!(if kul { "none" } else { "1px solid var(--border)" }),
                json!(if kul { "#fff" } else { "var(--txt)" }),
            ]), vec![x.v("content").clone()]),
        ])
    }).collect();
    let hata = m.v("aiErr");
    e(
        "div",
        sjv(
            r##"{"onClick":"¤0","style":{"position":"fixed","inset":0,"background":"rgba(0,0,0,0.6)","backdropFilter":"blur(6px)","zIndex":200,"display":"flex","alignItems":"flex-end","justifyContent":"center","paddingBottom":"¤1","transition":"padding-bottom 0.15s ease-out"}}"##,
            vec![
                h("closeAsk", vec![]),
                json!(format!("{}px", js::sayi_metni(kb))),
            ],
        ),
        vec![e(
            "div",
            sjv(
                r##"{"onClick":"¤0","className":"glass","style":{"width":"100%","maxWidth":480,"maxHeight":"¤1","display":"flex","flexDirection":"column","borderRadius":"¤2","padding":18,"background":"¤3"}}"##,
                vec![
                    he("stop", vec![]),
                    json!(if kb > 0.0 { "60vh" } else { "85vh" }),
                    json!(if kb > 0.0 { "20px" } else { "20px 20px 0 0" }),
                    json!(if dk {
                        "rgba(13,17,23,0.97)"
                    } else {
                        "rgba(255,255,255,0.97)"
                    }),
                ],
            ),
            vec![
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":12}}"##,
                    ),
                    vec![
                        e(
                            "div",
                            sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8}}"##),
                            vec![
                                e(
                                    "span",
                                    sj(r##"{"style":{"fontSize":18}}"##),
                                    vec![json!("💬")],
                                ),
                                e(
                                    "div",
                                    json!({}),
                                    vec![
                                        e(
                                            "p",
                                            sj(
                                                r##"{"style":{"fontSize":14,"fontWeight":800,"color":"var(--txt)"}}"##,
                                            ),
                                            vec![d(tr, "AI'a Sor", "Ask AI")],
                                        ),
                                        e(
                                            "p",
                                            sj(
                                                r##"{"style":{"fontSize":10,"color":"var(--sub)"}}"##,
                                            ),
                                            vec![d(
                                                tr,
                                                "DeepSeek V4.1 Flash — bu ayın verilerine erişebilir",
                                                "DeepSeek V4.1 Flash — has access to this month's data",
                                            )],
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        e(
                            "div",
                            sj(r##"{"style":{"display":"flex","alignItems":"center","gap":6}}"##),
                            vec![
                                eger(!konusma.is_empty(), || {
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","title":"¤1","style":{"padding":"6px 10px","borderRadius":8,"border":"1px solid rgba(168,85,247,0.32)","background":"rgba(168,85,247,0.10)","color":"#d8b4fe","fontSize":10,"fontWeight":800,"cursor":"pointer","display":"flex","alignItems":"center","gap":5,"whiteSpace":"nowrap"}}"##,
                                            vec![
                                                h("newChat", vec![]),
                                                d(
                                                    tr,
                                                    "Mevcut sohbeti temizler ve yeni konuşma başlatır",
                                                    "Clears current chat and starts a new conversation",
                                                ),
                                            ],
                                        ),
                                        vec![
                                            e(
                                                "span",
                                                sj(r##"{"style":{"fontSize":13,"lineHeight":1}}"##),
                                                vec![json!("↻")],
                                            ),
                                            e(
                                                "span",
                                                json!({}),
                                                vec![d(tr, "Yeni Sohbet", "New Chat")],
                                            ),
                                        ],
                                    )
                                }),
                                e(
                                    "button",
                                    sjv(
                                        r##"{"onClick":"¤0","style":{"width":32,"height":32,"borderRadius":8,"background":"var(--card)","border":"1px solid var(--border)","color":"var(--sub)","fontSize":18,"cursor":"pointer"}}"##,
                                        vec![h("closeAsk", vec![])],
                                    ),
                                    vec![json!("×")],
                                ),
                            ],
                        ),
                    ],
                ),
                e(
                    "div",
                    sj(
                        r##"{"style":{"flex":1,"overflowY":"auto","marginBottom":12,"display":"flex","flexDirection":"column","gap":8,"minHeight":120,"maxHeight":"50vh"}}"##,
                    ),
                    vec![
                        eger(konusma.is_empty(), || {
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"padding":"20px 14px","borderRadius":"var(--radius-sm)","background":"rgba(168,85,247,0.06)","border":"1px dashed rgba(168,85,247,0.28)","textAlign":"center"}}"##,
                                ),
                                vec![e(
                                    "p",
                                    sj(
                                        r##"{"style":{"fontSize":11,"color":"var(--sub)","lineHeight":1.6}}"##,
                                    ),
                                    vec![d(
                                        tr,
                                        "Örn: \"Markete 500 TL harcamak mantıklı mı?\", \"Bu ay en çok nereye para gidiyor?\", \"Aboneliklerimi gözden geçirmeli miyim?\"",
                                        "e.g. \"Is spending 500 TL on groceries reasonable?\", \"Where does most of my money go?\", \"Should I review my subscriptions?\"",
                                    )],
                                )],
                            )
                        }),
                        liste(mesajlar),
                        eger(yuk, || {
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"display":"flex","justifyContent":"flex-start"}}"##,
                                ),
                                vec![e(
                                    "div",
                                    sj(
                                        r##"{"style":{"padding":"10px 14px","borderRadius":"14px 14px 14px 4px","background":"var(--card2)","border":"1px solid var(--border)","display":"flex","alignItems":"center","gap":6}}"##,
                                    ),
                                    vec![nokta(""), nokta(" 0.2s"), nokta(" 0.4s")],
                                )],
                            )
                        }),
                    ],
                ),
                if js::dogru(Some(hata)) {
                    e(
                        "div",
                        sj(
                            r##"{"style":{"padding":"8px 11px","borderRadius":8,"background":"rgba(255,68,102,0.10)","border":"1px solid rgba(255,68,102,0.24)","color":"var(--red)","fontSize":11,"marginBottom":8,"lineHeight":1.4}}"##,
                        ),
                        vec![hata.clone()],
                    )
                } else {
                    hata.clone()
                },
                e(
                    "div",
                    sj(r##"{"style":{"display":"flex","gap":8,"alignItems":"flex-end"}}"##),
                    vec![
                        e(
                            "textarea",
                            sjv(
                                r##"{"onFocus":"¤0","onKeyDown":"¤1","rows":"2","placeholder":"¤2","value":"¤3","onInput":"¤4","style":{"flex":1,"resize":"none","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--inp)","color":"var(--txt)","padding":"10px 12px","fontSize":13,"fontFamily":"var(--font)","minHeight":42}}"##,
                                vec![
                                    he("askFocus", vec![]),
                                    he("askKey", vec![]),
                                    if genis {
                                        d(
                                            tr,
                                            "Sorunu yaz… (Enter ile gönder)",
                                            "Type your question… (Enter to send)",
                                        )
                                    } else {
                                        d(tr, "Sorunu yaz…", "Type your question…")
                                    },
                                    m.v("aiAskInput").clone(),
                                    hv("askInput"),
                                ],
                            ),
                            vec![],
                        ),
                        e(
                            "button",
                            sjv(
                                r##"{"disabled":"¤0","onClick":"¤1","style":{"padding":"10px 16px","borderRadius":"var(--radius-sm)","border":"none","background":"¤2","color":"¤3","fontSize":13,"fontWeight":800,"cursor":"¤4"}}"##,
                                vec![
                                    json!(kapali),
                                    h("askSend", vec![]),
                                    json!(if kapali {
                                        "var(--card2)"
                                    } else {
                                        "linear-gradient(135deg,#a855f7,#6366f1)"
                                    }),
                                    json!(if kapali { "var(--sub)" } else { "#fff" }),
                                    json!(if kapali { "not-allowed" } else { "pointer" }),
                                ],
                            ),
                            vec![json!(if yuk { "…" } else { "↑" })],
                        ),
                    ],
                ),
            ],
        )],
    )
}

/// "Akil Danisma" (harcama oncesi) penceresi.
pub fn on(m: M) -> Value {
    if !m.b("aiPreModal") {
        return json!(false);
    }
    let tr = m.s("lang") == "tr";
    let dk = m.b("dk");
    let yuk = m.b("aiLoading");
    let v = m.m("aiPreVerdict");
    let var = js::dogru(Some(v.0));
    let hata = m.v("aiErr");
    let seviye = v.s("level");
    let (arka, cizgi, renk, baslik) = match seviye {
        "bad" => (
            "rgba(255,68,102,0.10)",
            "1px solid rgba(255,68,102,0.24)",
            "var(--red)",
            d(tr, "⚠️ TEHLİKE: Yeniden düşün", "⚠️ DANGER: Reconsider"),
        ),
        "warn" => (
            "rgba(245,158,11,0.10)",
            "1px solid rgba(245,158,11,0.24)",
            "var(--amber)",
            d(
                tr,
                "⚡ DİKKAT: Bütçeni zorlayabilir",
                "⚡ CAUTION: Could strain budget",
            ),
        ),
        _ => (
            "rgba(6,255,165,0.08)",
            "1px solid rgba(6,255,165,0.24)",
            "var(--green)",
            d(tr, "✓ UYGUN GÖRÜNÜYOR", "✓ LOOKS FINE"),
        ),
    };
    let alt = if var {
        json!(format!(
            "{} TL • {}",
            js::string(Some(v.v("amount"))),
            js::string(Some(v.v("category")))
        ))
    } else {
        d(tr, "Harcamayı değerlendiriyor…", "Evaluating…")
    };
    e(
        "div",
        sjv(
            r##"{"onClick":"¤0","style":{"position":"fixed","inset":0,"background":"rgba(0,0,0,0.6)","backdropFilter":"blur(6px)","zIndex":200,"display":"flex","alignItems":"center","justifyContent":"center","padding":16}}"##,
            vec![h("closePre", vec![])],
        ),
        vec![e(
            "div",
            sjv(
                r##"{"onClick":"¤0","className":"glass","style":{"width":"100%","maxWidth":420,"padding":22,"borderRadius":20,"background":"¤1"}}"##,
                vec![
                    he("stop", vec![]),
                    json!(if dk {
                        "rgba(13,17,23,0.97)"
                    } else {
                        "rgba(255,255,255,0.97)"
                    }),
                ],
            ),
            vec![
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","alignItems":"center","gap":10,"marginBottom":14}}"##,
                    ),
                    vec![
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":22}}"##),
                            vec![json!("💡")],
                        ),
                        e(
                            "div",
                            sj(r##"{"style":{"flex":1}}"##),
                            vec![
                                e(
                                    "p",
                                    sj(
                                        r##"{"style":{"fontSize":14,"fontWeight":800,"color":"var(--txt)"}}"##,
                                    ),
                                    vec![d(tr, "Akıl Danışma", "Pre-Spend Advice")],
                                ),
                                e(
                                    "p",
                                    sj(r##"{"style":{"fontSize":11,"color":"var(--sub)"}}"##),
                                    vec![alt],
                                ),
                            ],
                        ),
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"width":30,"height":30,"borderRadius":8,"background":"var(--card)","border":"1px solid var(--border)","color":"var(--sub)","fontSize":18,"cursor":"pointer"}}"##,
                                vec![h("closePre", vec![])],
                            ),
                            vec![json!("×")],
                        ),
                    ],
                ),
                eger(yuk, || {
                    e(
                        "div",
                        sj(
                            r##"{"style":{"display":"flex","flexDirection":"column","alignItems":"center","gap":12,"padding":"30px 20px"}}"##,
                        ),
                        vec![
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"width":36,"height":36,"borderRadius":18,"border":"3px solid rgba(168,85,247,0.2)","borderTopColor":"#a855f7","animation":"spin 0.8s linear infinite"}}"##,
                                ),
                                vec![],
                            ),
                            e(
                                "p",
                                sj(
                                    r##"{"style":{"fontSize":12,"color":"var(--sub)","fontWeight":600}}"##,
                                ),
                                vec![d(
                                    tr,
                                    "DeepSeek V4.1 Flash düşünüyor…",
                                    "DeepSeek V4.1 Flash is thinking…",
                                )],
                            ),
                        ],
                    )
                }),
                eger(var && !yuk, || {
                    e(
                        "div",
                        json!({}),
                        vec![
                            e(
                                "div",
                                sjv(
                                    r##"{"style":{"padding":14,"borderRadius":"var(--radius-sm)","marginBottom":12,"background":"¤0","border":"¤1"}}"##,
                                    vec![json!(arka), json!(cizgi)],
                                ),
                                vec![
                                    e(
                                        "p",
                                        sjv(
                                            r##"{"style":{"fontSize":10,"fontWeight":800,"marginBottom":6,"letterSpacing":"0.05em","textTransform":"uppercase","color":"¤0"}}"##,
                                            vec![json!(renk)],
                                        ),
                                        vec![baslik.clone()],
                                    ),
                                    e(
                                        "p",
                                        sj(
                                            r##"{"style":{"fontSize":13,"lineHeight":1.65,"color":"var(--txt)","whiteSpace":"pre-wrap"}}"##,
                                        ),
                                        vec![v.v("text").clone()],
                                    ),
                                ],
                            ),
                            e(
                                "div",
                                sj(r##"{"style":{"display":"flex","gap":8}}"##),
                                vec![
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","style":{"flex":1,"padding":"11px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--txt)","fontSize":13,"fontWeight":700,"cursor":"pointer"}}"##,
                                            vec![h("preSkip", vec![])],
                                        ),
                                        vec![d(tr, "Vazgeçtim", "Skip")],
                                    ),
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","style":{"flex":2,"padding":"11px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#06ffa5,#00d084)","color":"#0f172a","fontSize":13,"fontWeight":800,"cursor":"pointer"}}"##,
                                            vec![h("preSave", vec![])],
                                        ),
                                        vec![d(tr, "Yine de Kaydet", "Save Anyway")],
                                    ),
                                ],
                            ),
                            e(
                                "p",
                                sj(
                                    r##"{"style":{"fontSize":10,"color":"var(--dim)","marginTop":8,"textAlign":"center"}}"##,
                                ),
                                vec![d(
                                    tr,
                                    "Karar senin — AI sadece fikir veriyor.",
                                    "It's your call — AI only advises.",
                                )],
                            ),
                        ],
                    )
                }),
                eger(js::dogru(Some(hata)) && !yuk && !var, || {
                    e(
                        "div",
                        sj(
                            r##"{"style":{"padding":"12px 14px","borderRadius":8,"background":"rgba(255,68,102,0.10)","border":"1px solid rgba(255,68,102,0.24)","color":"var(--red)","fontSize":11,"lineHeight":1.5,"marginBottom":10}}"##,
                        ),
                        vec![
                            e("strong", json!({}), vec![d(tr, "Hata:", "Error:")]),
                            json!(" "),
                            hata.clone(),
                        ],
                    )
                }),
            ],
        )],
    )
}

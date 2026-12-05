//! Borc sekmesi gorunumu (eski `tab==="borc"` htm blogunun birebir karsiligi).

use super::{M, e, eger, enter, h, hv, k, liste, para, sj, sjv, t};
use crate::{js, sayi};
use serde_json::{Value, json};

/// JS `a + " " + b` (metin birlestirme).
fn bosluklu(a: &Value, b: &Value) -> Value {
    json!(format!("{} {}", js::string(Some(a)), js::string(Some(b))))
}

/// JS `x || 0` sonra sayi.
fn ya_sifir(v: &Value) -> f64 {
    if js::dogru(Some(v)) {
        js::number(Some(v))
    } else {
        0.0
    }
}

/// JS `Math.round` (yarim yukari).
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn ust_kart(m: M) -> Value {
    let td: f64 = m
        .d("debts")
        .iter()
        .map(|d| {
            let d = M(d);
            js::max(0.0, d.n("total") - d.n("paid"))
        })
        .fold(0.0, |s, x| s + x);
    e(
        "div",
        sj(
            r##"{"style":{"borderRadius":20,"padding":22,"background":"linear-gradient(135deg,#5b21b6,#9333ea)","color":"#fff","marginBottom":16,"boxShadow":"0 8px 40px rgba(139,92,246,0.4)","position":"relative","overflow":"hidden"}}"##,
        ),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"position":"absolute","top":-20,"right":-20,"width":100,"height":100,"borderRadius":"50%","background":"rgba(255,255,255,0.06)"}}"##,
                ),
                vec![],
            ),
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":11,"opacity":0.7,"fontWeight":700,"letterSpacing":"0.08em","textTransform":"uppercase","marginBottom":6}}"##,
                ),
                vec![t("total_debt")],
            ),
            e(
                "p",
                sj(r##"{"className":"num","style":{"fontSize":32,"fontWeight":800}}"##),
                vec![para(&js::sayi(td))],
            ),
        ],
    )
}

fn secici(m: M, ad_id: &Value) -> Value {
    let dugmeler: Vec<Value> = m.dm("debts").iter().map(|d| {
        let act = d.v("id") == ad_id;
        e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"padding":"8px 14px","borderRadius":"var(--radius-xs)","border":"¤2","background":"¤3","color":"¤4","fontSize":12,"fontWeight":600,"cursor":"pointer","boxShadow":"¤5"}}"##, vec![
            d.v("id").clone(),
            h("setAD", vec![d.v("id").clone()]),
            json!(format!("1px solid {}", if act { "var(--blue)" } else { "var(--border)" })),
            json!(if act { "var(--blue)" } else { "var(--card)" }),
            json!(if act { "#fff" } else { "var(--sub)" }),
            json!(if act { "0 4px 12px var(--blueglow)" } else { "none" }),
        ]), vec![bosluklu(d.v("icon"), d.v("label"))])
    }).collect();
    e(
        "div",
        sj(r##"{"style":{"display":"flex","gap":6,"marginBottom":14,"flexWrap":"wrap"}}"##),
        vec![
            liste(dugmeler),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"8px 14px","borderRadius":"var(--radius-xs)","border":"1px dashed rgba(6,255,165,0.35)","background":"transparent","color":"var(--green)","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                    vec![h("toggleAdM", vec![])],
                ),
                vec![t("new_btn")],
            ),
        ],
    )
}

fn yeni_borc(m: M) -> Value {
    e(
        "div",
        sj(
            r##"{"className":"glass","style":{"padding":16,"marginBottom":14,"display":"flex","flexDirection":"column","gap":8}}"##,
        ),
        vec![
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3"}"##,
                    vec![
                        t("debt_name"),
                        m.v("nDL").clone(),
                        hv("nDL"),
                        enter("addDbt", vec![]),
                    ],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":8}}"##),
                vec![
                    e(
                        "input",
                        sjv(
                            r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1}}"##,
                            vec![
                                t("total_amount"),
                                m.v("nDT").clone(),
                                hv("nDT"),
                                enter("addDbt", vec![]),
                            ],
                        ),
                        vec![],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"padding":"11px 16px","borderRadius":"var(--radius-xs)","background":"var(--blue)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer","border":"none"}}"##,
                            vec![h("addDbt", vec![])],
                        ),
                        vec![t("add")],
                    ),
                ],
            ),
        ],
    )
}

fn duzenleme(m: M, id: &Value) -> Value {
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":6,"marginBottom":6}}"##),
        vec![
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"fontWeight":600}}"##,
                    vec![
                        t("debt_name_ph"),
                        m.v("dLI").clone(),
                        hv("dLI"),
                        enter("updDT", vec![id.clone()]),
                    ],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":6,"alignItems":"center"}}"##),
                vec![
                    e(
                        "span",
                        sj(
                            r##"{"style":{"fontSize":11,"color":"var(--sub)","whiteSpace":"nowrap"}}"##,
                        ),
                        vec![t("debt_set_total")],
                    ),
                    e(
                        "input",
                        sjv(
                            r##"{"className":"inp-field","type":"text","inputMode":"decimal","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"flex":1,"fontFamily":"var(--mono)","fontSize":14,"fontWeight":700}}"##,
                            vec![
                                m.v("dTI").clone(),
                                hv("dTI"),
                                enter("updDT", vec![id.clone()]),
                            ],
                        ),
                        vec![],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"padding":"9px 14px","borderRadius":"var(--radius-xs)","background":"var(--blue)","color":"#fff","fontSize":11,"fontWeight":700,"cursor":"pointer","border":"none"}}"##,
                            vec![h("updDT", vec![id.clone()])],
                        ),
                        vec![t("save_btn")],
                    ),
                ],
            ),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"alignSelf":"flex-start","padding":"6px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.08)","color":"var(--red)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                    vec![h("resetDebt", vec![id.clone()])],
                ),
                vec![t("reset_debt_btn")],
            ),
        ],
    )
}

fn ekleme(m: M, o: M, id: &Value) -> Value {
    e(
        "div",
        sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8}}"##),
        vec![
            e(
                "p",
                sj(
                    r##"{"className":"num num-lg","style":{"color":"var(--txt)","flex":1,"margin":0}}"##,
                ),
                vec![para(o.v("total"))],
            ),
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"width":90,"fontFamily":"var(--mono)","fontSize":13,"fontWeight":700}}"##,
                    vec![
                        t("debt_add_amt"),
                        m.v("dAI").clone(),
                        hv("dAI"),
                        enter("addToDbt", vec![id.clone()]),
                    ],
                ),
                vec![],
            ),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"9px 14px","borderRadius":"var(--radius-xs)","background":"var(--green)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer","border":"none","flexShrink":0}}"##,
                    vec![h("addToDbt", vec![id.clone()])],
                ),
                vec![json!("+")],
            ),
        ],
    )
}

fn ilerleme(o: M) -> Value {
    let total = o.n("total");
    let paid = o.n("paid");
    let p = js::min(100.0, (paid / total) * 100.0);
    e(
        "div",
        sj(r##"{}"##),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"height":22,"background":"var(--card2)","borderRadius":11,"overflow":"hidden","border":"1px solid var(--border)"}}"##,
                ),
                vec![e(
                    "div",
                    sjv(
                        r##"{"style":{"height":"100%","width":"¤0","background":"linear-gradient(90deg,#06ffa5,#00d084)","borderRadius":11,"display":"flex","alignItems":"center","justifyContent":"center","transition":"width 0.6s cubic-bezier(0.34,1.56,0.64,1)","boxShadow":"0 0 20px rgba(6,255,165,0.4)"}}"##,
                        vec![json!(format!("{}%", js::sayi_metni(p)))],
                    ),
                    vec![eger(p > 12.0, || {
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":10,"fontWeight":800,"color":"#0a2a1a"}}"##),
                            vec![k(vec![
                                sjv(r##"{"$x":"¤0","d":1}"##, vec![json!(js::sayi(p))]),
                                json!("%"),
                            ])],
                        )
                    })],
                )],
            ),
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","justifyContent":"space-between","marginTop":10}}"##,
                ),
                vec![
                    e(
                        "div",
                        sj(r##"{}"##),
                        vec![
                            e(
                                "p",
                                sj(
                                    r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":600}}"##,
                                ),
                                vec![t("paid_lbl")],
                            ),
                            e(
                                "p",
                                sj(
                                    r##"{"className":"num num-md glow-green","style":{"marginTop":2}}"##,
                                ),
                                vec![para(o.v("paid"))],
                            ),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"textAlign":"right"}}"##),
                        vec![
                            e(
                                "p",
                                sj(
                                    r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":600}}"##,
                                ),
                                vec![t("remaining_lbl")],
                            ),
                            e(
                                "p",
                                sj(
                                    r##"{"className":"num num-md glow-red","style":{"marginTop":2}}"##,
                                ),
                                vec![para(&js::sayi(js::max(0.0, total - paid)))],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
}

fn secili_borc(m: M, o: M) -> Value {
    let id = o.v("id");
    let duzenleniyor = m.v("eDI") == id;
    let odemeler = o.d("payments");
    e(
        "div",
        sj(r##"{}"##),
        vec![
            e(
                "div",
                sj(
                    r##"{"className":"glass","style":{"padding":18,"display":"flex","flexDirection":"column","gap":10}}"##,
                ),
                vec![
                    e(
                        "div",
                        sj(
                            r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center"}}"##,
                        ),
                        vec![
                            e(
                                "span",
                                sj(r##"{"style":{"fontSize":17,"fontWeight":700}}"##),
                                vec![bosluklu(o.v("icon"), o.v("label"))],
                            ),
                            e(
                                "div",
                                sj(r##"{"style":{"display":"flex","gap":6}}"##),
                                vec![
                                    e(
                                        "button",
                                        sjv(
                                            r##"{"onClick":"¤0","style":{"padding":"6px 12px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                                            vec![h("toggleEDI", vec![id.clone()])],
                                        ),
                                        vec![if duzenleniyor {
                                            json!("✕")
                                        } else {
                                            t("edit_btn")
                                        }],
                                    ),
                                    eger(m.d("debts").len() > 1, || {
                                        e(
                                            "button",
                                            sjv(
                                                r##"{"onClick":"¤0","style":{"padding":"6px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.08)","color":"var(--red)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                                                vec![h("delDbt", vec![id.clone()])],
                                            ),
                                            vec![t("delete_btn")],
                                        )
                                    }),
                                ],
                            ),
                        ],
                    ),
                    if duzenleniyor {
                        duzenleme(m, id)
                    } else {
                        ekleme(m, o, id)
                    },
                    eger(o.n("total") > 0.0, || ilerleme(o)),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"marginTop":16}}"##),
                vec![
                    e(
                        "p",
                        sj(r##"{"style":{"fontSize":14,"fontWeight":700,"marginBottom":10}}"##),
                        vec![t("make_payment")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":8}}"##),
                        vec![
                            e(
                                "input",
                                sjv(
                                    r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1,"fontFamily":"var(--mono)","fontSize":15,"fontWeight":700}}"##,
                                    vec![
                                        t("amount_ph"),
                                        m.v("dpA").clone(),
                                        hv("dpA"),
                                        enter("payDt", vec![id.clone()]),
                                    ],
                                ),
                                vec![],
                            ),
                            e(
                                "button",
                                sjv(
                                    r##"{"onClick":"¤0","style":{"padding":"12px 20px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#3b82f6,#6366f1)","color":"#fff","fontSize":14,"fontWeight":700,"cursor":"pointer","boxShadow":"0 4px 20px var(--blueglow)"}}"##,
                                    vec![h("payDt", vec![id.clone()])],
                                ),
                                vec![t("pay_btn")],
                            ),
                        ],
                    ),
                ],
            ),
            eger(!odemeler.is_empty(), || {
                e("div", sj(r##"{"style":{"marginTop":16}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":14,"fontWeight":700,"marginBottom":10}}"##), vec![t("payment_history")]),
            e("div", sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":5}}"##), vec![liste(odemeler.iter().rev().take(10).map(|p| {
                let p = M(p);
                e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":10,"padding":"10px 13px","borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)"}}"##, vec![p.v("id").clone()]), vec![
                    e("span", sj(r##"{}"##), vec![json!("💳")]),
                    e("span", sj(r##"{"style":{"flex":1,"color":"var(--sub)","fontSize":12,"fontFamily":"var(--mono)"}}"##), vec![p.v("date").clone()]),
                    e("span", sj(r##"{"className":"num glow-green","style":{"fontSize":13,"fontWeight":700}}"##), vec![json!("-"), para(p.v("amount"))]),
                ])
            }).collect())]),
        ])
            }),
        ],
    )
}

fn hesaplayici(m: M, o: M) -> Value {
    let remain = js::max(0.0, ya_sifir(o.v("total")) - ya_sifir(o.v("paid")));
    let ic = if remain <= 0.0 {
        e(
            "p",
            sj(
                r##"{"style":{"color":"var(--green)","fontSize":13,"fontWeight":700,"textAlign":"center","padding":"8px 0"}}"##,
            ),
            vec![json!("✅ "), t("no_debt_remain")],
        )
    } else {
        let pay = sayi::parse_num(Some(m.v("calcPay")));
        let months = if pay > 0.0 { Some(remain / pay) } else { None };
        let tr = m.s("lang") == "tr";
        e(
            "div",
            sj(r##"{}"##),
            vec![
                e(
                    "div",
                    sj(r##"{"style":{"display":"flex","gap":8,"marginBottom":12}}"##),
                    vec![
                        e(
                            "input",
                            sjv(
                                r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"flex":1,"fontFamily":"var(--mono)","fontSize":15,"fontWeight":700}}"##,
                                vec![t("monthly_pay"), m.v("calcPay").clone(), hv("calcPay")],
                            ),
                            vec![],
                        ),
                        e(
                            "span",
                            sj(
                                r##"{"style":{"display":"flex","alignItems":"center","color":"var(--sub)","fontFamily":"var(--mono)","fontWeight":700,"fontSize":16}}"##,
                            ),
                            vec![m.v("sym").clone()],
                        ),
                    ],
                ),
                match months {
                    None => Value::Null,
                    Some(ay) => {
                        let min_fd = if (ay - js_round(ay)).abs() < 0.01 {
                            0
                        } else {
                            1
                        };
                        e(
                            "div",
                            sj(
                                r##"{"style":{"display":"grid","gridTemplateColumns":"1fr 1fr","gap":8}}"##,
                            ),
                            vec![
                                e(
                                    "div",
                                    sj(
                                        r##"{"style":{"padding":14,"borderRadius":"var(--radius-sm)","background":"rgba(59,130,246,0.08)","border":"1px solid rgba(59,130,246,0.2)","textAlign":"center"}}"##,
                                    ),
                                    vec![
                                        e(
                                            "p",
                                            sj(
                                                r##"{"className":"num","style":{"fontSize":28,"fontWeight":800,"color":"var(--blue2)"}}"##,
                                            ),
                                            vec![sjv(
                                                r##"{"$y":"¤0","o":{"minimumFractionDigits":"¤1","maximumFractionDigits":2}}"##,
                                                vec![json!(js::sayi(ay)), json!(min_fd)],
                                            )],
                                        ),
                                        e(
                                            "p",
                                            sj(
                                                r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":600,"marginTop":4}}"##,
                                            ),
                                            vec![json!(if tr { "ay" } else { "months" })],
                                        ),
                                    ],
                                ),
                                e(
                                    "div",
                                    sj(
                                        r##"{"style":{"padding":14,"borderRadius":"var(--radius-sm)","background":"rgba(255,68,102,0.08)","border":"1px solid rgba(255,68,102,0.2)","textAlign":"center"}}"##,
                                    ),
                                    vec![
                                        e(
                                            "p",
                                            sj(
                                                r##"{"className":"num","style":{"fontSize":18,"fontWeight":800,"color":"var(--red)"}}"##,
                                            ),
                                            vec![para(&js::sayi(remain))],
                                        ),
                                        e(
                                            "p",
                                            sj(
                                                r##"{"style":{"fontSize":10,"color":"var(--sub)","fontWeight":600,"marginTop":4}}"##,
                                            ),
                                            vec![json!(if tr {
                                                "toplam ödenecek"
                                            } else {
                                                "total to pay"
                                            })],
                                        ),
                                    ],
                                ),
                            ],
                        )
                    }
                },
            ],
        )
    };
    e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":18,"marginTop":16}}"##),
        vec![
            e(
                "p",
                sj(r##"{"style":{"fontSize":14,"fontWeight":700,"marginBottom":14}}"##),
                vec![k(vec![json!("🧮 "), t("debt_calc")])],
            ),
            ic,
        ],
    )
}

/// Borc sekmesi.
pub fn sekme(m: M) -> Value {
    let ad_id = m.v("aD");
    let borclar = m.d("debts");
    let sec = borclar
        .iter()
        .find(|d| d.get("id") == Some(ad_id))
        .or_else(|| borclar.first())
        .map(M);
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px"},"className":"fade-in"}"##),
        vec![
            ust_kart(m),
            secici(m, ad_id),
            eger(m.b("adM"), || yeni_borc(m)),
            sec.map_or(Value::Null, |o| secili_borc(m, o)),
            sec.map_or(Value::Null, |o| hesaplayici(m, o)),
        ],
    )
}

//! Butce sekmesi gorunumu (eski `tab==="butce"` htm blogunun birebir karsiligi).
//!
//! JS'ten gelen hazir degerler (uygulama genelinde ortak, `useMemo`): `incMKlabel`, `incMKval`,
//! `incMKEntries`, `incHistMonths`, `cTo`, `nets` (`mComp[].net`). Satir ici turetilmis degerler
//! (gecmis ay toplami, birikim yuzdesi, limit yuzdesi) burada hesaplanir.

use super::{M, e, eger, enter, h, hv, k, liste, para, sj, sjv, t, yuva};
use crate::js;
use serde_json::{Value, json};

const SATIR_IKON: &str = r##"{"style":{"fontSize":17}}"##;
const IPTAL: &str = r##"{"onClick":"¤0","style":{"padding":"10px 14px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"cursor":"pointer"}}"##;

/// JS `x || 0` (sayi).
fn ya_sifir(v: Option<&Value>) -> f64 {
    if js::dogru(v) { js::number(v) } else { 0.0 }
}

/// `toFixed` ozel nesnesi.
fn sabit(x: f64, d: u32) -> Value {
    sjv(
        r##"{"$x":"¤0","d":"¤1"}"##,
        vec![json!(js::sayi(x)), json!(d)],
    )
}

fn gelir_ay_secici(m: M) -> Value {
    let inc = m.s("incMK");
    let cmk = m.s("cMK");
    let son = inc >= cmk;
    let ok = r##"{"onClick":"¤0","style":{"width":30,"height":30,"borderRadius":8,"background":"var(--card2)","border":"1px solid var(--border)","color":"var(--sub)","display":"flex","alignItems":"center","justifyContent":"center","fontSize":13,"cursor":"pointer"}}"##;
    let mut ileri = sjv(ok, vec![h("incNext", vec![])]);
    if let Some(s) = ileri.get_mut("style").and_then(Value::as_object_mut) {
        s.insert("opacity".into(), json!(if son { 0.2 } else { 1.0 }));
    }
    e(
        "div",
        sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"marginBottom":12}}"##),
        vec![
            e(
                "button",
                sjv(ok, vec![h("incPrev", vec![])]),
                vec![json!("◀")],
            ),
            e(
                "span",
                sjv(
                    r##"{"style":{"flex":1,"textAlign":"center","fontSize":13,"fontWeight":700,"color":"¤0"}}"##,
                    vec![json!(if inc == cmk {
                        "var(--green)"
                    } else {
                        "var(--txt)"
                    })],
                ),
                vec![m.v("incMKlabel").clone()],
            ),
            e("button", ileri, vec![json!("▶")]),
        ],
    )
}

fn gelir_formu(m: M) -> Value {
    let icat = m.v("iCat");
    let kategoriler: Vec<Value> = m.dm("ICC").iter().map(|ic| {
        let act = ic.v("id") == icat;
        let renk = ic.s("color");
        e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"padding":"8px 4px","borderRadius":10,"border":"¤2","background":"¤3","fontSize":10,"fontWeight":700,"color":"¤4","cursor":"pointer","display":"flex","flexDirection":"column","alignItems":"center","gap":3}}"##, vec![
            ic.v("id").clone(),
            h("setICat", vec![ic.v("id").clone()]),
            json!(format!("2px solid {}", if act { renk } else { "transparent" })),
            json!(if act { format!("{renk}18") } else { "var(--card)".into() }),
            json!(if act { renk } else { "var(--sub)" }),
        ]), vec![
            e("span", sj(SATIR_IKON), vec![ic.v("icon").clone()]),
            ic.v("label").clone(),
        ])
    }).collect();
    e(
        "div",
        sj(
            r##"{"style":{"display":"flex","flexDirection":"column","gap":8,"padding":14,"background":"var(--card2)","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","marginTop":12}}"##,
        ),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(3,1fr)","gap":5}}"##,
                ),
                vec![liste(kategoriler)],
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
                                m.v("iAmt").clone(),
                                hv("iAmt"),
                                enter("addIncEntry", vec![]),
                            ],
                        ),
                        vec![],
                    ),
                    e(
                        "span",
                        sj(
                            r##"{"style":{"display":"flex","alignItems":"center","fontSize":18,"color":"var(--sub)","fontWeight":700,"fontFamily":"var(--mono)"}}"##,
                        ),
                        vec![m.v("sym").clone()],
                    ),
                ],
            ),
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3"}"##,
                    vec![
                        t("note_opt"),
                        m.v("iNote").clone(),
                        hv("iNote"),
                        enter("addIncEntry", vec![]),
                    ],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":8}}"##),
                vec![
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#059669,#0d9488)","color":"#fff","fontSize":13,"fontWeight":700,"cursor":"pointer","boxShadow":"0 4px 16px rgba(6,255,165,0.3)"}}"##,
                            vec![h("addIncEntry", vec![])],
                        ),
                        vec![t("save_btn")],
                    ),
                    e(
                        "button",
                        sjv(IPTAL, vec![h("closeIF", vec![])]),
                        vec![t("cancel")],
                    ),
                ],
            ),
        ],
    )
}

fn gelir_kalemleri(m: M) -> Value {
    let icc = m.d("ICC");
    let satirlar: Vec<Value> = m.dm("incMKEntries").iter().map(|g| {
        let ic = M(icc.iter().find(|x| x.get("id") == Some(g.v("category"))).or(icc.last()).unwrap_or(&Value::Null));
        e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":10,"padding":"9px 12px","borderRadius":"var(--radius-sm)","background":"var(--card2)","border":"1px solid var(--border)"}}"##, vec![g.v("id").clone()]), vec![
            e("span", sj(SATIR_IKON), vec![ic.v("icon").clone()]),
            e("div", sj(r##"{"style":{"flex":1}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":12,"fontWeight":600}}"##), vec![ic.v("label").clone()]),
                if g.b("note") {
                    e("span", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","marginLeft":6}}"##), vec![g.v("note").clone()])
                } else {
                    g.v("note").clone()
                },
            ]),
            e("span", sj(r##"{"className":"num glow-green","style":{"fontSize":13,"fontWeight":700}}"##), vec![para(g.v("amount"))]),
            e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--dim)","fontSize":16,"padding":"2px 5px"}}"##, vec![h("delIncEntry", vec![g.v("id").clone()])]), vec![json!("×")]),
        ])
    }).collect();
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":5,"marginTop":10}}"##),
        vec![liste(satirlar)],
    )
}

fn gelir_gecmisi(m: M) -> Value {
    let girdiler = m.d("incomeEntries");
    let gelirler = m.v("incomes");
    let mn = m.d("MN");
    let cmk = m.s("cMK");
    let inc = m.s("incMK");
    let satirlar: Vec<Value> = m.d("incHistMonths").iter().map(|mkv| {
        let mk = mkv.as_str().unwrap_or("");
        let mut pp = mk.split('-');
        let yil = pp.next().unwrap_or("");
        let ay = pp.next().map_or(f64::NAN, |x| js::number(Some(&json!(x))));
        let ince: Vec<&Value> = girdiler.iter().filter(|g| g.get("monthKey") == Some(mkv)).collect();
        let v = if ince.is_empty() {
            match gelirler.get(mk) {
                Some(x) if js::dogru(Some(gelirler)) && js::dogru(Some(x)) => x.clone(),
                _ => json!(0),
            }
        } else {
            js::sayi(ince.iter().fold(0.0, |s, g| s + js::number(g.get("amount"))))
        };
        let is_c = mk == cmk;
        let ay_adi = if ay.is_finite() && ay >= 1.0 && ay.fract() == 0.0 {
            mn.get(ay as usize - 1).map_or("undefined".to_string(), |x| js::string(Some(x)))
        } else {
            "undefined".into()
        };
        e("div", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"display":"flex","justifyContent":"space-between","padding":"6px 8px","cursor":"pointer","borderRadius":6,"background":"¤2"}}"##, vec![
            mkv.clone(),
            h("selIncMK", vec![mkv.clone()]),
            json!(if mk == inc { "var(--card2)" } else { "transparent" }),
        ]), vec![
            e("span", sjv(r##"{"style":{"fontSize":12,"color":"¤0","fontWeight":"¤1"}}"##, vec![json!(if is_c { "var(--txt)" } else { "var(--sub)" }), json!(if is_c { 700 } else { 500 })]), vec![
                json!(format!("{ay_adi} {yil}")),
                if is_c { k(vec![json!(" "), t("this_month")]) } else { json!("") },
            ]),
            e("span", sj(r##"{"className":"num glow-green","style":{"fontSize":12,"fontWeight":700}}"##), vec![para(&v)]),
        ])
    }).collect();
    e(
        "div",
        sj(r##"{"style":{"marginTop":12,"borderTop":"1px solid var(--border)","paddingTop":12}}"##),
        vec![
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":10,"color":"var(--dim)","fontWeight":700,"letterSpacing":"0.05em","textTransform":"uppercase","marginBottom":8}}"##,
                ),
                vec![t("income_history")],
            ),
            liste(satirlar),
        ],
    )
}

fn gelir(m: M) -> Value {
    let val = m.n("incMKval");
    let var = val > 0.0;
    let kalem_var = !m.d("incMKEntries").is_empty();
    e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":18,"marginBottom":16}}"##),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":14}}"##,
                ),
                vec![
                    e(
                        "p",
                        sj(r##"{"style":{"fontSize":14,"fontWeight":700}}"##),
                        vec![t("income_mgmt")],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"padding":"7px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(6,255,165,0.3)","background":"rgba(6,255,165,0.08)","color":"var(--green)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##,
                            vec![h("toggleIF", vec![])],
                        ),
                        vec![t("add_income")],
                    ),
                ],
            ),
            gelir_ay_secici(m),
            e(
                "p",
                sjv(
                    r##"{"className":"num","style":{"fontSize":28,"fontWeight":800,"color":"¤0","textShadow":"¤1","marginBottom":"¤2"}}"##,
                    vec![
                        json!(if var { "var(--green)" } else { "var(--dim)" }),
                        json!(if var {
                            "0 0 20px var(--greenglow)"
                        } else {
                            "none"
                        }),
                        json!(if kalem_var { 12 } else { 0 }),
                    ],
                ),
                vec![if var {
                    para(m.v("incMKval"))
                } else {
                    t("not_entered")
                }],
            ),
            eger(m.b("showIF"), || gelir_formu(m)),
            eger(kalem_var, || gelir_kalemleri(m)),
            eger(!kalem_var && !m.d("incHistMonths").is_empty(), || {
                gelir_gecmisi(m)
            }),
        ],
    )
}

fn birikim(m: M) -> Value {
    let sv = m.m("savings");
    let goal = sv.n("goal");
    let show = m.b("showGoal");
    let form = eger(show, || {
        e(
            "div",
            sj(
                r##"{"style":{"display":"flex","flexDirection":"column","gap":8,"marginBottom":12}}"##,
            ),
            vec![
                e(
                    "input",
                    sjv(
                        r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3"}"##,
                        vec![
                            t("goal_name_ph"),
                            m.v("goalLbl").clone(),
                            hv("goalLbl"),
                            enter("saveGoal", vec![]),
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
                                r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1,"fontFamily":"var(--mono)","fontWeight":700}}"##,
                                vec![
                                    t("goal_amount_ph"),
                                    m.v("goalAmt").clone(),
                                    hv("goalAmt"),
                                    enter("saveGoal", vec![]),
                                ],
                            ),
                            vec![],
                        ),
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"padding":"11px 16px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#f59e0b,#f97316)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                                vec![h("saveGoal", vec![])],
                            ),
                            vec![t("save_btn")],
                        ),
                    ],
                ),
            ],
        )
    });
    let ilerleme = eger(goal > 0.0, || {
        let birikti = m
            .d("nets")
            .iter()
            .fold(0.0, |s, n| s + js::max(0.0, js::number(Some(n))));
        let pct = js::min(100.0, (birikti / goal) * 100.0);
        let etiket = if js::dogru(Some(sv.v("label"))) {
            sv.v("label").clone()
        } else {
            json!("Hedef")
        };
        e(
            "div",
            sj(r##"{}"##),
            vec![
                e(
                    "div",
                    sj(
                        r##"{"style":{"display":"flex","justifyContent":"space-between","marginBottom":8}}"##,
                    ),
                    vec![
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":13,"fontWeight":700}}"##),
                            vec![etiket],
                        ),
                        e(
                            "span",
                            sj(
                                r##"{"className":"num","style":{"fontSize":12,"color":"var(--sub)"}}"##,
                            ),
                            vec![k(vec![
                                para(&js::sayi(birikti)),
                                json!(" / "),
                                para(sv.v("goal")),
                            ])],
                        ),
                    ],
                ),
                e(
                    "div",
                    sj(
                        r##"{"style":{"height":18,"background":"var(--card2)","borderRadius":9,"overflow":"hidden","border":"1px solid var(--border)","marginBottom":8}}"##,
                    ),
                    vec![e(
                        "div",
                        sjv(
                            r##"{"style":{"height":"100%","width":"¤0","background":"linear-gradient(90deg,#f59e0b,#f97316)","borderRadius":9,"transition":"width 0.6s cubic-bezier(0.34,1.56,0.64,1)","boxShadow":"0 0 12px rgba(245,158,11,0.5)","display":"flex","alignItems":"center","justifyContent":"center"}}"##,
                            vec![json!(format!("{}%", js::sayi_metni(pct)))],
                        ),
                        vec![eger(pct > 18.0, || {
                            e(
                                "span",
                                sj(
                                    r##"{"style":{"fontSize":9,"fontWeight":800,"color":"#1a0a00"}}"##,
                                ),
                                vec![k(vec![sabit(pct, 0), json!("%")])],
                            )
                        })],
                    )],
                ),
                e(
                    "div",
                    sj(r##"{"style":{"display":"flex","justifyContent":"space-between"}}"##),
                    vec![
                        e(
                            "span",
                            sj(r##"{"style":{"fontSize":11,"color":"var(--sub)"}}"##),
                            vec![k(vec![sabit(pct, 1), t("completed")])],
                        ),
                        e(
                            "span",
                            sjv(
                                r##"{"style":{"fontSize":11,"fontWeight":700,"color":"¤0"}}"##,
                                vec![json!(if pct >= 100.0 {
                                    "var(--green)"
                                } else {
                                    "var(--amber)"
                                })],
                            ),
                            vec![if pct >= 100.0 {
                                t("goal_reached")
                            } else {
                                k(vec![
                                    para(&js::sayi(js::max(0.0, goal - birikti))),
                                    json!(" "),
                                    t("left"),
                                ])
                            }],
                        ),
                    ],
                ),
            ],
        )
    });
    let sifir = sv.v("goal").as_f64() == Some(0.0);
    e(
        "div",
        sj(r##"{"className":"glass","style":{"padding":18,"marginBottom":16}}"##),
        vec![
            e(
                "div",
                sj(
                    r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":12}}"##,
                ),
                vec![
                    e(
                        "p",
                        sj(r##"{"style":{"fontSize":14,"fontWeight":700}}"##),
                        vec![t("savings_goal")],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"padding":"6px 12px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                            vec![h("toggleGoal", vec![])],
                        ),
                        vec![t(if goal > 0.0 { "edit_goal" } else { "set_goal" })],
                    ),
                ],
            ),
            form,
            ilerleme,
            eger(sifir && !show, || {
                e(
                    "p",
                    sj(
                        r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"10px 0"}}"##,
                    ),
                    vec![t("no_goal")],
                )
            }),
        ],
    )
}

fn limitler(m: M) -> Vec<Value> {
    let cto = m.v("cTo");
    let butceler = m.v("budgets");
    let be = m.v("bE");
    let satirlar: Vec<Value> = m.dm("cats").iter().map(|c| {
        let id = c.v("id");
        let anahtar = js::string(Some(id));
        let sp = ya_sifir(cto.get(&anahtar));
        let b = ya_sifir(butceler.get(&anahtar));
        let p = if b > 0.0 { js::min(100.0, (sp / b) * 100.0) } else { 0.0 };
        let ov = b > 0.0 && sp > b;
        let acik = be == id;
        let renk = c.v("color");
        let mut tutar = vec![para(&js::sayi(sp))];
        if b > 0.0 {
            tutar.push(json!(" / "));
            tutar.push(para(&js::sayi(b)));
        } else {
            tutar.push(json!(""));
        }
        e("div", sjv(r##"{"key":"¤0","style":{"padding":"12px 0","borderBottom":"1px solid var(--border)"}}"##, vec![id.clone()]), vec![
            e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"marginBottom":6}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":18}}"##), vec![c.v("icon").clone()]),
                e("span", sj(r##"{"style":{"flex":1,"fontSize":13,"fontWeight":600}}"##), vec![c.v("label").clone()]),
                e("span", sjv(r##"{"className":"num","style":{"fontSize":11,"color":"¤0"}}"##, vec![json!(if ov { "var(--red)" } else { "var(--sub)" })]), vec![k(tutar)]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"4px 9px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":600,"cursor":"pointer"}}"##, vec![h("toggleBE", vec![id.clone()])]), vec![
                    if acik { json!("✕") } else if b > 0.0 { json!("✏️") } else { t("limit_btn") },
                ]),
            ]),
            eger(acik, || e("div", sj(r##"{"style":{"display":"flex","gap":6,"marginBottom":6}}"##), vec![
                e("input", sjv(r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1,"fontFamily":"var(--mono)","fontWeight":700}}"##, vec![t("limit_btn"), m.v("bI").clone(), hv("bI"), enter("svBud", vec![id.clone()])]), vec![]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"9px 14px","borderRadius":"var(--radius-xs)","background":"var(--blue)","color":"#fff","fontSize":11,"fontWeight":700,"cursor":"pointer","border":"none"}}"##, vec![h("svBud", vec![id.clone()])]), vec![t("save_btn")]),
                eger(b > 0.0, || e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"9px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.08)","color":"var(--red)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##, vec![h("removeBud", vec![id.clone()])]), vec![json!("🗑️")])),
            ])),
            eger(b > 0.0, || e("div", sj(r##"{"className":"prog-track"}"##), vec![
                e("div", sjv(r##"{"className":"prog-bar","style":{"width":"¤0","background":"¤1","boxShadow":"¤2"}}"##, vec![
                    json!(format!("{}%", js::sayi_metni(p))),
                    if ov { json!("var(--red)") } else if p > 80.0 { json!("var(--amber)") } else { renk.clone() },
                    json!(if ov { "0 0 8px var(--redglow)" } else if p > 80.0 { "0 0 8px rgba(245,158,11,0.4)" } else { "none" }),
                ]), vec![]),
            ])),
        ])
    }).collect();
    vec![
        e(
            "p",
            sj(
                r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--sub)","letterSpacing":"0.06em","textTransform":"uppercase","marginBottom":12}}"##,
            ),
            vec![t("cat_limits")],
        ),
        liste(satirlar),
    ]
}

fn profiller(m: M) -> Value {
    let show = m.b("showProf");
    let profs = m.dm("profiles");
    let tr = m.s("lang") == "tr";
    e("div", sj(r##"{"style":{"marginTop":20}}"##), vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":12}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--sub)","letterSpacing":"0.06em","textTransform":"uppercase"}}"##), vec![t("budget_profile")]),
            e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"6px 12px","borderRadius":"var(--radius-xs)","border":"1px dashed rgba(99,102,241,0.4)","background":"rgba(99,102,241,0.06)","color":"var(--purple)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##, vec![h("toggleProf", vec![])]), vec![t("new_profile")]),
        ]),
        eger(show, || e("div", sj(r##"{"className":"glass","style":{"padding":14,"marginBottom":12,"borderColor":"rgba(99,102,241,0.25)"}}"##), vec![
            e("input", sjv(r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"marginBottom":8}}"##, vec![t("profile_name"), m.v("profName").clone(), hv("profName")]), vec![]),
            e("p", sj(r##"{"style":{"fontSize":10,"color":"var(--dim)","marginBottom":8}}"##), vec![json!(if tr { "Mevcut limitler bu profile kaydedilecek" } else { "Current limits will be saved to this profile" })]),
            e("div", sj(r##"{"style":{"display":"flex","gap":6}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#6366f1,#8b5cf6)","color":"#fff","fontSize":13,"fontWeight":700,"cursor":"pointer"}}"##, vec![h("saveProf", vec![])]), vec![t("save_profile")]),
                e("button", sjv(IPTAL, vec![h("closeProf", vec![])]), vec![t("cancel")]),
            ]),
        ])),
        eger(profs.is_empty() && !show, || e("p", sj(r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"12px 0"}}"##), vec![t("no_profiles")])),
        liste(profs.iter().map(|p| {
            e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":10,"padding":"10px 13px","borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)","marginBottom":5}}"##, vec![p.v("id").clone()]), vec![
                e("span", sj(r##"{"style":{"fontSize":16}}"##), vec![json!("📋")]),
                e("span", sj(r##"{"style":{"flex":1,"fontSize":13,"fontWeight":600}}"##), vec![p.v("name").clone()]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"5px 11px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(6,255,165,0.3)","background":"rgba(6,255,165,0.06)","color":"var(--green)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##, vec![h("loadProf", vec![p.v("id").clone()])]), vec![t("load_profile")]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--dim)","fontSize":16,"padding":"4px 6px"}}"##, vec![h("delProf", vec![p.v("id").clone()])]), vec![json!("×")]),
            ])
        }).collect()),
    ])
}

/// Butce sekmesi.
pub fn sekme(m: M) -> Value {
    let mut cocuklar = vec![gelir(m), birikim(m), yuva("rec", vec![])];
    cocuklar.extend(limitler(m));
    cocuklar.push(profiller(m));
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px"},"className":"fade-in"}"##),
        cocuklar,
    )
}

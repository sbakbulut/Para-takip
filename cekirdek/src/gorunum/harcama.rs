//! Harcama sekmesi gorunumu (v13.0 htm sablonunun birebir karsiligi).

use super::{M, bos, e, eger, enter, h, he, hv, iki, k, liste, para, sj, sjv, t, yuva};
use crate::js;
use serde_json::{Value, json};

fn tr(m: M) -> bool {
    m.s("lang") == "tr"
}

/// Ay adi (`MN[i]`).
fn ay(m: M, i: f64) -> Value {
    m.d("MN").get(i as usize).cloned().unwrap_or(Value::Null)
}

fn renk(c: M) -> String {
    c.s("color").to_string()
}

fn bekleyen(m: M) -> Value {
    let kayitlar = m.dm("pendingRecs");
    eger(!kayitlar.is_empty(), || {
        e("div", sj(r##"{"style":{"marginBottom":16,"borderRadius":"var(--radius)","padding":14,"background":"rgba(168,85,247,0.08)","border":"1px solid rgba(168,85,247,0.2)"}}"##), vec![
            e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"marginBottom":10}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":16}}"##), vec![json!("🔔")]),
                e("span", sj(r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--purple)"}}"##), vec![t("this_month_due")]),
                e("span", sj(r##"{"style":{"marginLeft":"auto","fontSize":11,"background":"rgba(168,85,247,0.2)","color":"var(--purple)","padding":"2px 8px","borderRadius":20,"fontWeight":800}}"##), vec![json!(kayitlar.len())]),
            ]),
            liste(kayitlar.iter().map(|r| {
                let c = r.m("c");
                let id = r.v("id").clone();
                e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":10,"padding":"9px 12px","borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)","marginBottom":5}}"##, vec![json!(id)]), vec![
                    e("div", sjv(r##"{"style":{"width":32,"height":32,"borderRadius":8,"background":"¤0","display":"flex","alignItems":"center","justifyContent":"center","fontSize":16,"flexShrink":0}}"##, vec![json!(renk(c)+"20")]), vec![c.v("icon").clone()]),
                    e("div", sj(r##"{"style":{"flex":1}}"##), vec![
                        e("span", sj(r##"{"style":{"fontSize":12,"fontWeight":600,"display":"block"}}"##), vec![r.v("label").clone()]),
                        e("span", sj(r##"{"className":"num","style":{"fontSize":12,"color":"var(--purple)"}}"##), vec![para(r.v("amount"))]),
                    ]),
                    e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"7px 12px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#7c3aed,#a855f7)","color":"#fff","fontSize":11,"fontWeight":700,"cursor":"pointer","boxShadow":"0 4px 12px rgba(168,85,247,0.35)"}}"##, vec![json!(h("payRec", vec![id.clone()]))]), vec![t("add")]),
                    e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"7px 10px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":11,"cursor":"pointer"}}"##, vec![json!(h("skipRec", vec![id]))]), vec![t("skip")]),
                ])
            }).collect()),
        ])
    })
}

fn sablonlar(m: M) -> Value {
    let tpls = m.dm("tpls");
    let acik = m.b("showTpl");
    eger(!tpls.is_empty(), || {
        e("div", sj(r##"{"style":{"marginBottom":14}}"##), vec![
            e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":8}}"##), vec![
                e("span", sj(r##"{"style":{"fontSize":11,"color":"var(--sub)","fontWeight":700,"letterSpacing":"0.06em","textTransform":"uppercase"}}"##), vec![t("quick_add")]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--sub)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##, vec![json!(h("toggleTpl", vec![]))]), vec![t(if acik { "hide" } else { "edit" })]),
            ]),
            e("div", sj(r##"{"style":{"display":"flex","gap":6,"flexWrap":"wrap"}}"##), vec![
                liste(tpls.iter().map(|tp| {
                    let c = tp.m("c");
                    let id = tp.v("id").clone();
                    e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center"}}"##, vec![json!(id)]), vec![
                        e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"8px 12px","borderRadius":"¤1","background":"¤2","border":"¤3","color":"var(--txt)","fontSize":12,"fontWeight":600,"cursor":"pointer"}}"##, vec![json!(h("useTpl", vec![id.clone()])), json!(if acik {"10px 0 0 10px"} else {"10px"}), json!(renk(c)+"15"), json!(format!("1px solid {}35", renk(c)))]), vec![
                            k(vec![c.v("icon").clone(), json!(" "), para(tp.v("amount"))]),
                            eger(tp.b("note"), || e("span", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","marginLeft":4}}"##), vec![tp.v("note").clone()])),
                        ]),
                        eger(acik, || e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"8px","borderRadius":"0 10px 10px 0","background":"rgba(255,68,102,0.12)","border":"1px solid rgba(255,68,102,0.3)","borderLeft":"none","color":"var(--red)","fontSize":13,"cursor":"pointer"}}"##, vec![json!(h("delTpl", vec![id.clone()]))]), vec![json!("×")])),
                    ])
                }).collect()),
            ]),
        ])
    })
}

fn takvim(m: M) -> Value {
    let vm = m.m("vm");
    let (y, ay_i) = (vm.n("y"), vm.n("m"));
    let is_cm = m.b("isCM");
    let dt = m.s("dt");
    let bugun = m.s("tdy");
    let gun_veri = m.m("eDs");
    let gun_tuslari: Vec<Value> = (1..=m.n("dim").max(0.0) as i64)
        .map(|day| {
            let sp = gun_veri.v(&day.to_string());
            let sp_var = !sp.is_null();
            let sp_dogru = js::dogru(Some(sp));
            let is_t = is_cm && day as f64 == m.n("todayD");
            let dstr = format!("{}-{}-{}", js::sayi_metni(y), iki(ay_i + 1.0), iki(day as f64));
            let is_sel = dt == dstr;
            let is_fut = dstr.as_str() > bugun;
            let cls = format!(
                "cal-day{}{}",
                if is_sel {
                    " selected"
                } else if is_t && !is_sel {
                    " today"
                } else if sp_dogru {
                    " has-data"
                } else {
                    ""
                },
                if is_fut { " future" } else { "" }
            );
            let nokta = if sp_dogru {
                e("div", sjv(r##"{"style":{"width":4,"height":4,"borderRadius":2,"background":"¤0","marginTop":1}}"##, vec![json!(if is_sel {"rgba(255,255,255,0.8)"} else {"var(--red)"})]), vec![])
            } else if sp_var {
                sp.clone() // `0 && ...` -> "0"
            } else {
                Value::Null
            };
            e("button", sjv(r##"{"key":"¤0","onClick":"¤1","disabled":"¤2","className":"¤3"}"##, vec![json!(day), json!(h("selDay", vec![json!(dstr), json!(is_fut)])), json!(is_fut), json!(cls)]), vec![
                e("span", bos(), vec![json!(day)]),
                nokta,
            ])
        })
        .collect();
    let hizli: Vec<Value> = m
        .dm("quick")
        .iter()
        .map(|q| {
            let act = dt == q.s("d");
            e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"padding":"8px 14px","borderRadius":"var(--radius-xs)","border":"¤2","background":"¤3","color":"¤4","fontSize":12,"fontWeight":600,"cursor":"pointer","boxShadow":"¤5"}}"##, vec![json!(q.v("off")), json!(h("quickDay", vec![q.v("off").clone()])), json!("1px solid ".to_string()+(if act {"var(--blue)"} else {"var(--border)"})), json!(if act {"var(--blue)"} else {"var(--card)"}), json!(if act {"#fff"} else {"var(--sub)"}), json!(if act {"0 4px 12px var(--blueglow)"} else {"none"})]), vec![q.v("lbl").clone()])
        })
        .collect();
    let ok_tusu = sj(
        r##"{"width":32,"height":32,"borderRadius":8,"background":"var(--card)","border":"1px solid var(--border)","color":"var(--sub)","fontSize":14,"display":"flex","alignItems":"center","justifyContent":"center"}"##,
    );
    let mut sag = ok_tusu.clone();
    sag["opacity"] = json!(if is_cm { 0.2 } else { 1.0 });
    e("div", sj(r##"{"style":{"marginBottom":14}}"##), vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":10}}"##), vec![
            e("button", sjv(r##"{"onClick":"¤0","style":"¤1"}"##, vec![json!(h("prevMonth", vec![])), json!(ok_tusu)]), vec![json!("◀")]),
            e("span", sj(r##"{"style":{"fontSize":14,"fontWeight":700}}"##), vec![k(vec![ay(m, ay_i), json!(" "), vm.v("y").clone()])]),
            e("button", sjv(r##"{"onClick":"¤0","style":"¤1"}"##, vec![json!(h("nextMonth", vec![])), json!(sag)]), vec![json!("▶")]),
        ]),
        e("div", sj(r##"{"className":"glass","style":{"padding":"12px 10px"}}"##), vec![
            e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(7,1fr)","gap":3,"marginBottom":4}}"##), vec![
                liste(m.d("calDays").iter().map(|d| e("div", sjv(r##"{"key":"¤0","style":{"textAlign":"center","fontSize":9,"color":"var(--dim)","padding":"3px 0","fontWeight":700,"letterSpacing":"0.05em"}}"##, vec![json!(d)]), vec![d.clone()])).collect()),
            ]),
            e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(7,1fr)","gap":3}}"##), vec![
                liste((0..m.n("cs").max(0.0) as i64).map(|i| e("div", sjv(r##"{"key":"¤0"}"##, vec![json!(format!("e{i}"))]), vec![])).collect()),
                liste(gun_tuslari),
            ]),
        ]),
        e("div", sj(r##"{"style":{"display":"flex","gap":6,"marginTop":10,"flexWrap":"wrap"}}"##), vec![liste(hizli)]),
    ])
}

fn tarih_etiketi(m: M) -> Value {
    let edp = m.m("edp");
    k(vec![
        edp.v("d").clone(),
        json!(" "),
        ay(m, edp.n("m")),
        json!(" "),
        edp.v("y").clone(),
    ])
}

fn bugun_mu(m: M) -> bool {
    m.s("dt") == m.s("tdy")
}

fn kategori_secimi(m: M) -> Value {
    let cats = m.dm("cats");
    let secili = m.v("cat");
    e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(4,1fr)","gap":6,"marginBottom":14}}"##), vec![
        liste(cats.iter().map(|c| {
            let act = c.v("id") == secili;
            let r = renk(*c);
            e("button", sjv(r##"{"key":"¤0","onClick":"¤1","className":"¤2","style":{"borderColor":"¤3","boxShadow":"¤4","background":"¤5"}}"##, vec![json!(c.v("id")), json!(h("setCat", vec![c.v("id").clone()])), json!(format!("cat-pill{}", if act {" active"} else {""})), json!(if act {r.clone()} else {"transparent".into()}), json!(if act {format!("0 2px 16px {r}55")} else {"none".into()}), json!(if act {format!("{r}15")} else {"var(--card2)".into()})]), vec![
                e("span", sj(r##"{"style":{"fontSize":20}}"##), vec![c.v("icon").clone()]),
                e("span", sjv(r##"{"style":{"fontSize":9,"color":"¤0","fontWeight":700}}"##, vec![json!(if act {r.clone()} else {"var(--sub)".into()})]), vec![c.v("label").clone()]),
            ])
        }).collect()),
    ])
}

fn ikon_izgara(m: M, secili: &Value, isleyici: impl Fn(&Value) -> Value, ek: Value) -> Value {
    let mut stil = sj(
        r##"{"display":"grid","gridTemplateColumns":"repeat(10,1fr)","gap":3,"padding":6,"background":"var(--card2)","borderRadius":8}"##,
    );
    if let (Some(s), Some(x)) = (stil.as_object_mut(), ek.as_object()) {
        for (a, b) in x {
            s.insert(a.clone(), b.clone());
        }
    }
    e("div", sjv(r##"{"style":"¤0"}"##, vec![json!(stil)]), vec![liste(m.d("EM").iter().map(|em| {
        e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"fontSize":15,"background":"¤2","border":"none","borderRadius":6,"padding":4,"cursor":"pointer"}}"##, vec![json!(em), json!(isleyici(em)), json!(if em == secili {"var(--blue)"} else {"transparent"})]), vec![em.clone()])
    }).collect())])
}

fn kategori_duzenle(m: M) -> Value {
    let cats = m.dm("cats");
    let n = cats.len();
    let cip = m.v("cIP");
    let ecid = m.v("eCId");
    let satirlar: Vec<Value> = cats.iter().enumerate().map(|(i, c)| {
        let id = c.v("id").clone();
        let r = renk(*c);
        let ad = if &id == ecid {
            e("div", sj(r##"{"style":{"display":"flex","gap":4,"flex":1}}"##), vec![
                e("input", sjv(r##"{"className":"inp-field","type":"text","value":"¤0","onInput":"¤1","onKeyDown":"¤2","autoFocus":true,"style":{"flex":1}}"##, vec![json!(m.v("cNI")), json!(hv("cniInput")), json!(enter("renCat", vec![id.clone()]))]), vec![]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"background":"var(--blue)","borderRadius":"var(--radius-xs)","padding":"6px 12px","color":"#fff","fontSize":11,"cursor":"pointer","border":"none","fontWeight":700}}"##, vec![json!(h("renCat", vec![id.clone()]))]), vec![json!("✓")]),
            ])
        } else {
            e("span", sjv(r##"{"onClick":"¤0","style":{"flex":1,"fontSize":13,"cursor":"pointer","fontWeight":600,"overflow":"hidden","textOverflow":"ellipsis","whiteSpace":"nowrap"}}"##, vec![json!(h("editCatName", vec![id.clone()]))]), vec![c.v("label").clone()])
        };
        let ok = |yon: i64, son: bool, ok_metin: &str, ad: &str| {
            e("button", sjv(r##"{"type":"button","aria-label":"¤0","title":"¤1","disabled":"¤2","onClick":"¤3","style":{"width":27,"height":22,"padding":0,"border":"none","borderRadius":5,"background":"var(--card2)","color":"var(--sub)","fontSize":11,"lineHeight":1,"cursor":"¤4","opacity":"¤5"}}"##, vec![json!(t(ad)), json!(t(ad)), json!(son), json!(h("moveCat", vec![id.clone(), json!(yon)])), json!(if son {"default"} else {"pointer"}), json!(if son {0.35} else {1.0})]), vec![json!(ok_metin)])
        };
        e("div", sjv(r##"{"key":"¤0","style":{"marginBottom":5}}"##, vec![json!(id)]), vec![
            e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"padding":"10px 12px","borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)"}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"fontSize":20,"background":"¤1","border":"¤2","borderRadius":10,"padding":"5px 9px","cursor":"pointer","flexShrink":0}}"##, vec![json!(h("toggleCIP", vec![id.clone()])), json!(format!("{r}18")), json!(format!("2px solid {r}44"))]), vec![c.v("icon").clone()]),
                ad,
                e("div", sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":1,"flexShrink":0}}"##), vec![
                    ok(-1, i == 0, "▲", "move_up"),
                    ok(1, i == n - 1, "▼", "move_down"),
                ]),
                eger(n > 1 && &id != ecid, || e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--red)","fontSize":18,"cursor":"pointer","padding":"2px 6px"}}"##, vec![json!(h("delCat", vec![id.clone()]))]), vec![json!("×")])),
            ]),
            eger(&id == cip, || e("div", sj(r##"{"style":{"marginTop":4,"padding":12,"borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)"}}"##), vec![
                e("p", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","marginBottom":6,"fontWeight":700}}"##), vec![t("icon_lbl")]),
                ikon_izgara(m, c.v("icon"), |em| h("chgIc", vec![id.clone(), em.clone()]), sj(r##"{}"##)),
                e("p", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","margin":"10px 0 6px","fontWeight":700}}"##), vec![t("color_lbl")]),
                e("div", sj(r##"{"style":{"display":"flex","gap":7,"flexWrap":"wrap"}}"##), vec![liste(m.d("CL").iter().map(|cl| {
                    let s = c.v("color") == cl;
                    let cls = cl.as_str().unwrap_or("");
                    e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"width":28,"height":28,"borderRadius":8,"background":"¤2","border":"¤3","cursor":"pointer","boxShadow":"¤4","transform":"¤5","transition":"all 0.15s"}}"##, vec![json!(cl), json!(h("chgCl", vec![id.clone(), cl.clone()])), json!(cl), json!(if s {"2px solid #fff"} else {"2px solid transparent"}), json!(if s {format!("0 0 12px {cls}")} else {"none".into()}), json!(if s {"scale(1.2)"} else {"scale(1)"})]), vec![])
                }).collect())]),
            ])),
        ])
    }).collect();
    let ncc = m.s("ncC");
    let yeni = if !m.b("acM") {
        e(
            "button",
            sjv(
                r##"{"onClick":"¤0","style":{"width":"100%","marginTop":8,"padding":"12px","borderRadius":"var(--radius-sm)","border":"2px dashed rgba(6,255,165,0.3)","background":"transparent","color":"var(--green)","fontSize":13,"cursor":"pointer","fontWeight":700}}"##,
                vec![json!(h("openAcM", vec![]))],
            ),
            vec![t("new_cat")],
        )
    } else {
        e("div", sj(r##"{"className":"glass","style":{"padding":16,"marginTop":8}}"##), vec![
            eger(!js::kirp(m.s("ncN")).is_empty(), || e("div", sjv(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"padding":"10px 14px","borderRadius":"var(--radius-sm)","background":"¤0","border":"¤1","marginBottom":10}}"##, vec![json!(format!("{ncc}15")), json!(format!("1px solid {ncc}35"))]), vec![
                e("span", sj(r##"{"style":{"fontSize":22}}"##), vec![m.v("ncI").clone()]),
                e("span", sjv(r##"{"style":{"fontSize":14,"color":"¤0","fontWeight":700}}"##, vec![json!(ncc)]), vec![m.v("ncN").clone()]),
                e("span", sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","marginLeft":"auto"}}"##), vec![t("preview")]),
            ])),
            e("div", sj(r##"{"style":{"display":"flex","gap":8,"alignItems":"center","marginBottom":8}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"fontSize":24,"background":"¤1","border":"¤2","borderRadius":10,"padding":"6px 10px","cursor":"pointer","flexShrink":0}}"##, vec![json!(h("toggleSIP", vec![])), json!(format!("{ncc}18")), json!(format!("2px solid {ncc}44"))]), vec![m.v("ncI").clone()]),
                e("input", sjv(r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1}}"##, vec![json!(t("item_name")), json!(m.v("ncN")), json!(hv("ncnInput")), json!(enter("addCt", vec![]))]), vec![]),
            ]),
            eger(m.b("sIP"), || ikon_izgara(m, m.v("ncI"), |em| h("pickNcI", vec![em.clone()]), sj(r##"{"marginBottom":8}"##))),
            e("div", sj(r##"{"style":{"display":"flex","gap":7,"flexWrap":"wrap","marginBottom":10}}"##), vec![liste(m.d("CL").iter().map(|cl| {
                let s = cl.as_str() == Some(ncc);
                e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"width":28,"height":28,"borderRadius":8,"background":"¤2","border":"¤3","cursor":"pointer","transform":"¤4","transition":"all 0.15s"}}"##, vec![json!(cl), json!(h("setNcC", vec![cl.clone()])), json!(cl), json!(if s {"2px solid #fff"} else {"2px solid transparent"}), json!(if s {"scale(1.2)"} else {"scale(1)"})]), vec![])
            }).collect())]),
            e("div", sj(r##"{"style":{"display":"flex","gap":8}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"flex":1,"padding":"11px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,var(--blue),#6366f1)","color":"#fff","fontSize":14,"fontWeight":700,"cursor":"pointer"}}"##, vec![json!(h("addCt", vec![]))]), vec![t("add")]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"cursor":"pointer"}}"##, vec![json!(h("closeAcM", vec![]))]), vec![t("cancel")]),
            ]),
        ])
    };
    e(
        "div",
        sj(r##"{"style":{"marginBottom":14}}"##),
        vec![
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":10,"color":"var(--sub)","margin":"0 0 7px","paddingLeft":2}}"##,
                ),
                vec![t("category_order_hint")],
            ),
            liste(satirlar),
            yeni,
        ],
    )
}

/// Kategori dugmeleri (tekrarlayan formu: ilk 8 kategori).
fn kategori_ikonlari(m: M, secili: &Value, isleyici: &str, buyuk: bool) -> Value {
    e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(4,1fr)","gap":4,"marginBottom":8}}"##), vec![liste(
        m.dm("cats").iter().take(8).map(|c| {
            let act = c.v("id") == secili;
            let r = renk(*c);
            let mut stil = sjv(r##"{"padding":"¤0","borderRadius":"¤1","border":"¤2","background":"¤3","fontSize":18,"cursor":"pointer"}"##, vec![json!(if buyuk {"8px 4px"} else {"7px 4px"}), json!(if buyuk {10} else {9}), json!(format!("2px solid {}", if act {r.clone()} else {"transparent".into()})), json!(if act {format!("{r}18")} else {"var(--card2)".into()})]);
            if buyuk {
                stil["boxShadow"] = json!(if act { format!("0 0 10px {r}44") } else { "none".into() });
            }
            e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":"¤2"}"##, vec![json!(c.v("id")), json!(h(isleyici, vec![c.v("id").clone()])), json!(stil)]), vec![c.v("icon").clone()])
        }).collect(),
    )])
}

/// Tekrarlayan odemeler bolumu (`recurringSection`).
pub fn tekrarlayan(m: M) -> Value {
    let trm = tr(m);
    let form = m.b("recForm");
    let recs = m.dm("recs");
    let eri = m.v("eRId");
    let iptal = sj(
        r##"{"padding":"10px 14px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"cursor":"pointer"}"##,
    );
    e("div", sj(r##"{"style":{"marginTop":18,"marginBottom":16}}"##), vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":10}}"##), vec![
            e("p", sj(r##"{"style":{"fontSize":14,"fontWeight":700}}"##), vec![t("recurring")]),
            e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"7px 14px","borderRadius":"var(--radius-xs)","border":"1px dashed rgba(168,85,247,0.4)","background":"rgba(168,85,247,0.06)","color":"var(--purple)","fontSize":11,"fontWeight":700,"cursor":"pointer"}}"##, vec![json!(h("recFormToggle", vec![]))]), vec![
                if form { t("cancel") } else { json!(if trm {"+ Yeni"} else {"+ New"}) },
            ]),
        ]),
        e("p", sj(r##"{"style":{"fontSize":11,"color":"var(--sub)","marginBottom":10,"lineHeight":1.45}}"##), vec![json!(if trm {"Seçtiğin gün gelince harcama o ayın ilgili gününe otomatik eklenir."} else {"When the selected day arrives, the expense is added automatically for that month."})]),
        eger(form, || e("div", sj(r##"{"className":"glass","style":{"padding":14,"marginBottom":12,"borderColor":"rgba(168,85,247,0.25)"}}"##), vec![
            e("input", sjv(r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"marginBottom":8}}"##, vec![json!(t("rec_ph")), json!(m.v("recLbl")), json!(hv("recLbl")), json!(enter("addRec", vec![]))]), vec![]),
            e("div", sj(r##"{"style":{"display":"flex","gap":8,"marginBottom":8}}"##), vec![
                e("input", sjv(r##"{"className":"inp-field","type":"text","inputMode":"decimal","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"flex":1,"fontFamily":"var(--mono)","fontWeight":700}}"##, vec![json!(t("amount_ph")), json!(m.v("recAmt")), json!(hv("recAmt")), json!(enter("addRec", vec![]))]), vec![]),
                e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","gap":6,"padding":"10px 12px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--inp)"}}"##), vec![
                    e("span", sj(r##"{"style":{"fontSize":11,"color":"var(--sub)","fontWeight":600}}"##), vec![t("day_lbl")]),
                    e("input", sjv(r##"{"type":"number","min":"1","max":"31","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"width":36,"background":"none","border":"none","color":"var(--txt)","fontSize":13,"fontFamily":"var(--mono)","fontWeight":700,"textAlign":"center"}}"##, vec![json!(m.v("recDay")), json!(hv("recDay")), json!(enter("addRec", vec![]))]), vec![]),
                ]),
            ]),
            kategori_ikonlari(m, m.v("recCat"), "setRecCat", true),
            e("div", sj(r##"{"style":{"display":"flex","gap":8}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#7c3aed,#a855f7)","color":"#fff","fontSize":13,"fontWeight":700,"cursor":"pointer","boxShadow":"0 4px 16px var(--purpleglow)"}}"##, vec![json!(h("addRec", vec![]))]), vec![t("save_btn")]),
                e("button", sjv(r##"{"onClick":"¤0","style":"¤1"}"##, vec![json!(h("closeRecForm", vec![])), json!(iptal)]), vec![t("cancel")]),
            ]),
        ])),
        eger(recs.is_empty() && !form, || e("p", sj(r##"{"style":{"color":"var(--dim)","fontSize":12,"textAlign":"center","padding":"16px 0"}}"##), vec![t("no_recurring")])),
        liste(recs.iter().map(|r| {
            let id = r.v("id").clone();
            if &id == eri {
                return e("div", sjv(r##"{"key":"¤0","style":{"borderRadius":"var(--radius-sm)","padding":14,"background":"var(--bg3)","border":"2px solid var(--purple)","boxShadow":"0 0 0 4px var(--purpleglow)","marginBottom":6}}"##, vec![json!(id)]), vec![
                    e("input", sjv(r##"{"className":"inp-field","type":"text","value":"¤0","onInput":"¤1","onKeyDown":"¤2","autoFocus":true,"style":{"marginBottom":8}}"##, vec![json!(m.v("eRLbl")), json!(hv("eRLbl")), json!(enter("saveEditRec", vec![]))]), vec![]),
                    e("div", sj(r##"{"style":{"display":"flex","gap":8,"marginBottom":8}}"##), vec![
                        e("input", sjv(r##"{"className":"inp-field","type":"text","inputMode":"decimal","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"flex":1,"fontFamily":"var(--mono)","fontWeight":700},"placeholder":"¤3"}"##, vec![json!(m.v("eRAmt")), json!(hv("eRAmt")), json!(enter("saveEditRec", vec![])), json!(t("amount_ph"))]), vec![]),
                        e("div", sj(r##"{"style":{"display":"flex","alignItems":"center","gap":5,"padding":"9px 12px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--inp)"}}"##), vec![
                            e("span", sj(r##"{"style":{"fontSize":11,"color":"var(--sub)"}}"##), vec![t("day_lbl")]),
                            e("input", sjv(r##"{"type":"number","min":"1","max":"31","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"width":34,"background":"none","border":"none","color":"var(--txt)","fontSize":12,"fontFamily":"var(--mono)","fontWeight":700,"textAlign":"center"}}"##, vec![json!(m.v("eRDay")), json!(hv("eRDay")), json!(enter("saveEditRec", vec![]))]), vec![]),
                        ]),
                    ]),
                    kategori_ikonlari(m, m.v("eRCat"), "setERCat", false),
                    e("div", sj(r##"{"style":{"display":"flex","gap":6}}"##), vec![
                        e("button", sjv(r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#7c3aed,#a855f7)","color":"#fff","fontSize":13,"fontWeight":700,"cursor":"pointer"}}"##, vec![json!(h("saveEditRec", vec![]))]), vec![t("save")]),
                        e("button", sjv(r##"{"onClick":"¤0","style":"¤1"}"##, vec![json!(h("cancelERec", vec![])), json!(iptal.clone())]), vec![t("cancel")]),
                    ]),
                ]);
            }
            let c = r.m("c");
            let eklendi = r.b("isAddedThisMonth");
            let due = crate::sayi::prd(r.s("dueDate"));
            let dd = due["d"].clone();
            let dm = js::number(due.get("m"));
            let durum = if eklendi {
                json!(if trm {"Bu ay eklendi"} else {"Added this month"})
            } else if trm {
                k(vec![dd.clone(), json!(" "), ay(m, dm), json!(" tarihinde eklenecek")])
            } else {
                k(vec![json!("Will be added on "), ay(m, dm), json!(" "), dd.clone()])
            };
            let mut durum_stil = sj(r##"{"display":"inline-block","marginTop":5,"fontSize":10,"fontWeight":700,"padding":"3px 9px","borderRadius":20,"letterSpacing":"0.03em"}"##);
            durum_stil = super::birlestir(durum_stil, &if eklendi {
                sj(r##"{"background":"rgba(6,255,165,0.12)","color":"var(--green)","border":"1px solid rgba(6,255,165,0.25)"}"##)
            } else {
                sj(r##"{"background":"rgba(245,158,11,0.12)","color":"var(--amber)","border":"1px solid rgba(245,158,11,0.22)"}"##)
            });
            e("div", sjv(r##"{"key":"¤0","style":{"display":"flex","alignItems":"center","gap":10,"padding":"11px 13px","borderRadius":"var(--radius-sm)","background":"var(--card)","border":"1px solid var(--border)","marginBottom":6,"boxShadow":"¤1"}}"##, vec![json!(id), json!(if eklendi {"none"} else {"0 2px 12px rgba(245,158,11,0.12)"})]), vec![
                e("div", sjv(r##"{"style":{"width":36,"height":36,"borderRadius":10,"background":"¤0","display":"flex","alignItems":"center","justifyContent":"center","fontSize":18,"flexShrink":0}}"##, vec![json!(renk(c)+"20")]), vec![c.v("icon").clone()]),
                e("div", sj(r##"{"style":{"flex":1,"minWidth":0}}"##), vec![
                    e("span", sj(r##"{"style":{"fontSize":12,"fontWeight":700,"display":"block","color":"var(--txt)"}}"##), vec![r.v("label").clone()]),
                    e("span", sj(r##"{"className":"num","style":{"fontSize":12,"color":"var(--purple)"}}"##), vec![para(r.v("amount"))]),
                    e("span", sj(r##"{"style":{"fontSize":10,"color":"var(--dim)","display":"block","fontFamily":"var(--mono)"}}"##), vec![k(vec![t("every_month"), json!(" "), dd, t("day_suffix")])]),
                    e("span", sjv(r##"{"style":"¤0"}"##, vec![json!(durum_stil)]), vec![durum]),
                ]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--dim)","fontSize":13,"padding":"4px 5px","opacity":0.6}}"##, vec![json!(h("startEditRec", vec![id.clone()]))]), vec![json!("✏️")]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"color":"var(--dim)","fontSize":18,"padding":"4px 5px"}}"##, vec![json!(h("delRec", vec![id]))]), vec![json!("×")]),
            ])
        }).collect()),
    ])
}

/// Harcama satiri (`expRow`).
pub fn satir(m: M, x: M, tarih_goster: bool) -> Value {
    let id = x.v("id").clone();
    let ct = x.m("c");
    let r = renk(ct);
    if x.v("id") == m.v("eXId") {
        return e("div", sjv(r##"{"className":"edit-overlay fade-in","key":"¤0"}"##, vec![json!(id)]), vec![
            e("div", sj(r##"{"style":{"display":"flex","gap":8,"marginBottom":8}}"##), vec![
                e("input", sjv(r##"{"className":"inp-field","type":"text","inputMode":"decimal","value":"¤0","onInput":"¤1","onKeyDown":"¤2","autoFocus":true,"style":{"flex":1,"fontFamily":"var(--mono)","fontSize":16,"fontWeight":700},"placeholder":"¤3"}"##, vec![json!(m.v("eXAmt")), json!(hv("eXAmt")), json!(enter("saveEdit", vec![])), json!(t("amount_ph"))]), vec![]),
                e("input", sjv(r##"{"className":"inp-field","type":"text","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"flex":1},"placeholder":"¤3"}"##, vec![json!(m.v("eXNote")), json!(hv("eXNote")), json!(enter("saveEdit", vec![])), json!(t("note_ph"))]), vec![]),
            ]),
            e("div", sj(r##"{"style":{"display":"grid","gridTemplateColumns":"repeat(6,1fr)","gap":4,"marginBottom":8}}"##), vec![liste(m.dm("cats").iter().map(|c| {
                let act = c.v("id") == m.v("eXCat");
                let cr = renk(*c);
                e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"padding":"7px 2px","borderRadius":8,"border":"¤2","background":"¤3","fontSize":16,"cursor":"pointer","boxShadow":"¤4"}}"##, vec![json!(c.v("id")), json!(h("setEXCat", vec![c.v("id").clone()])), json!(format!("2px solid {}", if act {cr.clone()} else {"transparent".into()})), json!(if act {format!("{cr}22")} else {"var(--card2)".into()}), json!(if act {format!("0 0 10px {cr}66")} else {"none".into()})]), vec![c.v("icon").clone()])
            }).collect())]),
            e("div", sj(r##"{"style":{"display":"flex","gap":6}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#06ffa5,#00d084)","color":"#0a2a1a","fontSize":13,"fontWeight":700,"cursor":"pointer","boxShadow":"0 4px 16px rgba(6,255,165,0.3)"}}"##, vec![json!(h("saveEdit", vec![]))]), vec![t("save")]),
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"10px 14px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"cursor":"pointer"}}"##, vec![json!(h("cancelEdit", vec![]))]), vec![t("cancel")]),
            ]),
        ]);
    }
    let not_var = !js::kirp(x.s("note")).is_empty();
    let baslik = if not_var {
        x.v("note").clone()
    } else {
        ct.v("label").clone()
    };
    let meta = if not_var {
        k(vec![
            ct.v("icon").clone(),
            json!(" "),
            ct.v("label").clone(),
        ])
    } else {
        json!("")
    };
    let ne_zaman = if tarih_goster {
        x.v("date").clone()
    } else if x.b("time") {
        x.v("time").clone()
    } else {
        json!("")
    };
    e(
        "div",
        sjv(
            r##"{"className":"exp-row-wrap fade-in","key":"¤0"}"##,
            vec![json!(id)],
        ),
        vec![e(
            "div",
            sj(r##"{"className":"exp-row"}"##),
            vec![
                e(
                    "div",
                    sjv(
                        r##"{"style":{"width":38,"height":38,"borderRadius":10,"display":"flex","alignItems":"center","justifyContent":"center","fontSize":19,"background":"¤0","border":"¤1","flexShrink":0}}"##,
                        vec![json!(format!("{r}20")), json!(format!("1px solid {r}30"))],
                    ),
                    vec![ct.v("icon").clone()],
                ),
                e(
                    "div",
                    sj(r##"{"style":{"flex":1,"minWidth":0}}"##),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center"}}"##,
                            ),
                            vec![
                                e(
                                    "span",
                                    sj(
                                        r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--txt)","overflow":"hidden","textOverflow":"ellipsis","whiteSpace":"nowrap","paddingRight":8}}"##,
                                    ),
                                    vec![baslik],
                                ),
                                e(
                                    "span",
                                    sj(r##"{"className":"num num-sm glow-red"}"##),
                                    vec![para(x.v("amount"))],
                                ),
                            ],
                        ),
                        e(
                            "div",
                            sj(
                                r##"{"style":{"display":"flex","alignItems":"center","gap":8,"marginTop":3,"flexWrap":"wrap"}}"##,
                            ),
                            vec![
                                eger(not_var, || {
                                    e(
                                        "span",
                                        sjv(
                                            r##"{"style":{"color":"¤0","fontSize":10,"fontWeight":700,"background":"¤1","border":"¤2","borderRadius":999,"padding":"2px 7px"}}"##,
                                            vec![
                                                json!(r),
                                                json!(format!("{r}15")),
                                                json!(format!("1px solid {r}30")),
                                            ],
                                        ),
                                        vec![meta],
                                    )
                                }),
                                e(
                                    "span",
                                    sj(
                                        r##"{"style":{"color":"var(--dim)","fontSize":10,"fontFamily":"var(--mono)"}}"##,
                                    ),
                                    vec![ne_zaman],
                                ),
                            ],
                        ),
                    ],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"background":"none","border":"none","cursor":"pointer","padding":"6px","fontSize":14,"opacity":0.5,"lineHeight":1}}"##,
                        vec![json!(he("startEdit", vec![id.clone()]))],
                    ),
                    vec![json!("✏️")],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","title":"¤1","style":{"background":"none","border":"none","cursor":"pointer","padding":"6px","fontSize":11,"color":"var(--blue2)","opacity":0.85,"lineHeight":1,"fontWeight":800}}"##,
                        vec![
                            json!(he("dupExp", vec![id.clone()])),
                            json!(if tr(m) {
                                "Hızlı çoğalt"
                            } else {
                                "Duplicate"
                            }),
                        ],
                    ),
                    vec![json!("+1")],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"background":"none","border":"none","cursor":"pointer","padding":"6px","fontSize":14,"color":"var(--red)","opacity":0.7,"lineHeight":1}}"##,
                        vec![json!(he("delExp", vec![id]))],
                    ),
                    vec![json!("🗑️")],
                ),
            ],
        )],
    )
}

fn bos_kart(baslik: &str, alt: &str) -> Value {
    e(
        "div",
        sj(
            r##"{"className":"glass-sm","style":{"padding":"18px 14px","textAlign":"center","marginTop":6}}"##,
        ),
        vec![
            e(
                "p",
                sj(
                    r##"{"style":{"fontSize":13,"fontWeight":700,"color":"var(--txt)","marginBottom":4}}"##,
                ),
                vec![json!(baslik)],
            ),
            e(
                "p",
                sj(r##"{"style":{"fontSize":11,"color":"var(--sub)"}}"##),
                vec![json!(alt)],
            ),
        ],
    )
}

fn liste_bolumu(m: M) -> Value {
    let trm = tr(m);
    let ara = m.b("showSrch");
    let bugun = bugun_mu(m);
    let edp = m.m("edp");
    let baslik = if bugun {
        t("today_expenses")
    } else {
        k(vec![
            edp.v("d").clone(),
            json!(" "),
            ay(m, edp.n("m")),
            json!(" "),
            t("expenses_label"),
        ])
    };
    let srch_cat = m.v("srchCat");
    let hepsi = srch_cat == "all";
    let satirlar = if ara {
        let f = m.dm("filtered");
        if f.is_empty() {
            bos_kart(
                if trm {
                    "Aradığın gibi bir kayıt çıkmadı."
                } else {
                    "No matching record found."
                },
                if trm {
                    "Farklı bir kelime ya da kategori filtresi deneyebilirsin."
                } else {
                    "Try a different keyword or category filter."
                },
            )
        } else {
            e(
                "div",
                bos(),
                vec![liste(
                    f.iter().take(50).map(|x| satir(m, *x, true)).collect(),
                )],
            )
        }
    } else {
        let s = m.dm("sEx");
        if s.is_empty() {
            bos_kart(
                if trm {
                    "Bu gün için henüz harcama yok."
                } else {
                    "No expense added for this day yet."
                },
                if trm {
                    "İlk kaydı eklediğinde burada hemen görünecek."
                } else {
                    "Your first entry will appear here right away."
                },
            )
        } else {
            e(
                "div",
                bos(),
                vec![liste(s.iter().rev().map(|x| satir(m, *x, false)).collect())],
            )
        }
    };
    vec![
        e("div", sj(r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginTop":22,"marginBottom":10}}"##), vec![
            e("span", sj(r##"{"style":{"fontSize":14,"fontWeight":700}}"##), vec![baslik]),
            e("div", sj(r##"{"style":{"display":"flex","gap":6,"alignItems":"center"}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"width":34,"height":34,"borderRadius":"var(--radius-xs)","background":"¤1","border":"¤2","color":"¤3","fontSize":14,"display":"flex","alignItems":"center","justifyContent":"center"}}"##, vec![json!(h("toggleSrch", vec![])), json!(if ara {"var(--blue)"} else {"var(--card)"}), json!(format!("1px solid {}", if ara {"var(--blue)"} else {"var(--border)"})), json!(if ara {"#fff"} else {"var(--sub)"})]), vec![json!(if ara {"✕"} else {"🔍"})]),
                e("span", sj(r##"{"className":"num num-sm","style":{"color":"var(--sub)"}}"##), vec![para(if ara { m.v("filteredTotal") } else { m.v("tSe") })]),
            ]),
        ]),
        eger(ara, || e("div", sj(r##"{"style":{"marginBottom":10}}"##), vec![
            e("input", sjv(r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"marginBottom":8}}"##, vec![json!(t("search_ph")), json!(m.v("srchQ")), json!(hv("srchQ"))]), vec![]),
            e("div", sj(r##"{"style":{"display":"flex","gap":5,"flexWrap":"wrap"}}"##), vec![
                e("button", sjv(r##"{"onClick":"¤0","style":{"padding":"5px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##, vec![json!(h("setSrchCat", vec![json!("all")])), json!(format!("1px solid {}", if hepsi {"var(--blue)"} else {"var(--border)"})), json!(if hepsi {"var(--blue)"} else {"var(--card)"}), json!(if hepsi {"#fff"} else {"var(--sub)"})]), vec![t("all")]),
                liste(m.dm("cats").iter().map(|c| {
                    let act = srch_cat == c.v("id");
                    let r = renk(*c);
                    e("button", sjv(r##"{"key":"¤0","onClick":"¤1","style":{"padding":"5px 10px","borderRadius":"var(--radius-xs)","border":"¤2","background":"¤3","color":"¤4","fontSize":11,"cursor":"pointer"}}"##, vec![json!(c.v("id")), json!(h("setSrchCat", vec![if act { json!("all") } else { c.v("id").clone() }])), json!(format!("1px solid {}", if act {r.clone()} else {"var(--border)".into()})), json!(if act {format!("{r}22")} else {"var(--card)".into()}), json!(if act {r.clone()} else {"var(--sub)".into()})]), vec![c.v("icon").clone()])
                }).collect()),
            ]),
        ])),
        satirlar,
    ]
    .into_iter()
    .fold(Value::Array(vec![]), |mut a, x| {
        a.as_array_mut().expect("dizi").push(x);
        a
    })
}

/// Harcama sekmesi.
pub fn sekme(m: M) -> Value {
    let trm = tr(m);
    let bugun = bugun_mu(m);
    let ok = m.b("ok");
    let amt_var = m.b("amtPos");
    let ai = m.b("aiLoading");
    let mut cocuklar = vec![
        bekleyen(m),
        sablonlar(m),
        takvim(m),
        e(
            "div",
            sjv(
                r##"{"className":"glass-sm","style":{"padding":"10px 14px","marginBottom":14,"display":"flex","justifyContent":"space-between","alignItems":"center","background":"¤0","borderColor":"¤1"}}"##,
                vec![
                    json!(if bugun {
                        "rgba(6,255,165,0.06)"
                    } else {
                        "rgba(245,158,11,0.06)"
                    }),
                    json!(if bugun {
                        "rgba(6,255,165,0.2)"
                    } else {
                        "rgba(245,158,11,0.2)"
                    }),
                ],
            ),
            vec![
                e(
                    "span",
                    sjv(
                        r##"{"style":{"fontSize":13,"fontWeight":700,"color":"¤0"}}"##,
                        vec![json!(if bugun {
                            "var(--green)"
                        } else {
                            "var(--amber)"
                        })],
                    ),
                    vec![if bugun {
                        k(vec![json!("📍 "), t("today_label")])
                    } else {
                        k(vec![json!("📅 "), tarih_etiketi(m)])
                    }],
                ),
                e(
                    "span",
                    sj(r##"{"className":"num num-sm","style":{"color":"var(--sub)"}}"##),
                    vec![para(m.v("tSe"))],
                ),
            ],
        ),
        e(
            "div",
            sj(
                r##"{"style":{"display":"flex","alignItems":"center","justifyContent":"center","gap":8,"padding":"12px 0 8px"}}"##,
            ),
            vec![
                e(
                    "input",
                    sjv(
                        r##"{"ref":{"$r":"amt"},"type":"text","inputMode":"decimal","placeholder":"0","value":"¤0","onInput":"¤1","onKeyDown":"¤2","style":{"fontSize":52,"fontWeight":800,"fontFamily":"var(--mono)","background":"none","border":"none","color":"¤3","width":200,"textAlign":"right","outline":"none","transition":"color 0.3s","textShadow":"¤4","letterSpacing":"-0.03em"}}"##,
                        vec![
                            json!(m.v("amt")),
                            json!(hv("amtInput")),
                            json!(he("quickSaveKey", vec![])),
                            json!(if ok { "var(--green)" } else { "var(--txt)" }),
                            json!(if ok {
                                "0 0 30px var(--greenglow)"
                            } else {
                                "none"
                            }),
                        ],
                    ),
                    vec![],
                ),
                e(
                    "span",
                    sj(
                        r##"{"style":{"fontSize":28,"color":"var(--sub)","fontWeight":700,"fontFamily":"var(--mono)"}}"##,
                    ),
                    vec![m.v("sym").clone()],
                ),
            ],
        ),
        yuva("jevGate", vec![]),
        yuva("jevSuggest", vec![]),
        e(
            "input",
            sjv(
                r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","onKeyDown":"¤3","style":{"marginBottom":10}}"##,
                vec![
                    json!(t("add_note")),
                    json!(m.v("note")),
                    json!(hv("noteInput")),
                    json!(he("quickSaveKey", vec![])),
                ],
            ),
            vec![],
        ),
        eger(m.b("jevFillMsg"), || {
            e(
                "div",
                sj(
                    r##"{"style":{"padding":"7px 11px","borderRadius":"var(--radius-xs)","marginBottom":10,"background":"rgba(6,255,165,0.08)","border":"1px solid rgba(6,255,165,0.25)","fontSize":10,"color":"var(--green)","fontWeight":700}}"##,
                ),
                vec![m.v("jevFillMsg").clone()],
            )
        }),
        e(
            "div",
            sj(
                r##"{"style":{"display":"flex","justifyContent":"space-between","alignItems":"center","marginBottom":10}}"##,
            ),
            vec![
                e(
                    "span",
                    sj(
                        r##"{"style":{"fontSize":11,"color":"var(--sub)","fontWeight":700,"letterSpacing":"0.06em","textTransform":"uppercase"}}"##,
                    ),
                    vec![t("category")],
                ),
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"background":"var(--card)","border":"1px solid var(--border)","borderRadius":"var(--radius-xs)","padding":"5px 11px","color":"var(--sub)","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                        vec![json!(h("toggleCE", vec![]))],
                    ),
                    vec![if m.b("cE") {
                        t("done")
                    } else {
                        k(vec![json!("⚙️ "), t("edit")])
                    }],
                ),
            ],
        ),
        if m.b("cE") {
            kategori_duzenle(m)
        } else {
            kategori_secimi(m)
        },
        e(
            "button",
            sjv(
                r##"{"className":"¤0","onClick":"¤1"}"##,
                vec![
                    json!(format!("btn-primary{}", if ok { " ok" } else { "" })),
                    json!(h("addExp", vec![])),
                ],
            ),
            vec![if ok {
                t("added")
            } else if bugun {
                k(vec![m.v("catIcon").clone(), json!(" "), t("add_expense")])
            } else {
                let edp = m.m("edp");
                k(vec![
                    m.v("catIcon").clone(),
                    json!(" "),
                    edp.v("d").clone(),
                    json!(" "),
                    ay(m, edp.n("m")),
                    t("add_to_date"),
                ])
            }],
        ),
        eger(amt_var, || {
            e(
                "button",
                sjv(
                    r##"{"disabled":"¤0","onClick":"¤1","style":{"width":"100%","padding":"10px","marginTop":8,"borderRadius":"var(--radius-sm)","border":"1px solid rgba(168,85,247,0.28)","background":"linear-gradient(135deg,rgba(168,85,247,0.12),rgba(59,130,246,0.08))","color":"#d8b4fe","fontSize":12,"fontWeight":800,"cursor":"¤2"}}"##,
                    vec![
                        json!(ai),
                        json!(h("preCheck", vec![])),
                        json!(if ai { "wait" } else { "pointer" }),
                    ],
                ),
                vec![json!(if ai {
                    if trm {
                        "AI düşünüyor…"
                    } else {
                        "AI thinking…"
                    }
                } else if trm {
                    "💡 Akıl Danış (Kaydetmeden Önce)"
                } else {
                    "💡 Ask AI (Before Saving)"
                })],
            )
        }),
        eger(amt_var, || {
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"width":"100%","padding":"10px","borderRadius":"var(--radius-sm)","border":"1px dashed var(--border)","background":"transparent","color":"var(--sub)","fontSize":12,"cursor":"pointer","marginTop":8,"fontWeight":600}}"##,
                    vec![json!(h("saveTpl", vec![]))],
                ),
                vec![t("save_tpl")],
            )
        }),
        tekrarlayan(m),
    ];
    if let Value::Array(son) = liste_bolumu(m) {
        cocuklar.extend(son);
    }
    e(
        "div",
        sj(r##"{"style":{"padding":"0 16px"},"className":"fade-in"}"##),
        cocuklar,
    )
}

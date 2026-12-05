//! Ayarlar paneli (eski `ayarlarUi` + `jevSettingsUi` htm bloklarinin birebir karsiligi):
//! dil, para birimi, veri, DeepSeek anahtari, Jev, Drive senkron, bildirim, kasa parolasi.
//! Depolama, ag, dosya ve saat bicimi (`toLocaleTimeString`) JS modelinde/isleyicilerinde kalir.

use super::{M, e, eger, h, he, hv, k, liste, sj, sjv, t};
use serde_json::{Value, json};

fn d(tr: bool, a: &str, b: &str) -> Value {
    json!(if tr { a } else { b })
}

fn yuvarla(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Secili/secili degil dugmesi: sablonda `¤0` onClick, `¤1` border, `¤2` background, `¤3` color.
fn secim(sablon: &str, anahtar: Option<&str>, act: bool, tik: Value, metin: Value) -> Value {
    let mut oz = sjv(
        sablon,
        vec![
            tik,
            json!(if act {
                "1px solid var(--blue)"
            } else {
                "1px solid var(--border)"
            }),
            json!(if act { "var(--blue)" } else { "var(--card2)" }),
            json!(if act { "#fff" } else { "var(--sub)" }),
        ],
    );
    if let (Some(a), Some(o)) = (anahtar, oz.as_object_mut()) {
        let mut yeni = serde_json::Map::new();
        yeni.insert("key".into(), json!(a));
        yeni.extend(std::mem::take(o));
        *o = yeni;
    }
    e("button", oz, vec![metin])
}

fn ipucu(metin: Value) -> Value {
    e(
        "div",
        sj(
            r##"{"style":{"fontSize":10,"color":"var(--amber)","lineHeight":1.55,"borderTop":"1px solid var(--border)","paddingTop":6}}"##,
        ),
        vec![json!("💡 "), metin],
    )
}

/// Jev (System One) ayar bolumu.
fn jev(m: M, tr: bool) -> Value {
    let j = m.m("jev");
    let saglayici = j.s("provider");
    let saglayicilar: Vec<Value> = j
        .dm("providers")
        .iter()
        .map(|p| {
            let id = p.s("id");
            secim(
                r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":10,"fontWeight":600,"cursor":"pointer"}}"##,
                Some(id),
                saglayici == id,
                h("jevProv", vec![json!(id)]),
                p.v("label").clone(),
            )
        })
        .collect();
    let uzak = j.b("keySaved") && j.s("mode") != "local";
    let anahtar_modlari = [
        ("device", "Bu cihazda hatirla", "Remember on device"),
        ("session", "Sadece bu oturum", "Session only"),
    ];
    let motor_modlari = [
        ("auto", "auto (yerel + yukseltme)", "auto (local + upgrade)"),
        ("typesafe", "sadece Jev API", "Jev API only"),
        ("local", "sadece yerel", "local only"),
    ];
    let tasimalar = [
        (
            "direct",
            "dogrudan (api.typesafe.ai)",
            "direct (api.typesafe.ai)",
        ),
        ("gas", "Apps Script proxy", "Apps Script proxy"),
    ];
    let son_test = j.m("lastTest");
    let test_ok = son_test.0.is_object() && son_test.b("ok");
    let notu = j.v("notice");
    let son = j.m("last");
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8}}"##),
        vec![
            e(
                "div",
                sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","lineHeight":1.55}}"##),
                vec![d(
                    tr,
                    "Jev = System One karar modeli: hizli, TIPLI ciktilar (choice / noul / score) ve kalibre guven skoru uretir. Sohbet/analiz DeepSeek'te kalir; Jev anlik kararlar ve arka plan taramalari icindir.",
                    "Jev = a System One decision model: fast, TYPED outputs (choice / noul / score) with calibrated confidence. Chat and analysis stay on DeepSeek; Jev handles instant decisions and background scans.",
                )],
            ),
            e(
                "div",
                json!({}),
                vec![
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":10,"fontWeight":700,"color":"var(--sub)","marginBottom":5}}"##),
                        vec![d(tr, "Jev sağlayıcısı", "Jev provider")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":5,"flexWrap":"wrap"}}"##),
                        vec![liste(saglayicilar)],
                    ),
                ],
            ),
            e(
                "div",
                json!({}),
                vec![
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":10,"fontWeight":700,"color":"var(--sub)","marginBottom":5}}"##),
                        vec![json!("Model (slug)")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":6,"alignItems":"center"}}"##),
                        vec![
                            e(
                                "input",
                                sjv(
                                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"flex":1,"fontSize":11,"fontFamily":"var(--mono)"}}"##,
                                    vec![j.v("modelPh").clone(), j.v("modelDraft").clone(), hv("jevModelInput")],
                                ),
                                vec![],
                            ),
                            e(
                                "button",
                                sjv(
                                    r##"{"onClick":"¤0","style":{"padding":"8px 11px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(99,102,241,0.35)","background":"rgba(99,102,241,0.08)","color":"var(--purple)","fontSize":10,"fontWeight":700,"cursor":"pointer","flexShrink":0}}"##,
                                    vec![h("jevModelApply", vec![])],
                                ),
                                vec![d(tr, "Uygula", "Apply")],
                            ),
                            eger(j.b("override"), || {
                                e(
                                    "button",
                                    sjv(
                                        r##"{"onClick":"¤0","style":{"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":700,"cursor":"pointer","flexShrink":0}}"##,
                                        vec![h("jevModelReset", vec![])],
                                    ),
                                    vec![json!("↺")],
                                )
                            }),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","marginTop":4,"lineHeight":1.5}}"##),
                        vec![
                            d(tr, "Aktif: ", "Active: "),
                            e(
                                "span",
                                sj(r##"{"style":{"fontFamily":"var(--mono)","color":"var(--txt)"}}"##),
                                vec![j.v("modelId").clone()],
                            ),
                            eger(!j.b("override"), || {
                                e(
                                    "span",
                                    json!({}),
                                    vec![
                                        json!(" · "),
                                        d(tr, "yedek zinciri: ", "fallback chain: "),
                                        e(
                                            "span",
                                            sj(r##"{"style":{"fontFamily":"var(--mono)"}}"##),
                                            vec![j.v("chain").clone()],
                                        ),
                                    ],
                                )
                            }),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","marginTop":2}}"##),
                        vec![d(
                            tr,
                            "Model adı değişirse buraya yaz (örn. typesafe/jev-1.14); yedek zinciri model yoksa otomatik sıradakini dener.",
                            "If the model name changes, type it here (e.g. typesafe/jev-1.14); the fallback chain auto-tries the next one when a model is missing.",
                        )],
                    ),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"padding":"8px 11px","borderRadius":"var(--radius-xs)","background":"rgba(99,102,241,0.07)","border":"1px solid rgba(99,102,241,0.2)","fontSize":10,"color":"var(--txt)","lineHeight":1.5}}"##),
                vec![
                    e(
                        "div",
                        json!({}),
                        vec![
                            e("strong", json!({}), vec![d(tr, "Aktif motor:", "Active engine:")]),
                            json!(" "),
                            m.v("jevLabel").clone(),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"marginTop":3,"display":"flex","alignItems":"center","gap":6,"flexWrap":"wrap"}}"##),
                        vec![
                            e(
                                "span",
                                sjv(
                                    r##"{"style":{"fontSize":9,"fontWeight":800,"padding":"2px 7px","borderRadius":999,"background":"¤0","color":"¤1"}}"##,
                                    vec![
                                        json!(if uzak { "rgba(6,255,165,0.14)" } else { "rgba(245,158,11,0.14)" }),
                                        json!(if uzak { "var(--green)" } else { "var(--amber)" }),
                                    ],
                                ),
                                vec![if uzak {
                                    d(tr, "uzaktan karar AÇIK", "remote decision ON")
                                } else {
                                    d(tr, "yerel çekirdek", "local core")
                                }],
                            ),
                            e(
                                "span",
                                sj(r##"{"style":{"fontSize":9,"fontWeight":800,"padding":"2px 7px","borderRadius":999,"background":"rgba(255,255,255,0.06)","color":"var(--sub)"}}"##),
                                vec![
                                    d(tr, "anahtar: ", "key: "),
                                    if j.b("keySaved") { j.v("keyMask").clone() } else { d(tr, "yok", "none") },
                                ],
                            ),
                            e(
                                "span",
                                sj(r##"{"style":{"fontSize":9,"fontWeight":800,"padding":"2px 7px","borderRadius":999,"background":"rgba(255,255,255,0.06)","color":"var(--sub)"}}"##),
                                vec![d(tr, "taşıma: ", "transport: "), j.v("transport").clone()],
                            ),
                        ],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"color":"var(--sub)","marginTop":4,"fontFamily":"var(--mono)","fontSize":9,"wordBreak":"break-all"}}"##),
                        vec![j.v("endpoint").clone()],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"color":"var(--sub)","marginTop":3}}"##),
                        vec![d(
                            tr,
                            "Doğrulamanın en hızlı yolu: aşağıdaki 📡 Test. Kararın hangi motordan geldiğini harcama ekranındaki uyarı rozetinde görürsün: 'jev %xx' = Jev API, 'yerel kural' = cihaz içi çekirdek.",
                            "Fastest check: 📡 Test below. To see which engine answered, look at the tag on the warning in the spending screen: 'jev %xx' = Jev API, 'local rule' = on-device core.",
                        )],
                    ),
                ],
            ),
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"password","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"fontSize":11,"fontFamily":"var(--mono)"}}"##,
                    vec![
                        k(vec![d(tr, "Jev API anahtari (", "Jev API key ("), j.v("keyHint").clone(), json!(")")]),
                        j.v("keyDraft").clone(),
                        hv("jevKeyInput"),
                    ],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"fontSize":9,"color":"var(--amber)","lineHeight":1.5}}"##),
                vec![
                    json!("⚠ "),
                    d(
                        tr,
                        "Anahtar yalnizca bu cihazda saklanir (koda gomulmez) ama tarayicidan cikan bir anahtar sizabilir. OpenRouter panelinden bu anahtara HARCAMA LIMITI koyman onerilir. Bedava/limitsiz kullanmak icin tasimayi 'Apps Script proxy' yapabilirsin.",
                        "The key is stored only on this device (never in the code), but a key used from the browser can leak. Set a SPEND LIMIT on this key in the OpenRouter dashboard. To keep it off the client, switch transport to 'Apps Script proxy'.",
                    ),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","lineHeight":1.5}}"##),
                vec![
                    d(tr, "Anahtar almak icin: ", "Get a key: "),
                    e("span", sj(r##"{"style":{"fontFamily":"var(--mono)"}}"##), vec![j.v("consoleURL").clone()]),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":6}}"##),
                vec![liste(
                    anahtar_modlari
                        .iter()
                        .map(|(id, a, b)| {
                            secim(
                                r##"{"onClick":"¤0","style":{"flex":1,"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                Some(id),
                                j.s("keyMode") == *id,
                                h("jevKeyMode", vec![json!(id)]),
                                d(tr, a, b),
                            )
                        })
                        .collect(),
                )],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":6}}"##),
                vec![
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#6366f1,#8b5cf6)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                            vec![he("jevSaveKey", vec![])],
                        ),
                        vec![d(tr, "Kaydet", "Save")],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","disabled":"¤1","style":{"padding":"10px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(99,102,241,0.35)","background":"rgba(99,102,241,0.08)","color":"var(--purple)","fontSize":12,"fontWeight":700,"cursor":"¤2"}}"##,
                            vec![
                                he("jevTest", vec![]),
                                j.v("testing").clone(),
                                json!(if j.b("testing") { "wait" } else { "pointer" }),
                            ],
                        ),
                        vec![json!(if j.b("testing") { "⟳" } else { "📡 Test" })],
                    ),
                    eger(j.b("keySaved"), || {
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"padding":"10px 12px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.06)","color":"var(--red)","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                                vec![he("jevRemoveKey", vec![])],
                            ),
                            vec![d(tr, "Sil", "Remove")],
                        )
                    }),
                ],
            ),
            e(
                "div",
                json!({}),
                vec![
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":10,"fontWeight":700,"color":"var(--sub)","marginBottom":5}}"##),
                        vec![d(tr, "Calisma modu", "Engine mode")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":5,"flexWrap":"wrap"}}"##),
                        vec![liste(
                            motor_modlari
                                .iter()
                                .map(|(id, a, b)| {
                                    secim(
                                        r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":10,"fontWeight":600,"cursor":"pointer"}}"##,
                                        Some(id),
                                        j.s("mode") == *id,
                                        h("jevEngineMode", vec![json!(id)]),
                                        d(tr, a, b),
                                    )
                                })
                                .collect(),
                        )],
                    ),
                ],
            ),
            e(
                "div",
                json!({}),
                vec![
                    e(
                        "div",
                        sj(r##"{"style":{"fontSize":10,"fontWeight":700,"color":"var(--sub)","marginBottom":5}}"##),
                        vec![d(tr, "Tasima (tarayici engellerse proxy)", "Transport (proxy if the browser blocks)")],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"display":"flex","gap":5}}"##),
                        vec![liste(
                            tasimalar
                                .iter()
                                .map(|(id, a, b)| {
                                    secim(
                                        r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":10,"fontWeight":600,"cursor":"pointer"}}"##,
                                        Some(id),
                                        j.s("transport") == *id,
                                        h("jevTransport", vec![json!(id)]),
                                        d(tr, a, b),
                                    )
                                })
                                .collect(),
                        )],
                    ),
                    eger(j.s("transport") == "gas", || {
                        e(
                            "div",
                            sj(r##"{"style":{"fontSize":9,"color":"var(--amber)","marginTop":5,"lineHeight":1.5}}"##),
                            vec![d(
                                tr,
                                "Proxy, Drive Senkron ayarlarindaki URL ve token'i kullanir (token govdede, URL'de degil). Code.gs icindeki 'jev' action'i gerekir.",
                                "The proxy uses the Drive Sync URL and token (token in body, never in URL). The 'jev' action in Code.gs is required.",
                            )],
                        )
                    }),
                ],
            ),
            eger(j.b("notice"), || {
                e(
                    "div",
                    sjv(
                        r##"{"style":{"padding":"9px 11px","borderRadius":"var(--radius-xs)","background":"¤0","border":"¤1","fontSize":11,"fontWeight":700,"color":"¤2","lineHeight":1.5,"whiteSpace":"pre-wrap","wordBreak":"break-word"}}"##,
                        vec![
                            json!(if test_ok { "rgba(6,255,165,0.08)" } else { "rgba(99,102,241,0.06)" }),
                            json!(if test_ok { "1px solid rgba(6,255,165,0.3)" } else { "1px solid rgba(99,102,241,0.22)" }),
                            json!(if test_ok { "var(--green)" } else { "var(--txt)" }),
                        ],
                    ),
                    vec![notu.clone()],
                )
            }),
            eger(son_test.0.is_object(), || test_kutusu(son_test, tr)),
            eger(son.0.is_object(), || {
                e(
                    "div",
                    sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","lineHeight":1.5}}"##),
                    vec![
                        d(tr, "Son çağrı: ", "Last call: "),
                        son.v("code").clone(),
                        son.v("http").clone(),
                        son.v("hint").clone(),
                        json!(" · "),
                        son.v("latency").clone(),
                        json!(" ms"),
                        if son.b("ok") { json!("") } else { d(tr, " (başarısız)", " (failed)") },
                        son.v("time").clone(),
                    ],
                )
            }),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":999,"border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":700,"cursor":"pointer","alignSelf":"flex-start"}}"##,
                    vec![h("jevSelf", vec![])],
                ),
                vec![if j.b("open") {
                    d(tr, "Kendi kendini testi gizle", "Hide self-test")
                } else {
                    d(tr, "🧪 Yerel cekirdek testi", "🧪 Local core self-test")
                }],
            ),
            eger(j.b("open"), || {
                e(
                    "div",
                    sj(r##"{"style":{"padding":"10px 12px","borderRadius":"var(--radius-xs)","background":"var(--card2)","border":"1px solid var(--border)","fontSize":9,"lineHeight":1.7,"fontFamily":"var(--mono)","whiteSpace":"pre-wrap","maxHeight":220,"overflow":"auto"}}"##),
                    vec![j.v("selfTest").clone()],
                )
            }),
        ],
    )
}

/// Jev test sonucu (TESHIS) kutusu.
fn test_kutusu(s: M, tr: bool) -> Value {
    let ok = s.b("ok");
    let adimlar: Vec<Value> = s
        .dm("steps")
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let aok = a.b("ok");
            e(
                "div",
                sjv(
                    r##"{"key":"¤0","style":{"display":"flex","gap":7,"alignItems":"flex-start","fontSize":10,"lineHeight":1.5}}"##,
                    vec![json!(format!("jst{i}"))],
                ),
                vec![
                    e(
                        "span",
                        sjv(
                            r##"{"style":{"color":"¤0","fontWeight":800,"flexShrink":0}}"##,
                            vec![json!(if aok { "var(--green)" } else { "var(--red)" })],
                        ),
                        vec![json!(if aok { "✓" } else { "✗" })],
                    ),
                    e(
                        "span",
                        sj(r##"{"style":{"flex":1,"color":"var(--txt)"}}"##),
                        vec![
                            a.v("label").clone(),
                            if a.b("info") {
                                e(
                                    "span",
                                    sj(r##"{"style":{"color":"var(--dim)"}}"##),
                                    vec![json!(" — "), a.v("info").clone()],
                                )
                            } else {
                                Value::Null
                            },
                        ],
                    ),
                ],
            )
        })
        .collect();
    let cevaplar = s.dm("answers");
    let ipucu_metni = |kod: &str| -> Value {
        match kod {
            "cors_or_blocked" => d(
                tr,
                "Tarayıcı isteği engelledi (CORS). Aşağıdaki Tasima bölümünden 'Apps Script proxy' seç ve 📡 Test'i tekrar çalıştır.",
                "The browser blocked the request (CORS). Pick 'Apps Script proxy' under Transport below and run 📡 Test again.",
            ),
            "key" => d(
                tr,
                "Anahtar reddedildi. openrouter.ai/keys adresinden yeni bir anahtar oluşturup tekrar dene.",
                "Key rejected. Create a fresh key at openrouter.ai/keys and retry.",
            ),
            "credits" => d(
                tr,
                "Kredi/limit yetersiz. OpenRouter panelinden anahtara limit veya hesaba kredi ekle.",
                "Insufficient credits/limit. Add a key limit or account credits in the OpenRouter dashboard.",
            ),
            "offline" => d(
                tr,
                "Çevrimdışısın. Bağlantı gelince tekrar dene.",
                "You are offline. Retry once you are back online.",
            ),
            "proxy" => d(
                tr,
                "Proxy kurulu değil. Önce Drive Senkron URL+token gir ve gas/Code.gs'in yeni sürümünü yayınla (rev 6).",
                "Proxy not set up. Fill Drive Sync URL+token and deploy the new gas/Code.gs (rev 6).",
            ),
            _ => {
                let zincir = s.s("modelTried");
                json!(if tr {
                    format!(
                        "Model slug'i yok. Yukarıdaki Model alanına geçerli bir slug yaz (örn. typesafe/jev-1.13) ve Uygula'ya bas; yedek zinciri de denendi: {zincir}"
                    )
                } else {
                    format!(
                        "Model slug missing. Enter a valid slug in the Model field above (e.g. typesafe/jev-1.13) and press Apply; the fallback chain was also tried: {zincir}"
                    )
                })
            }
        }
    };
    let ipucu_kod = s.s("hint");
    let mut cocuklar = vec![
        e(
            "div",
            sjv(
                r##"{"style":{"fontSize":11,"fontWeight":800,"color":"¤0"}}"##,
                vec![json!(if ok { "var(--green)" } else { "var(--red)" })],
            ),
            vec![
                json!(if ok { "✓ " } else { "✗ " }),
                d(tr, "TEŞHİS", "DIAGNOSTICS"),
            ],
        ),
        liste(adimlar),
        eger(!cevaplar.is_empty(), || {
            e(
                "div",
                sj(r##"{"style":{"borderTop":"1px solid var(--border)","paddingTop":6,"marginTop":2,"fontSize":10,"fontFamily":"var(--mono)","color":"var(--sub)","lineHeight":1.7}}"##),
                vec![liste(
                    cevaplar
                        .iter()
                        .enumerate()
                        .map(|(i, a)| {
                            let c = a.v("c");
                            e(
                                "div",
                                json!({"key": format!("jva{i}")}),
                                vec![
                                    a.v("q").clone(),
                                    json!(": "),
                                    e(
                                        "span",
                                        sj(r##"{"style":{"color":"var(--txt)","fontWeight":700}}"##),
                                        vec![a.v("v").clone()],
                                    ),
                                    if c.is_null() {
                                        Value::Null
                                    } else {
                                        e(
                                            "span",
                                            sj(r##"{"style":{"color":"var(--dim)"}}"##),
                                            vec![
                                                json!(" · güven "),
                                                crate::js::sayi(yuvarla(a.n("c") * 100.0)),
                                                json!("%"),
                                            ],
                                        )
                                    },
                                ],
                            )
                        })
                        .collect(),
                )],
            )
        }),
        eger(s.b("detail"), || {
            e(
                "div",
                sj(
                    r##"{"style":{"fontSize":9,"fontFamily":"var(--mono)","color":"var(--red)","wordBreak":"break-word","borderTop":"1px solid var(--border)","paddingTop":6}}"##,
                ),
                vec![s.v("detail").clone()],
            )
        }),
    ];
    for kod in [
        "cors_or_blocked",
        "key",
        "credits",
        "offline",
        "proxy",
        "model_not_found",
    ] {
        cocuklar.push(eger(ipucu_kod == kod, || ipucu(ipucu_metni(kod))));
    }
    e(
        "div",
        sjv(
            r##"{"style":{"padding":"10px 12px","borderRadius":"var(--radius-xs)","background":"var(--card2)","border":"¤0","display":"flex","flexDirection":"column","gap":5}}"##,
            vec![json!(if ok {
                "1px solid rgba(6,255,165,0.25)"
            } else {
                "1px solid rgba(255,68,102,0.25)"
            })],
        ),
        cocuklar,
    )
}

fn bolum_icerik(m: M, id: &str, tr: bool) -> Vec<Value> {
    let dil = || {
        e(
            "div",
            sj(r##"{"style":{"display":"flex","gap":6}}"##),
            vec![liste(
                ["tr", "en"]
                    .iter()
                    .map(|l| {
                        secim(
                            r##"{"onClick":"¤0","style":{"flex":1,"padding":"9px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":12,"fontWeight":600,"cursor":"pointer"}}"##,
                            Some(l),
                            m.s("lang") == *l,
                            h("setLang", vec![json!(l)]),
                            json!(if *l == "tr" { "🇹🇷 Türkçe" } else { "🇬🇧 English" }),
                        )
                    })
                    .collect(),
            )],
        )
    };
    let para_birimi = || {
        e(
            "div",
            sj(r##"{"style":{"display":"flex","gap":5,"flexWrap":"wrap"}}"##),
            vec![liste(
                m.dm("curr")
                    .iter()
                    .map(|c| {
                        let cid = c.s("id");
                        secim(
                            r##"{"onClick":"¤0","style":{"padding":"6px 11px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":11,"fontWeight":600,"cursor":"pointer"}}"##,
                            Some(cid),
                            m.s("curId") == cid,
                            h("setCur", vec![json!(cid)]),
                            json!(format!("{} {}", c.s("sym"), cid)),
                        )
                    })
                    .collect(),
            )],
        )
    };
    let veri = || {
        let dugme = |sablon: &str, tik: Value, metin: Value| {
            e("button", sjv(sablon, vec![tik]), vec![metin])
        };
        e(
            "div",
            sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":6}}"##),
            vec![
                dugme(
                    r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"fontWeight":600,"textAlign":"left","cursor":"pointer"}}"##,
                    he("exportCSV", vec![]),
                    t("download_csv"),
                ),
                dugme(
                    r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"fontWeight":600,"textAlign":"left","cursor":"pointer"}}"##,
                    he("exportJSON", vec![]),
                    t("export_json"),
                ),
                dugme(
                    r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(6,255,165,0.3)","background":"rgba(6,255,165,0.06)","color":"var(--green)","fontSize":12,"fontWeight":700,"textAlign":"left","cursor":"pointer"}}"##,
                    h("fileClick", vec![]),
                    t("restore_json"),
                ),
                e(
                    "input",
                    sjv(
                        r##"{"ref":{"$r":"file"},"type":"file","accept":".json","onChange":"¤0","style":{"display":"none"}}"##,
                        vec![he("importJSON", vec![])],
                    ),
                    vec![],
                ),
                dugme(
                    r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(99,102,241,0.3)","background":"rgba(99,102,241,0.06)","color":"var(--purple)","fontSize":12,"fontWeight":700,"textAlign":"left","cursor":"pointer"}}"##,
                    h("print", vec![]),
                    t("print_report"),
                ),
            ],
        )
    };
    vec![
        eger(id == "lang", dil),
        eger(id == "cur", para_birimi),
        eger(id == "data", veri),
        eger(id == "jev", || jev(m, tr)),
        eger(id == "aikey", || ai_anahtar(m, tr)),
        eger(id == "drive", || drive(m, tr)),
        eger(id == "notif", || bildirim(m, tr)),
        eger(id == "pin", || kasa(m, tr)),
    ]
}

fn ai_anahtar(m: M, tr: bool) -> Value {
    let modlar = [
        ("device", "📱 Bu cihazda hatırla", "📱 Remember on device"),
        ("session", "🔒 Sadece bu oturum", "🔒 Session only"),
    ];
    let oturum = m.s("aiKeyModeSaved") == "session";
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8}}"##),
        vec![
            e(
                "div",
                sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","lineHeight":1.5}}"##),
                vec![d(
                    tr,
                    "DeepSeek V4.1 Flash (deepseek-flash) ile çalışır. Key sadece senin cihazında saklanır, koda gömülmez. MiniMax artık kullanılmıyor; sk- ile başlayan bir DeepSeek key'i gir.",
                    "Works with DeepSeek V4.1 Flash (deepseek-flash). The key is stored only on your device, never in the code. MiniMax is no longer used; enter a DeepSeek key starting with sk-.",
                )],
            ),
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"password","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"fontSize":11,"fontFamily":"var(--mono)"}}"##,
                    vec![
                        d(tr, "sk-... ile başlayan DeepSeek key", "DeepSeek key starting with sk-..."),
                        m.v("aiKeyDraft").clone(),
                        hv("aiKeyInput"),
                    ],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":6}}"##),
                vec![liste(
                    modlar
                        .iter()
                        .map(|(id, a, b)| {
                            secim(
                                r##"{"onClick":"¤0","style":{"flex":1,"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"¤1","background":"¤2","color":"¤3","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                Some(id),
                                m.s("aiKeyMode") == *id,
                                h("aiKeyMode", vec![json!(id)]),
                                d(tr, a, b),
                            )
                        })
                        .collect(),
                )],
            ),
            e(
                "div",
                sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","lineHeight":1.45}}"##),
                vec![d(
                    tr,
                    "\"Sadece bu oturum\" seçilirse key sekme kapanınca silinir (kaydedilmez, daha güvenli).",
                    "With \"Session only\" the key is erased when the tab closes (never persisted, safer).",
                )],
            ),
            e(
                "label",
                sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"fontSize":11,"color":"var(--txt)","cursor":"pointer"}}"##),
                vec![
                    e(
                        "input",
                        sjv(
                            r##"{"type":"checkbox","checked":"¤0","onChange":"¤1"}"##,
                            vec![json!(m.b("aiDeepThink")), he("aiDeep", vec![])],
                        ),
                        vec![],
                    ),
                    e(
                        "span",
                        json!({}),
                        vec![
                            json!("🧠 "),
                            d(tr, "Derin düşünme (yavaş ama daha isabetli)", "Deep thinking (slower, more accurate)"),
                        ],
                    ),
                ],
            ),
            e(
                "div",
                sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","lineHeight":1.45}}"##),
                vec![d(
                    tr,
                    "Kapalıyken daha hızlı yanıt verir; açıkken model önce adım adım düşünür.",
                    "When off it replies faster; when on the model reasons step by step first.",
                )],
            ),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#0ea5e9,#6366f1)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                    vec![h("aiKeySave", vec![])],
                ),
                vec![d(tr, "Kaydet", "Save")],
            ),
            if m.b("aiKeySaved") {
                e(
                    "div",
                    sj(r##"{"style":{"display":"flex","alignItems":"center","gap":8,"padding":"8px 12px","borderRadius":"var(--radius-xs)","background":"rgba(6,255,165,0.06)","border":"1px solid rgba(6,255,165,0.3)","fontSize":11,"color":"var(--green)","fontWeight":700}}"##),
                    vec![
                        e("span", json!({}), vec![json!("✓")]),
                        e(
                            "span",
                            sj(r##"{"style":{"flex":1}}"##),
                            vec![if oturum {
                                d(tr, "Key ayarlı (sadece bu oturum)", "Key set (session only)")
                            } else {
                                d(tr, "Key ayarlı (bu cihazda kayıtlı)", "Key set (saved on device)")
                            }],
                        ),
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"padding":"4px 9px","borderRadius":999,"border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.06)","color":"var(--red)","fontSize":10,"fontWeight":600,"cursor":"pointer"}}"##,
                                vec![h("aiKeyRemove", vec![])],
                            ),
                            vec![d(tr, "Sil", "Remove")],
                        ),
                    ],
                )
            } else {
                Value::Null
            },
        ],
    )
}

fn drive(m: M, tr: bool) -> Value {
    let durum = m.s("syncStatus");
    let esitleniyor = durum == "syncing";
    let jeton = m.s("syncDraftToken");
    let jeton_uz = m.n("syncDraftTokenLen");
    let en_az = m.v("minTok");
    let kisa = !jeton.is_empty() && jeton_uz < m.n("minTok");
    let bekleyen = |sablon: &str, ad: &str, metin: Value| {
        e("button", sjv(sablon, vec![he(ad, vec![])]), vec![metin])
    };
    let simge = match durum {
        "syncing" => "⟳",
        "ok" => "✓",
        "offline" | "unauth" | "conflict" => "⚠",
        _ => "●",
    };
    let durum_metni = match (durum, tr) {
        ("syncing", true) => "Senkronize ediliyor…",
        ("ok", true) => "Drive ile senkron",
        ("offline", true) => "Çevrimdışı — bağlantı gelince devam",
        ("unauth", true) => "Token hatalı, kontrol et",
        ("conflict", true) => "Uzak veri şüpheli — onay bekliyor",
        (_, true) => "Beklemede",
        ("syncing", false) => "Syncing…",
        ("ok", false) => "In sync with Drive",
        ("offline", false) => "Offline — will resume",
        ("unauth", false) => "Bad token, check settings",
        ("conflict", false) => "Remote data suspicious — awaiting confirmation",
        (_, false) => "Idle",
    };
    let bagli = if m.b("driveUrl") {
        liste(vec![
            e(
                "div",
                sj(
                    r##"{"style":{"padding":"8px 12px","borderRadius":"var(--radius-xs)","background":"rgba(6,255,165,0.06)","border":"1px solid rgba(6,255,165,0.3)","fontSize":10,"color":"var(--green)","display":"flex","alignItems":"center","gap":8}}"##,
                ),
                vec![
                    e(
                        "span",
                        sj(r##"{"style":{"fontSize":14,"lineHeight":1}}"##),
                        vec![json!(simge)],
                    ),
                    e(
                        "div",
                        sj(r##"{"style":{"flex":1}}"##),
                        vec![
                            e(
                                "div",
                                sj(r##"{"style":{"fontWeight":700}}"##),
                                vec![json!(durum_metni)],
                            ),
                            e(
                                "div",
                                sj(
                                    r##"{"style":{"fontSize":9,"color":"var(--sub)","marginTop":2}}"##,
                                ),
                                vec![if m.b("lastSync") {
                                    k(vec![d(tr, "Son: ", "Last: "), m.v("lastSync").clone()])
                                } else {
                                    d(tr, "Henüz senkron yapılmadı", "Not synced yet")
                                }],
                            ),
                        ],
                    ),
                ],
            ),
            eger(m.b("hasSnap"), || {
                e(
                    "button",
                    sjv(
                        r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":999,"border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":600,"cursor":"pointer","alignSelf":"flex-start"}}"##,
                        vec![he("driveRestore", vec![])],
                    ),
                    vec![d(tr, "↩ Son senkron öncesine dön", "↩ Revert to pre-sync")],
                )
            }),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"6px 10px","borderRadius":999,"border":"1px solid rgba(255,68,102,0.3)","background":"rgba(255,68,102,0.06)","color":"var(--red)","fontSize":10,"fontWeight":600,"cursor":"pointer","alignSelf":"flex-start"}}"##,
                    vec![h("driveDisconnect", vec![])],
                ),
                vec![d(tr, "Bağlantıyı Kes", "Disconnect")],
            ),
        ])
    } else {
        Value::Null
    };
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8}}"##),
        vec![
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"fontSize":11,"fontFamily":"var(--mono)"}}"##,
                    vec![
                        t("drive_url_ph"),
                        m.v("syncDraftUrl").clone(),
                        hv("syncUrl"),
                    ],
                ),
                vec![],
            ),
            e(
                "input",
                sjv(
                    r##"{"className":"inp-field","type":"text","placeholder":"¤0","value":"¤1","onInput":"¤2","style":{"fontSize":12,"fontFamily":"var(--mono)"}}"##,
                    vec![t("drive_token_ph"), json!(jeton), hv("syncToken")],
                ),
                vec![],
            ),
            e(
                "div",
                sj(r##"{"style":{"fontSize":9,"color":"var(--dim)","lineHeight":1.45}}"##),
                vec![d(
                    tr,
                    "🛡️ Güvenli protokol: token yalnızca istek gövdesinde gönderilir, URL'de asla görünmez. Apps Script tarafı için depodaki gas/Code.gs dosyasını kullan (POST-only, sabit zamanlı token kontrolü, hız limiti).",
                    "🛡️ Secure protocol: the token travels only in the request body, never in the URL. Use gas/Code.gs for the Apps Script side (POST-only, constant-time token check, rate limit).",
                )],
            ),
            eger(kisa, || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"fontSize":9,"color":"var(--amber)","fontWeight":700,"lineHeight":1.45}}"##,
                    ),
                    vec![
                        json!("⚠ "),
                        if tr {
                            k(vec![
                                json!("Token en az "),
                                en_az.clone(),
                                json!(" karakter olmalı (şu an "),
                                crate::js::sayi(jeton_uz),
                                json!(")."),
                            ])
                        } else {
                            k(vec![
                                json!("Token must be at least "),
                                en_az.clone(),
                                json!(" characters (now "),
                                crate::js::sayi(jeton_uz),
                                json!(")."),
                            ])
                        },
                    ],
                )
            }),
            e(
                "div",
                sj(r##"{"style":{"display":"flex","gap":6}}"##),
                vec![
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"flex":1,"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"none","background":"linear-gradient(135deg,#0ea5e9,#6366f1)","color":"#fff","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                            vec![h("driveSave", vec![])],
                        ),
                        vec![t("drive_save")],
                    ),
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","disabled":"¤1","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(99,102,241,0.35)","background":"rgba(99,102,241,0.08)","color":"var(--purple)","fontSize":12,"fontWeight":700,"cursor":"¤2","flexShrink":0}}"##,
                            vec![
                                h("driveTest", vec![]),
                                json!(esitleniyor),
                                json!(if esitleniyor { "wait" } else { "pointer" }),
                            ],
                        ),
                        vec![json!("📡 Test")],
                    ),
                ],
            ),
            eger(m.b("driveNotice"), || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"padding":"9px 12px","borderRadius":"var(--radius-xs)","background":"rgba(99,102,241,0.06)","border":"1px solid rgba(99,102,241,0.22)","color":"var(--txt)","fontSize":10,"lineHeight":1.5,"whiteSpace":"pre-wrap","wordBreak":"break-word"}}"##,
                    ),
                    vec![m.v("driveNotice").clone()],
                )
            }),
            eger(m.b("drivePending"), || {
                e(
                    "div",
                    sj(
                        r##"{"style":{"padding":"11px 12px","borderRadius":"var(--radius-xs)","background":"rgba(245,158,11,0.08)","border":"1px solid rgba(245,158,11,0.3)","display":"flex","flexDirection":"column","gap":7}}"##,
                    ),
                    vec![
                        e(
                            "div",
                            sj(
                                r##"{"style":{"fontSize":10,"color":"var(--amber)","fontWeight":700,"lineHeight":1.5}}"##,
                            ),
                            vec![
                                json!("⚠ "),
                                d(
                                    tr,
                                    "Drive'daki veri şüpheli (boş/çok küçük). Yerel verin korundu — ne yapmak istersin?",
                                    "Drive data looks suspicious (empty/too small). Local data was kept — what do you want to do?",
                                ),
                            ],
                        ),
                        e(
                            "div",
                            sj(r##"{"style":{"display":"flex","gap":6,"flexWrap":"wrap"}}"##),
                            vec![
                                bekleyen(
                                    r##"{"onClick":"¤0","style":{"flex":1,"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(255,68,102,0.35)","background":"rgba(255,68,102,0.08)","color":"var(--red)","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                    "driveApply",
                                    d(tr, "Uzağı uygula", "Apply remote"),
                                ),
                                bekleyen(
                                    r##"{"onClick":"¤0","style":{"flex":1,"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(6,255,165,0.3)","background":"rgba(6,255,165,0.06)","color":"var(--green)","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                    "driveOverwrite",
                                    d(tr, "Yereli gönder", "Push local"),
                                ),
                                bekleyen(
                                    r##"{"onClick":"¤0","style":{"flex":1,"padding":"8px 10px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":10,"fontWeight":700,"cursor":"pointer"}}"##,
                                    "driveDismiss",
                                    d(tr, "Yok say", "Ignore"),
                                ),
                            ],
                        ),
                    ],
                )
            }),
            bagli,
        ],
    )
}

fn bildirim(m: M, tr: bool) -> Value {
    let ic = if m.b("notifOn") {
        liste(vec![
            e(
                "div",
                sj(
                    r##"{"style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","background":"rgba(6,255,165,0.06)","border":"1px solid rgba(6,255,165,0.3)","color":"var(--green)","fontSize":12,"fontWeight":700}}"##,
                ),
                vec![t("notif_enabled")],
            ),
            e(
                "button",
                sjv(
                    r##"{"onClick":"¤0","style":{"padding":"9px 14px","borderRadius":"var(--radius-xs)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":11,"fontWeight":600,"textAlign":"left","cursor":"pointer"}}"##,
                    vec![h("notifOff", vec![])],
                ),
                vec![json!("✕ "), d(tr, "Kapat", "Turn Off")],
            ),
        ])
    } else {
        e(
            "button",
            sjv(
                r##"{"onClick":"¤0","style":{"padding":"11px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(245,158,11,0.3)","background":"rgba(245,158,11,0.06)","color":"var(--amber)","fontSize":12,"fontWeight":700,"textAlign":"left","cursor":"pointer"}}"##,
                vec![he("notifOn", vec![])],
            ),
            vec![t("notif_enable")],
        )
    };
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":6}}"##),
        vec![ic],
    )
}

fn kasa(m: M, tr: bool) -> Value {
    let ic = if !m.b("showVaultChange") {
        e(
            "button",
            sjv(
                r##"{"onClick":"¤0","style":{"padding":"10px 14px","borderRadius":"var(--radius-xs)","border":"1px solid rgba(99,102,241,0.3)","background":"rgba(99,102,241,0.08)","color":"var(--purple)","fontSize":12,"fontWeight":700,"cursor":"pointer"}}"##,
                vec![h("vaultOpen", vec![])],
            ),
            vec![t("set_pin")],
        )
    } else {
        e(
            "div",
            sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8}}"##),
            vec![
                e(
                    "input",
                    sjv(
                        r##"{"className":"inp-field","type":"password","autocomplete":"new-password","placeholder":"¤0","value":"¤1","onInput":"¤2"}"##,
                        vec![t("pin_label"), m.v("vaultPass1").clone(), hv("vaultP1")],
                    ),
                    vec![],
                ),
                e(
                    "input",
                    sjv(
                        r##"{"className":"inp-field","type":"password","autocomplete":"new-password","placeholder":"¤0","value":"¤1","onInput":"¤2"}"##,
                        vec![t("pin_confirm"), m.v("vaultPass2").clone(), hv("vaultP2")],
                    ),
                    vec![],
                ),
                e(
                    "div",
                    sj(r##"{"style":{"display":"flex","gap":6}}"##),
                    vec![
                        e(
                            "button",
                            sjv(
                                r##"{"disabled":"¤0","onClick":"¤1","style":{"flex":1,"padding":"10px","borderRadius":"var(--radius-sm)","border":"none","background":"linear-gradient(135deg,#6366f1,#8b5cf6)","color":"#fff","fontSize":13,"fontWeight":700,"cursor":"pointer"}}"##,
                                vec![json!(m.b("vaultBusy")), he("vaultSave", vec![])],
                            ),
                            vec![t("save_btn")],
                        ),
                        e(
                            "button",
                            sjv(
                                r##"{"onClick":"¤0","style":{"padding":"10px 14px","borderRadius":"var(--radius-sm)","border":"1px solid var(--border)","background":"var(--card2)","color":"var(--sub)","fontSize":12,"cursor":"pointer"}}"##,
                                vec![h("vaultCancel", vec![])],
                            ),
                            vec![t("cancel")],
                        ),
                    ],
                ),
            ],
        )
    };
    e(
        "div",
        sj(r##"{"style":{"display":"flex","flexDirection":"column","gap":8}}"##),
        vec![
            e(
                "div",
                sj(r##"{"style":{"fontSize":10,"color":"var(--sub)","lineHeight":1.5}}"##),
                vec![d(
                    tr,
                    "Finans verileri AES-GCM ile şifrelenir. Parolanı unutursan uygulama kurtaramaz.",
                    "Financial data is encrypted with AES-GCM. The app cannot recover a forgotten passphrase.",
                )],
            ),
            ic,
        ],
    )
}

/// Ayarlar paneli (`showSet` kapaliysa `false`).
pub fn panel(m: M) -> Value {
    if !m.b("showSet") {
        return json!(false);
    }
    let tr = m.s("lang") == "tr";
    let acik = m.s("setSec");
    let bolumler: Vec<(&str, &str, Value, Value)> = vec![
        (
            "lang",
            "🌐",
            t("language"),
            json!(if tr {
                "🇹🇷 Türkçe"
            } else {
                "🇬🇧 English"
            }),
        ),
        ("cur", "💱", t("currency"), m.v("curId").clone()),
        ("data", "💾", t("data"), json!("")),
        (
            "aikey",
            "🔑",
            json!("DeepSeek API Key"),
            if m.b("aiKeySaved") {
                d(tr, "Ayarlı", "Set")
            } else {
                d(tr, "Eksik", "Missing")
            },
        ),
        (
            "jev",
            "⚡",
            json!("Jev (System One)"),
            if m.s("jevEngine") == "typesafe" {
                json!("Jev API")
            } else {
                d(tr, "Yerel cekirdek", "Local core")
            },
        ),
        (
            "drive",
            "☁️",
            t("drive_sync"),
            if m.b("driveUrl") {
                t("drive_active")
            } else {
                t("drive_off")
            },
        ),
        (
            "notif",
            "🔔",
            t("notifications"),
            if m.b("notifOn") {
                d(tr, "Açık", "On")
            } else {
                d(tr, "Kapalı", "Off")
            },
        ),
        (
            "pin",
            "🔒",
            t("pin_protect"),
            if m.b("vault") {
                d(tr, "Açık", "Unlocked")
            } else {
                d(tr, "Kilitli", "Locked")
            },
        ),
    ];
    let n = bolumler.len();
    let satirlar: Vec<Value> = bolumler
        .into_iter()
        .enumerate()
        .map(|(i, (id, simge, etiket, deger))| {
            let open = acik == id;
            // `sec.val&&...`: bos metin (veri bolumu) cizilmez; ceviri nesnesi her zaman doludur.
            let deger_var = !deger.as_str().is_some_and(str::is_empty);
            e(
                "div",
                sjv(
                    r##"{"key":"¤0","style":{"borderBottom":"¤1"}}"##,
                    vec![json!(id), json!(if i < n - 1 { "1px solid var(--border)" } else { "none" })],
                ),
                vec![
                    e(
                        "button",
                        sjv(
                            r##"{"onClick":"¤0","style":{"width":"100%","display":"flex","alignItems":"center","gap":10,"padding":"13px 18px","background":"none","border":"none","cursor":"pointer","textAlign":"left"}}"##,
                            vec![h("setSec", vec![if open { Value::Null } else { json!(id) }])],
                        ),
                        vec![
                            e("span", sj(r##"{"style":{"fontSize":16,"width":22,"textAlign":"center"}}"##), vec![json!(simge)]),
                            e(
                                "span",
                                sj(r##"{"style":{"flex":1,"fontSize":13,"fontWeight":600,"color":"var(--txt)"}}"##),
                                vec![etiket],
                            ),
                            if deger_var {
                                e(
                                    "span",
                                    sj(r##"{"style":{"fontSize":11,"color":"var(--sub)","fontWeight":500,"marginRight":4}}"##),
                                    vec![deger],
                                )
                            } else {
                                json!("")
                            },
                            e(
                                "span",
                                sjv(
                                    r##"{"style":{"fontSize":10,"color":"var(--dim)","transform":"¤0","transition":"transform 0.2s"}}"##,
                                    vec![json!(if open { "rotate(180deg)" } else { "rotate(0deg)" })],
                                ),
                                vec![json!("▼")],
                            ),
                        ],
                    ),
                    eger(open, || {
                        e(
                            "div",
                            sj(r##"{"className":"fade-in","style":{"padding":"4px 18px 14px"}}"##),
                            bolum_icerik(m, id, tr),
                        )
                    }),
                ],
            )
        })
        .collect();
    e(
        "div",
        sj(r##"{"className":"glass fade-in","style":{"margin":"0 16px 16px","padding":"4px 0"}}"##),
        vec![
            liste(satirlar),
            e(
                "div",
                sj(
                    r##"{"style":{"padding":"12px 18px","borderTop":"1px solid var(--border)","fontSize":10,"color":"var(--dim)","textAlign":"center"}}"##,
                ),
                vec![
                    json!("Para Kontrol v"),
                    m.v("version").clone(),
                    json!(" · "),
                    m.v("modelLabel").clone(),
                    json!(" · "),
                    m.v("jevLabel").clone(),
                    json!(" · "),
                    d(
                        tr,
                        "veriler yalnızca bu cihazda",
                        "data stays on this device",
                    ),
                ],
            ),
        ],
    )
}

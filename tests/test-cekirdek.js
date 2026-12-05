/**
 * test-cekirdek.js — Rust/WASM cekirdegi ile ESKI JavaScript uygulamasinin esdegerligi.
 *
 * Her tasinan fonksiyon, deterministik rastgele (LCG) girdilerde iki uygulamayla calistirilir;
 * sonuclar derin karsilastirilir (kayan noktada 1e-12 goreli tolerans, NaN = NaN).
 * Eski uygulamalar tests/eski-cekirdek.js icindedir (uygulamada yuklenmez).
 */
const fs = require("fs");
const path = require("path");
const vm = require("vm");
const { createSuite } = require("./tiny");
const { boot } = require("./harness");

const s = createSuite("test-cekirdek.js");
let tohum = 20261202;
function r() { tohum = (tohum * 1103515245 + 12345) % 2147483648; return tohum / 2147483648; }
function sec(a) { return a[Math.floor(r() * a.length)]; }
function int(n) { return Math.floor(r() * n); }

const HARF = "0123456789.,-₺$ abcçğıİöşüÇĞÖŞÜIéèâñKÅ'\t\n\u0001#ABCDEFxyz:_";
function metin(n) { let o = ""; const k = int(n + 1); for (let i = 0; i < k; i++) o += sec(HARF); return o; }
function sayiMetni() { return sec(["", "-", "1.234,56", "1,234.56", "0.500", "12,50", "₺ 1.200", "1.2.3", "-1,5", "1e3", "  42 ", "abc"]) + (r() < 0.3 ? metin(4) : ""); }
function deger(derin) {
  const t = int(derin > 0 ? 9 : 7);
  switch (t) {
    case 0: return metin(12);
    case 1: return sayiMetni();
    case 2: return sec([0, -0.5, 1, 1e9 + 5, -3e9, 12.345, NaN, Infinity, 2026, 0.1 + 0.2]);
    case 3: return sec([true, false]);
    case 4: return null;
    case 5: return undefined;
    case 6: return sec(["2026-03-01", "2026-13-01", "1999-01-01", "2026-02-30T10:00", "2026-07", "2026-00", "#22C55E", "#abc", " #12ab34 "]);
    case 7: return [deger(derin - 1), deger(derin - 1)];
    default: { const o = {}; o[sec(["a", "id", "1", "0", "x"])] = deger(derin - 1); return o; }
  }
}

function yakin(a, b) {
  if (typeof a === "number" && typeof b === "number") {
    if (isNaN(a) && isNaN(b)) return true;
    if (a === b) return true;
    return Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(a), Math.abs(b));
  }
  if (a === null || b === null || typeof a !== "object" || typeof b !== "object") return a === b;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a).filter((k) => a[k] !== undefined), kb = Object.keys(b).filter((k) => b[k] !== undefined);
  if (ka.length !== kb.length) return false;
  return ka.every((k) => yakin(a[k], b[k]));
}

(async () => {
  const w = await boot({ skipRenderWait: true });
  class SabitDate extends Date { static now() { return 1700000000000; } }
  const eski = vm.createContext({ ini: () => w.ini(), DC: w.DC, Date: SabitDate });
  vm.runInContext(fs.readFileSync(path.join(__dirname, "eski-cekirdek.js"), "utf8"), eski);
  vm.runInContext(fs.readFileSync(path.join(__dirname, "eski-jev-mantik.js"), "utf8"), eski);
  const yeni = (ad, args) => w.PK.cagir(ad, args);

  function karsilastir(ad, uret, n, yeniFn) {
    let hata = null, i = 0, sayi = 0;
    for (; i < n && !hata; i++) {
      const args = uret();
      let beklenen, gelen;
      try { beklenen = eski[ad].apply(null, args); } catch (e) { continue; } /* eski kod istisna: kapsam disi */
      sayi++;
      gelen = yeniFn ? yeniFn(args) : ad === "sanitizeRemote" ? yeni(ad, [args[0], w.ini(), w.DC, 1700000000000]) : yeni(ad, args);
      if (!yakin(gelen, beklenen)) hata = { args, beklenen, gelen };
    }
    s.ok(ad + ": " + sayi + "/" + n + " rastgele girdide eski JS ile ayni", !hata && sayi >= n * 0.9,
      hata ? JSON.stringify(hata, (k, v) => (v === undefined ? "<undefined>" : v)).slice(0, 600) : "");
  }

  karsilastir("parseNum", () => [r() < 0.8 ? sayiMetni() : deger(0)], 3000);
  karsilastir("mkk", () => [2000 + int(60), int(14) - 1], 300);
  karsilastir("dueDateForMonth", () => [2000 + int(60), int(14) - 1, sec([1, 15, 29, 30, 31, 0, "31", "x", -3, "7abc", undefined])], 1000);
  karsilastir("dueDateForMonthKey", () => [sec(["2026-01", "2024-02", "2023-02", "2026-12"]), sec([31, 28, "29", 0, undefined])], 300);
  karsilastir("prd", () => [sec(["2026-03-09", "2026-3", "x", "2026-12-31"])], 100);
  for (const ad of ["sText", "sStr"]) karsilastir(ad, () => [deger(1), int(20)], 1500);
  for (const ad of ["sIcon", "sId", "sColor", "sDateStr", "sMonthKey"]) karsilastir(ad, () => [deger(1)], 1500);
  karsilastir("sNum", () => [deger(1), -int(100), int(1000)], 1500);

  function uzak() {
    const liste = (f, n) => Array.from({ length: int(n) }, f);
    const o = {
      categories: liste(() => ({ id: sec(["market", "yemek", "x y", "", deger(0)]), label: sec(["Market", " ", deger(0)]), icon: deger(0), color: sec(["#22c55e", "#FF0000", "red", deger(0)]) }), 4),
      expenses: liste(() => (r() < 0.1 ? deger(0) : { id: deger(0), amount: sec([12.5, "150", -20, 2e9, deger(0)]), category: sec(["market", "yok", deger(0)]), note: deger(0), date: sec(["2026-03-01", "bozuk", deger(0)]), time: deger(0), recurringId: r() < 0.3 ? deger(0) : undefined, autoRecurring: r() < 0.2 }), 6),
      incomeEntries: liste(() => ({ id: deger(0), monthKey: sec(["2026-03", "2026-13", deger(0)]), amount: deger(0), category: deger(0), note: deger(0) }), 3),
      incomes: { "2026-01": sec([1000, "x", -5]), "2026-13": 5, "1": 2 },
      debts: liste(() => ({ id: deger(0), label: deger(0), icon: deger(0), total: deger(0), paid: sec([0, 10, deger(0)]), payments: liste(() => ({ id: deger(0), amount: deger(0), date: sec(["2026-01-01", deger(0)]) }), 3) }), 3),
      budgets: { market: sec([100, 0, "50", -1]), yok: 5, "x y": 3 },
      templates: liste(() => ({ id: deger(0), category: deger(0), amount: deger(0), note: deger(0), label: deger(0) }), 3),
      recurring: liste(() => ({ id: deger(0), label: deger(0), category: deger(0), amount: deger(0), dayOfMonth: sec([1, 15.5, 40, "3", deger(0)]), paidMonths: [deger(0), "2026-01"] }), 3),
      savings: sec([{ goal: deger(0), label: deger(0) }, null, 5, undefined]),
      budgetProfiles: liste(() => ({ id: deger(0), name: deger(0), budgets: { market: deger(0), "x y": 2 } }), 3),
      aiNotes: { "2026-01": liste(() => ({ id: deger(0), ts: deger(0), mode: deger(0), headline: deger(0), summary: deger(0), bullets: [deger(0)], actions: [deger(0)] }), 2), bozuk: [] },
      jevAnomalies: liste(() => ({ id: deger(0), kind: sec(["cat_daily_spike", "freq_spike", "kotu", deger(0)]), severity: sec(["high", "warn", "x"]), categoryId: deger(0), score: deger(0), pValue: deger(0), ts: deger(0), data: { a: deger(0), b: 1, c: "x", d: true, e: [1] } }), 3),
      jevMeta: sec([{ scanTs: deger(0), seen: [deger(0), "a.b"] }, null, 0]),
    };
    return [r() < 0.05 ? deger(0) : o];
  }
  karsilastir("sanitizeRemote", uzak, 400);
  const durum = () => ({ expenses: Array.from({ length: int(3) }, () => ({ amount: deger(0) })), incomes: r() < 0.5 ? { a: 1 } : {}, debts: [{ total: deger(0), paid: deger(0), payments: r() < 0.5 ? [1] : [] }], savings: { goal: deger(0) }, budgets: r() < 0.3 ? { m: 1 } : {} });
  karsilastir("stateRecordCount", () => [r() < 0.1 ? deger(0) : durum()], 800);
  karsilastir("drivePushBlocked", () => [durum(), r() < 0.2], 500);
  karsilastir("remoteSuspicious", () => [durum(), durum()], 800);

  const dizi = () => Array.from({ length: int(12) }, () => sec([r() * 100, int(5), 1000 * r(), 0, 5]));
  for (const ad of ["jevSum", "jevMean", "jevStd", "jevMedian", "jevMad"]) karsilastir(ad, () => [dizi()], 800);
  karsilastir("jevVariance", () => [dizi(), r() < 0.5 ? undefined : r() * 50], 800);
  karsilastir("jevModifiedZ", () => [dizi(), r() * 500], 1500);
  for (const ad of ["jevErr", "jevNormCdf", "jevNormSf"]) karsilastir(ad, () => [(r() - 0.5) * 12], 800);
  karsilastir("jevLogFact", () => [int(200)], 300);
  karsilastir("jevPoissonTailGe", () => [int(40) - 2, sec([0, -1, r() * 10, r() * 100, 61, NaN])], 1500);
  karsilastir("jevWilsonUpper", () => [int(20), int(30), r() < 0.5 ? undefined : 1.96], 800);
  karsilastir("jevWelch", () => [dizi(), dizi()], 1500);
  for (const ad of ["jevClamp01", "jevProb01"]) karsilastir(ad, () => [sec([deger(0), r() * 1.2 - 0.1, 1.0000001, "0.5", ""])], 1500);
  const logit = () => { const o = {}; for (const k of ["a", "b", "2", "0"].slice(0, 1 + int(4))) o[k] = sec([r() * 6 - 3, null, "x", NaN, 0]); return o; };
  karsilastir("jevSoftmax", () => [r() < 0.1 ? deger(0) : logit()], 1500);
  const soru = () => sec([{ type: "noul" }, { type: "choice", criteria: { a: "A", b: "B", c: "C" } }, { type: "score", criteria: ["Yok", "Az", "Orta", "Cok"] }, { type: "kotu" }, null, { type: "choice", criteria: {} }]);
  const ham = () => sec([null, undefined, r(), r() * 3 - 1, { p: r(), confidence: r() }, { logits: logit() }, { logits: { 0: 1, 3: 2, a: 1 } }, "x"]);
  karsilastir("jevLocalAnswer", () => [soru(), ham()], 2000);
  const tr = () => sec(["İSTANBUL Kart'ı", "Migros'tan süt ve ekmek aldık, 120 TL", "Çok güzel ŞEKER", "café crème brûlée", "Ångström K", "odeme yaptim", "", null, undefined, 42]) + (r() < 0.5 ? metin(10) : "");
  for (const ad of ["jevNorm", "jevTokens"]) karsilastir(ad, () => [tr()], 2000);

  /* ─── B2a: Jev mantik katmani (eski JS = tests/eski-jev-mantik.js) ───
     Zaman bagimsiz fonksiyonlar UYGULAMA sarmalayicisiyla (w.jevX) karsilastirilir;
     Date.now kullananlar PK.cagir ile sabit "simdi" (1700000000000) verilerek. */
  const SIMDI = 1700000000000;
  const app = (ad) => (args) => w[ad].apply(null, args);
  const PARCA = ["Migros", "market", "1.200,50", "TL", "tl", "₺", "lira", "TRY", "3 adet", "12.03.2026", "fiyatı", "FİYAT", "Fiyat",
    "toplam", "tutarı", "tutar", "-", "—", ",", ";", ".", "  ", "\t", "kisi", "ay", "gun", "1200tl", "₺1.200", "aylık", "50", "0", "x",
    "Netflix", "abonelik", "aidat", "taksit", "kira", "fatura", "ekmek", "tatil", "lüks", "kebap", "Trendyol'dan", "kulaklik", "aldik",
    "istanbulkart", "marketten", "eczane", "ilac", "1,5", "250.", "07/08/2025", "1.2.2026", "ıi"];
  const cumle = () => { let o = ""; const k = int(7); for (let i = 0; i < k; i++) o += sec(PARCA) + sec([" ", " ", "", ", ", "  "]); return o + (r() < 0.2 ? metin(4) : ""); };
  karsilastir("jevExtractAmount", () => [r() < 0.9 ? cumle() : deger(0)], 3000, app("jevExtractAmount"));
  karsilastir("jevCleanNote", () => {
    const t = r() < 0.9 ? cumle() : deger(0);
    return [t, sec([eski.jevExtractAmount(t), null, undefined, { raw: sec(["50", "TL", 5, undefined, [1, 2], ""]) }, "abc"])];
  }, 3000, app("jevCleanNote"));
  karsilastir("jevParseLoose", () => [sec(["", "```json\n{\"a\":1}\n```", "```JSON {\"b\":[1,2]}```", "sonuc: {\"a\":2} bitti", "{bu json degil",
    "﻿  {\"x\":\"y\"}  ", "[1,2]", "42", "null", "{\"a\":{\"b\":1}} ve {\"c\":2}", "}{", "\"metin\"", null, undefined, 5, { o: 1 }]) + (r() < 0.2 ? metin(3) : "")], 1500, app("jevParseLoose"));

  const KATS = [{ id: "market", label: "Market", icon: "🛒" }, { id: "yemek", label: "Yemek" }, { id: "abonelik", label: "Abonelik", icon: "" },
    { id: "ozel", label: "Kulaklik" }, { id: "x", label: "" }, { id: 7, label: "Benzin" }, { id: "giyim", label: "Giyim" }];
  const katlar = () => KATS.filter(() => r() < 0.7);
  const harcama = (gunler) => r() < 0.03 ? sec([null, 0, "x"]) : {
    category: sec(["market", "yemek", "abonelik", "ozel", 7, "7", "giyim", "yok", "", undefined]),
    amount: sec([100, 250, "50", 12.5, 1200, 35, -5, NaN, "abc", 0, 80 + int(40)]),
    note: sec(["Migros market", "yemek kebap", "", undefined, 5, "Netflix abonelik", "Kulaklik aldik", "market alisverisi"]),
    date: gunler ? gunler() : sec(["2023-11-10", "2023-01-01", "2030-01-01", "", undefined, "x", "2023-09-01T10:00", "2023-11-14"]),
  };
  const harcamalar = (n, gunler) => Array.from({ length: int(n) }, () => harcama(gunler));
  const zamanlar = (ex) => ex.map((e) => (e ? Date.parse(e.date || "") : NaN));
  karsilastir("jevHistoryStats", () => [harcamalar(25), katlar()], 1000, (a) => yeni("jevHistoryStats", [a[0], a[1], SIMDI, zamanlar(a[0])]));
  const tarihce = () => sec([null, undefined, eski.jevHistoryStats(harcamalar(20), KATS), { prior: { market: 0.5, yemek: "0.2" }, pairs: { migros: { market: 2 }, kebap: { yemek: 9, market: "1" } } }]);
  const durumK = () => ({ cats: katlar(), tokens: eski.jevTokens(cumle()), hist: tarihce() });
  karsilastir("jevCategoryLogits", () => [durumK()], 1500, app("jevCategoryLogits"));
  karsilastir("jevKeywordHits", () => [cumle(), sec([["taksit", "aidat", "her ay"], ["market", "lüks", "takı"], [], undefined])], 1000, app("jevKeywordHits"));
  karsilastir("jevCategoryQuestions", () => [katlar(), sec(["tr", "en", undefined])], 300, app("jevCategoryQuestions"));
  karsilastir("jevGateQuestions", () => [sec(["tr", "en", undefined])], 50, app("jevGateQuestions"));
  const sayiDeger = () => sec([0, 100, 300, 900, 1000, "500", undefined, null, -5, 20000, 1e6, "x", 2.5, 30, 15]);
  const girdi = () => ({ amount: sayiDeger(), budget: sayiDeger(), spent: sayiDeger(), catLabel: sec(["Market", "", undefined]), categoryId: sec(["market", undefined]),
    note: sec([cumle(), undefined, null, "aidat taksit", "tatil konser"]), dayOfMonth: sayiDeger(), daysInMonth: sec([30, 31, 0, undefined, 28]),
    monthIncome: sayiDeger(), monthExpense: sayiDeger(), prevMonthSpent: sayiDeger() });
  karsilastir("jevGateState", () => [girdi()], 2000, app("jevGateState"));
  for (const ad of ["catPick", "catReview"]) karsilastir("jevScorer", () => [ad, durumK()], 800, (a) => w.JEV_SCORERS[a[0]](a[1]));
  for (const ad of ["gateBudgetFit", "gateRisk", "gateRepeat", "gateEssential"]) karsilastir("jevScorer", () => [ad, eski.jevGateState(girdi())], 800, (a) => w.JEV_SCORERS[a[0]](a[1]));

  const cevap = () => sec([undefined, null, { abstain: r() < 0.3, confidence: sec([0, 0.1, 0.5, 0.9, "0.7", -1]), choice: sec(["safe", "watch", "strain", "breach", "market", "__none__", "yemek", 5]),
    noul: sec([0.1, 0.5, 0.7, "0.2", undefined]), probabilities: sec([{ market: 0.6, yemek: 0.3, __none__: 0.1 }, { market: 0.4, yemek: 0.38 }, {}, undefined, { yemek: "0.9" }]) }]);
  const yanit = () => sec([null, undefined, 0, { engine: sec(["local", "typesafe", undefined]), latencyMs: sec([0, 12, undefined]),
    answers: sec([undefined, { category: cevap(), needs_review: cevap(), risk_class: cevap(), budget_fit: cevap(), repeat_risk: cevap(), essential: cevap() }]) }]);
  karsilastir("jevComposeGateVerdict", () => { const g = girdi(); const l = sec(["tr", "en"]);
    return [g, r() < 0.5 ? eski.jevAskLocal(eski.jevGateState(g), eski.jevGateQuestions(l), eski.JEV_LOCAL_PLAN_GATE, l) : yanit(), l]; }, 2000, app("jevComposeGateVerdict"));
  karsilastir("jevRiskGateSync", () => [girdi(), sec(["tr", "en"])], 1000, app("jevRiskGateSync"));
  karsilastir("jevCategorizeCompose", () => { const t = cumle(), c = katlar(), l = sec(["tr", "en"]);
    const res = r() < 0.5 ? eski.jevAskLocal({ text: t, tokens: eski.jevTokens(t), cats: c, hist: tarihce() || { prior: {}, pairs: {} } }, eski.jevCategoryQuestions(c, l), eski.JEV_LOCAL_PLAN_CAT, l) : yanit();
    return [t, c, res, l, sec([eski.jevExtractAmount(t), null])]; }, 2000, app("jevCategorizeCompose"));
  karsilastir("jevCategorizeLocal", () => [cumle(), katlar(), tarihce(), sec(["tr", "en"])], 1500, app("jevCategorizeLocal"));
  karsilastir("jevNormalizeAnswers", () => {
    const tip = () => sec(["choice", "score", "noul", "x", undefined, "constructor"]);
    const asked = {}; const raw = { answers: {} };
    for (const k of ["q1", "q2", "0"].slice(0, 1 + int(3))) {
      asked[k] = sec([{ type: tip(), criteria: sec([{ a: "", b: "", c: "" }, ["A", "B", "C"], {}, [], undefined]) }, null, "s"]);
      raw.answers[k] = sec([undefined, 5, { type: tip(), choice: sec(["a", "b", "z", "", undefined]), score: sec([0, 1, 2, "1", 3, -1, "abc", 1.5, "2x"]),
        noul: sec([0.3, "0.9", 2, null, undefined, 1.0000001]), confidence: sec([undefined, 0.7, "x", 2, null, ""]),
        probabilities: sec([{ a: 0.5, b: 0.3, c: 0.2 }, { a: "0.6", b: 0.6, c: 0 }, { a: 0, b: 0, c: 0 }, { 0: 0.2, 1: 0.3, 2: 0.4 }, { 0: 1, 1: NaN, 2: 0 }, { a: 1.2 }, undefined]) }]);
    }
    return [sec([raw, raw, deger(1)]), sec([asked, asked, deger(1)])];
  }, 3000, app("jevNormalizeAnswers"));

  /* Anomali taramasi: bugun etrafinda 0-75 gunluk gercekci veri (sicrama, sik islem, abonelik) */
  const gunAnahtari = (b, geri) => { const d = new Date(b.y, b.m, b.d - geri); return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0"); };
  const tarama = () => {
    const bugun = sec(["2026-03-09", "2026-01-31", "2024-03-01", "2026-12-15", "2025-02-28"]);
    const b = eski.prd(bugun);
    const ex = harcamalar(80, () => r() < 0.08 ? sec(["", "x", undefined]) : gunAnahtari(b, sec([0, 0, 1, 2, int(10), int(30), int(75)])));
    if (r() < 0.5) for (let i = 0; i < 4 + int(4); i++) ex.push({ category: "market", amount: sec([5000, 9000, 120]), note: "buyuk alisveris", date: bugun });
    if (r() < 0.5) for (let i = 0; i < 4; i++) ex.push({ category: "abonelik", amount: 149.99, note: "Netflix uyelik", date: gunAnahtari(b, 30 * i + 3) });
    if (r() < 0.4) { for (let i = 1; i < 25; i++) if (r() < 0.8) ex.push({ category: "yemek", amount: 50 + int(15), note: "ogle yemek", date: gunAnahtari(b, i) });
      ex.push({ category: "yemek", amount: sec([900, 5000, 300]), note: "dugun yemegi", date: bugun }); }
    const budgets = sec([{}, { market: 2000, yemek: "500", abonelik: 100, 7: 50 }, { market: 100 }]);
    return [sec([{ expenses: ex, categories: katlar(), budgets: budgets }, { expenses: ex.slice(0, 5), categories: KATS }, null, { expenses: ex }]), sec(["tr", "en"]), bugun];
  };
  let bulunan = 0, sirasiz = 0, highOnde = 0; const turler = new Set(), RANK = { high: 0, warn: 1, info: 2 };
  karsilastir("jevScanAnomalies", () => tarama(), 400, (a) => { const o = yeni("jevScanAnomalies", [a[0], a[1], a[2], SIMDI, 12]); bulunan += o.length; o.forEach((x) => turler.add(x.kind));
    for (let i = 1; i < o.length; i++) if (RANK[o[i - 1].severity] > RANK[o[i].severity]) sirasiz++;
    if (o.length > 1 && o[0].severity === "high" && o.some((x) => x.severity !== "high")) highOnde++;
    return o; });
  s.ok("jevScanAnomalies: onem sirasi high -> warn -> info (v13.1; " + highOnde + " karisik listede high basta)", sirasiz === 0 && highOnde > 5);
  s.ok("jevScanAnomalies: rastgele veride anomali uretildi (" + bulunan + "; turler: " + [...turler].sort().join(",") + ")", bulunan > 100 && turler.size >= 7);
  karsilastir("jevDayList", () => [harcamalar(30)], 500, app("jevDayList"));
  karsilastir("jevDailySeries", () => { const t = tarama(); const ex = (t[0] && t[0].expenses) || []; return [eski.jevDayList(ex), sec(["market", 7, "7", "yemek"]), sec([30, 5, 0, 2.5]), t[2]]; }, 500, app("jevDailySeries"));
  karsilastir("jevAnomalyToPrompt", () => { const t = tarama(); let l = []; try { l = eski.jevScanAnomalies(t[0], t[1], t[2]); } catch (e) { /* null harcama: eski kod istisna */ }
    return [sec([l[0], l[1], null, undefined, { kind: "x", data: { a: [1, 2], b: null, c: { d: 1 } } }]), sec(["Market", undefined, 5]), t[1]]; }, 400, app("jevAnomalyToPrompt"));

  s.ok("uygulama fonksiyonlari WASM sarmalayicisi", /PK\.cagir\("parseNum"/.test(w.parseNum.toString()));
  s.eq("cekirdek bilinmeyen fonksiyonda hata verir", (() => { try { w.PK.cagir("yok", []); return "yok"; } catch (e) { return e.message; } })(), "bilinmeyen cekirdek fonksiyonu: yok");
  s.done();
})();

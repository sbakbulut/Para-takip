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
  const yeni = (ad, args) => w.PK.cagir(ad, args);

  function karsilastir(ad, uret, n) {
    let hata = null, i = 0, sayi = 0;
    for (; i < n && !hata; i++) {
      const args = uret();
      let beklenen, gelen;
      try { beklenen = eski[ad].apply(null, args); } catch (e) { continue; } /* eski kod istisna: kapsam disi */
      sayi++;
      gelen = ad === "sanitizeRemote" ? yeni(ad, [args[0], w.ini(), w.DC, 1700000000000]) : yeni(ad, args);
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

  s.ok("uygulama fonksiyonlari WASM sarmalayicisi", /PK\.cagir\("parseNum"/.test(w.parseNum.toString()));
  s.eq("cekirdek bilinmeyen fonksiyonda hata verir", (() => { try { w.PK.cagir("yok", []); return "yok"; } catch (e) { return e.message; } })(), "bilinmeyen cekirdek fonksiyonu: yok");
  s.done();
})();

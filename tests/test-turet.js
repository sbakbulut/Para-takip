/**
 * test-turet.js — Rust `turet` (turetilmis veriler) ile ESKI App useMemo hesaplarinin esdegerligi.
 *
 * Deterministik rastgele (LCG) durumlarda iki uygulama calistirilir; her alan JSON.stringify ile
 * BIREBIR karsilastirilir (anahtar sirasi ve toplama sirasi dahil; tolerans yok).
 * Eski uygulama tests/eski-turet.js icindedir (uygulamada yuklenmez).
 */
const { createSuite } = require("./tiny");
const { boot } = require("./harness");
const { eskiTuret, eskiAiTaslak, eskiYillik } = require("./eski-turet");

const s = createSuite("test-turet.js");
let tohum = 20261205;
function r() { tohum = (tohum * 1103515245 + 12345) % 2147483648; return tohum / 2147483648; }
function sec(a) { return a[Math.floor(r() * a.length)]; }
function int(n) { return Math.floor(r() * n); }

const MO = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
const MOE = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const AYLAR = ["2025-09", "2025-10", "2025-11", "2025-12", "2026-01", "2026-02", "2026-03", "2026-04"];
const KAT_ID = ["market", "yemek", "ulasim", "fatura", "1", "10", "2", "x", "0", "eglence"];

function tutar() {
  return sec([int(5000), int(100000) / 100, 0, 350, 1250.5, 0.1, 0.2, -50, 99999, int(20) * 25, 12.345]);
}
function gun(ay) { return ay + "-" + String(1 + int(31)).padStart(2, "0"); }
function durum() {
  const n = int(60);
  const expenses = [];
  for (let i = 0; i < n; i++) {
    const e = { id: "e" + i, amount: tutar(), category: sec(KAT_ID), date: gun(sec(AYLAR)), note: sec(["", "Migros", "kira", "TV"]) };
    if (r() < 0.15) e.recurringId = "r" + int(3);
    if (r() < 0.1) e.autoRecurring = true;
    if (r() < 0.05) e.date = sec(["", "2026-03", "2026-03-xx"]);
    expenses.push(e);
  }
  const incomeEntries = [];
  for (let i = 0; i < int(6); i++) incomeEntries.push({ id: "i" + i, amount: sec([30000, 12500.75, 0, 800]), monthKey: sec(AYLAR) });
  const incomes = {};
  for (let i = 0; i < int(4); i++) incomes[sec(AYLAR)] = sec([40000, 0, 15000.5]);
  const debts = [];
  for (let i = 0; i < int(4); i++) debts.push({ id: "d" + i, total: sec([0, 10000, 5000.5]), paid: sec([0, 2500, 12000]) });
  const budgets = {};
  for (let i = 0; i < int(6); i++) budgets[sec(KAT_ID)] = sec([0, 500, 2000, 10000, 1e6]);
  return { expenses, incomeEntries, incomes, debts, budgets };
}
function kategoriler() {
  const l = KAT_ID.filter(() => r() < 0.7).map((id) => ({ id, label: "K-" + id, icon: "🏷️", color: "#123456" }));
  return l;
}

(async () => {
  const w = await boot({ skipRenderWait: true });
  const N = 1500;
  const alanlar = ["tM", "tSe", "tT", "cTo", "eDs", "todayTopCat", "monthlyInsights", "mIn", "cIn", "incMKval",
    "monthlyAiInput", "cSp", "tD", "mComp", "cashflow", "budgetAlert", "annualData"];
  /* Para bicimi (Intl) JS'te kalir: test icin ayirt edici bir sahte f(). */
  const f = (x) => "F(" + String(x) + ")";
  const mkkJs = (y, m) => y + "-" + String(m + 1).padStart(2, "0");
  let taslakHata = null, taslakSayi = 0;
  const hatalar = {};
  for (let i = 0; i < N; i++) {
    const S = durum(), cats = kategoriler();
    const nowM = sec([2, 0, 11]), nowY = 2026, nowDay = 1 + int(28);
    const cMK = nowY + "-" + String(nowM + 1).padStart(2, "0");
    const o = { vMK: sec(AYLAR.concat([cMK])), cMK, incMK: sec(AYLAR), dt: gun(sec(AYLAR)),
      today: cMK + "-" + String(nowDay).padStart(2, "0"), nowDay, nowY, nowM, MN: sec([MO, MOE]) };
    const eski = eskiTuret(S, cats, o);
    eski.annualData = eskiYillik(S, cats, new Date(o.nowY, o.nowM, o.nowDay), mkkJs);
    const yeni = w.PK.cagir("turet", [S, cats, o]);
    for (const lang of ["tr", "en"]) {
      const ai = eski.monthlyAiInput;
      const aiVer = int(6);
      const x = JSON.stringify(eskiAiTaslak(ai, lang, aiVer, f));
      const para = ai ? { exp: f(ai.totals.expense || 0), anom: ai.notable.anomaly ? f(ai.notable.anomaly.amount) : "",
        day: ai.notable.topDay ? f(ai.notable.topDay.amount) : "" } : {};
      const y = JSON.stringify(w.PK.cagir("aiTaslak", [yeni.monthlyAiInput, lang, aiVer % 3, para]));
      if (ai) taslakSayi++;
      if (x !== y && !taslakHata) taslakHata = "durum " + i + " " + lang + "\n  eski: " + x + "\n  yeni: " + y;
    }
    for (const a of alanlar) {
      const x = JSON.stringify(eski[a]), y = JSON.stringify(yeni[a]);
      if (x !== y && !hatalar[a]) hatalar[a] = "durum " + i + "\n  eski: " + x.slice(0, 400) + "\n  yeni: " + y.slice(0, 400);
    }
  }
  s.ok("aiTaslak: " + taslakSayi + " dolu girdide (3 kip x 2 dil) eski taslakla birebir", !taslakHata && taslakSayi > 1000, taslakHata || "");
  for (const a of alanlar) s.ok("turet." + a + ": " + N + " rastgele durumda eski hesapla birebir", !hatalar[a], hatalar[a] || "");
  s.done();
})().catch((e) => { console.error(e); process.exit(1); });

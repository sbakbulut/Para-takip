/* eski-turet.js — v14.0'daki App useMemo hesaplarinin (Rust'a tasinmadan onceki) birebir kopyasi.
   Yalniz tests/test-turet.js esdegerlik testinde kullanilir; uygulamada yuklenmez.
   Degisiklikler: tdy() -> o.today, new Date().getDate() -> o.nowDay, now -> o.nowY/o.nowM. */
function eskiTuret(S, cats, o) {
  function mkk(y, m) { return y + "-" + String(m + 1).padStart(2, "0"); }
  function fc(id) { return cats.find(function (c) { return c.id === id; }) || { icon: "📦", label: id, color: "#78716c" }; }
  var vMK = o.vMK, cMK = o.cMK, incMK = o.incMK, dt = o.dt, MN = o.MN;
  function tdy() { return o.today; }
  var now = new Date(o.nowY, o.nowM, o.nowDay);

  var mEx = S.expenses.filter(function (e) { return e.date && e.date.startsWith(vMK); });
  var sEx = S.expenses.filter(function (e) { return e.date === dt; });
  var tM = mEx.reduce(function (s, e) { return s + e.amount; }, 0);
  var tSe = sEx.reduce(function (s, e) { return s + e.amount; }, 0);
  var tT = (function () { var td = tdy(); return S.expenses.filter(function (e) { return e.date === td; }).reduce(function (s, e) { return s + e.amount; }, 0); })();
  var cTo = (function () { var m = {}; mEx.forEach(function (e) { m[e.category] = (m[e.category] || 0) + e.amount; }); return m; })();
  var eDs = (function () { var m = {}; mEx.forEach(function (e) { var d = parseInt(e.date.split("-")[2]); m[d] = (m[d] || 0) + e.amount; }); return m; })();
  var todayTopCat = (function () {
    var totals = {}; (S.expenses || []).forEach(function (e) { if (e.date !== tdy()) return; totals[e.category] = (totals[e.category] || 0) + e.amount; });
    var topId = null, topAmount = 0; Object.keys(totals).forEach(function (id) { if (totals[id] > topAmount) { topId = id; topAmount = totals[id]; } });
    return topId ? { cat: fc(topId), amount: topAmount } : null;
  })();
  var monthlyInsights = (function () {
    var parts = vMK.split("-"), y = +parts[0], m = +parts[1] - 1;
    var prevDate = new Date(y, m - 1, 1), prevMK = mkk(prevDate.getFullYear(), prevDate.getMonth());
    var prevEx = (S.expenses || []).filter(function (e) { return e.date && e.date.startsWith(prevMK); });
    var prevTotal = prevEx.reduce(function (sum, e) { return sum + e.amount; }, 0);
    if (!mEx.length && !prevEx.length) return null;
    var currByCat = {}, prevByCat = {}, dayTotals = {};
    mEx.forEach(function (e) {
      currByCat[e.category] = (currByCat[e.category] || 0) + e.amount;
      dayTotals[e.date] = (dayTotals[e.date] || 0) + e.amount;
    });
    prevEx.forEach(function (e) { prevByCat[e.category] = (prevByCat[e.category] || 0) + e.amount; });
    var catIds = {}; Object.keys(currByCat).forEach(function (id) { catIds[id] = true; }); Object.keys(prevByCat).forEach(function (id) { catIds[id] = true; });
    var categoryBreakdown = Object.keys(catIds).map(function (id) {
      var current = currByCat[id] || 0, previous = prevByCat[id] || 0;
      return { cat: fc(id), current: current, previous: previous, change: current - previous, share: tM > 0 ? current / tM : 0 };
    }).sort(function (a, b) { return b.current - a.current; });
    var topCurrent = categoryBreakdown[0] || null;
    var topGrowth = categoryBreakdown.filter(function (item) { return item.change > 0; }).sort(function (a, b) { return b.change - a.change; })[0] || null;
    var topDecline = categoryBreakdown.filter(function (item) { return item.change < 0; }).sort(function (a, b) { return a.change - b.change; })[0] || null;
    var avgTxn = mEx.length ? tM / mEx.length : 0;
    var biggestExpense = null;
    mEx.forEach(function (e) { if (!biggestExpense || e.amount > biggestExpense.amount) biggestExpense = e; });
    var anomaly = null;
    if (biggestExpense && biggestExpense.amount >= Math.max(avgTxn * 2.2, Math.max(350, tM * 0.12))) {
      anomaly = { expense: biggestExpense, cat: fc(biggestExpense.category) };
    }
    var topDay = null;
    Object.keys(dayTotals).forEach(function (date) {
      if (!topDay || dayTotals[date] > topDay.amount) topDay = { date: date, day: +date.slice(-2), amount: dayTotals[date] };
    });
    var recurringTotal = mEx.reduce(function (sum, e) { return sum + ((e.recurringId || e.autoRecurring) ? e.amount : 0); }, 0);
    var recurringShare = tM > 0 ? recurringTotal / tM : 0;
    var activeDays = Object.keys(dayTotals).length;
    var currentDays = vMK === cMK ? Math.max(1, o.nowDay) : new Date(y, m + 1, 0).getDate();
    var prevDays = new Date(prevDate.getFullYear(), prevDate.getMonth() + 1, 0).getDate();
    var dailyAverage = tM / currentDays;
    var previousDailyAverage = prevTotal > 0 ? prevTotal / prevDays : 0;
    var paceDeltaPct = previousDailyAverage > 0 ? ((dailyAverage - previousDailyAverage) / previousDailyAverage) * 100 : null;
    var budgetRisk = null;
    cats.forEach(function (c) {
      var spent = currByCat[c.id] || 0, limit = S.budgets[c.id] || 0;
      if (limit <= 0 || spent <= 0) return;
      var ratio = spent / limit;
      if (!budgetRisk || ratio > budgetRisk.ratio) budgetRisk = { cat: c, spent: spent, limit: limit, ratio: ratio };
    });
    return {
      currentTotal: tM, previousTotal: prevTotal, deltaAmount: tM - prevTotal,
      deltaPct: prevTotal > 0 ? ((tM - prevTotal) / prevTotal) * 100 : null,
      dailyAverage: dailyAverage, previousDailyAverage: previousDailyAverage, paceDeltaPct: paceDeltaPct,
      activeDays: activeDays, categoryBreakdown: categoryBreakdown, topCurrent: topCurrent, topGrowth: topGrowth,
      topDecline: topDecline, anomaly: anomaly, topDay: topDay, recurringTotal: recurringTotal,
      recurringShare: recurringShare, budgetRisk: budgetRisk
    };
  })();
  function gelir(k) {
    var en = (S.incomeEntries || []).filter(function (e) { return e.monthKey === k; });
    if (en.length > 0) return en.reduce(function (s, e) { return s + e.amount; }, 0);
    return (S.incomes && S.incomes[k]) || 0;
  }
  var mIn = gelir(vMK), cIn = gelir(cMK), incMKval = gelir(incMK);
  var monthlyAiInput = (function () {
    if (!monthlyInsights) return null;
    var mi = monthlyInsights;
    var signals = [], hints = [];
    if (mi.deltaAmount > 0) signals.push("spend_up");
    if (mi.deltaAmount < 0) signals.push("spend_down");
    if (mi.topGrowth && mi.topGrowth.change > 0) signals.push("category_growth");
    if (mi.anomaly) signals.push("large_single_expense");
    if (mi.budgetRisk && mi.budgetRisk.ratio >= 0.85) signals.push("budget_pressure");
    if (mi.recurringShare >= 0.35) signals.push("recurring_weight");
    if (mi.topGrowth && mi.topGrowth.change > 0) hints.push({ type: "category_focus", category: mi.topGrowth.cat.label, amount: mi.topGrowth.change });
    if (mi.budgetRisk && mi.budgetRisk.ratio >= 0.85) hints.push({ type: "budget_risk", category: mi.budgetRisk.cat.label, ratio: mi.budgetRisk.ratio });
    if (mi.recurringShare >= 0.35) hints.push({ type: "recurring_review", sharePct: mi.recurringShare * 100, total: mi.recurringTotal });
    if (mi.topDay) hints.push({ type: "peak_day", date: mi.topDay.date, amount: mi.topDay.amount });
    return {
      monthKey: vMK,
      totals: { income: mIn, expense: mi.currentTotal, previousExpense: mi.previousTotal, deltaAmount: mi.deltaAmount, deltaPct: mi.deltaPct,
        dailyAverage: mi.dailyAverage, previousDailyAverage: mi.previousDailyAverage, paceDeltaPct: mi.paceDeltaPct },
      topCategories: (mi.categoryBreakdown || []).slice(0, 5).map(function (item) {
        return { label: item.cat.label, icon: item.cat.icon, current: item.current, previous: item.previous, change: item.change, sharePct: item.share * 100 };
      }),
      notable: {
        topDay: mi.topDay ? { date: mi.topDay.date, amount: mi.topDay.amount } : null,
        anomaly: mi.anomaly ? { label: mi.anomaly.expense.note || mi.anomaly.cat.label, amount: mi.anomaly.expense.amount, date: mi.anomaly.expense.date } : null
      },
      recurring: { total: mi.recurringTotal, sharePct: mi.recurringShare * 100 },
      budget: mi.budgetRisk ? { category: mi.budgetRisk.cat.label, spent: mi.budgetRisk.spent, limit: mi.budgetRisk.limit, ratio: mi.budgetRisk.ratio } : null,
      signals: signals, recommendationHints: hints
    };
  })();
  var cSp = S.expenses.filter(function (e) { return e.date && e.date.startsWith(cMK); }).reduce(function (s, e) { return s + e.amount; }, 0);
  var tD = S.debts.reduce(function (s, d) { return s + Math.max(0, d.total - d.paid); }, 0);
  var mComp = (function () {
    var months = []; var d = new Date(now.getFullYear(), now.getMonth(), 1);
    for (var i = 0; i < 6; i++) {
      var mk2 = mkk(d.getFullYear(), d.getMonth());
      var exp = S.expenses.filter(function (e) { return e.date && e.date.startsWith(mk2); });
      var total = exp.reduce(function (s, e) { return s + e.amount; }, 0);
      var incE = (S.incomeEntries || []).filter(function (e) { return e.monthKey === mk2; });
      var inc = incE.length > 0 ? incE.reduce(function (s, e) { return s + e.amount; }, 0) : ((S.incomes && S.incomes[mk2]) || 0);
      var catBr = {}; exp.forEach(function (e) { catBr[e.category] = (catBr[e.category] || 0) + e.amount; });
      var topCat = null, topAmt = 0; Object.keys(catBr).forEach(function (k) { if (catBr[k] > topAmt) { topAmt = catBr[k]; topCat = k; } });
      months.push({ key: mk2, label: MN[d.getMonth()].slice(0, 3), fullLabel: MN[d.getMonth()], year: d.getFullYear(), expense: total, income: inc, net: inc - total, savingRate: inc > 0 ? Math.round(((inc - total) / inc) * 100) : null, topCat: topCat, topAmt: topAmt });
      d.setMonth(d.getMonth() - 1);
    }
    return months.reverse();
  })();
  var cashflow = mComp.filter(function (m) { return m.income > 0 || m.expense > 0; }).map(function (m) { return { label: m.label, net: m.net, income: m.income, expense: m.expense }; });
  var budgetAlert = cats.some(function (c) { var sp = cTo[c.id] || 0; var b = S.budgets[c.id] || 0; return b > 0 && sp >= b * 0.8; });
  return { tM: tM, tSe: tSe, tT: tT, cTo: cTo, eDs: eDs, todayTopCat: todayTopCat, monthlyInsights: monthlyInsights,
    mIn: mIn, cIn: cIn, incMKval: incMKval, monthlyAiInput: monthlyAiInput, cSp: cSp, tD: tD, mComp: mComp,
    cashflow: cashflow, budgetAlert: budgetAlert };
}
if (typeof module !== "undefined") module.exports = { eskiTuret: eskiTuret };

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
/* index.html v14.1'den betikle kopyalandi (monthlyAiDraftSafe ve annualData govdeleri, degistirilmeden). */
function eskiAiTaslak(monthlyAiInput,lang,aiVer,f){
    if(!monthlyAiInput)return null;
    var ai=monthlyAiInput;
    var aiMode=aiVer%3;
    var exp=ai.totals.expense||0,inc=ai.totals.income||0;
    var coverage=inc>0?(exp/inc):null;
    var headline="",summary="";
    if(lang==="tr"){
      if(aiMode===0){
        headline=ai.totals.deltaAmount>0?"Bu ay harcama temposu biraz h\u0131zlanm\u0131\u015f g\u00f6r\u00fcn\u00fcyor.":ai.totals.deltaAmount<0?"Bu ay harcama taraf\u0131 daha kontroll\u00fc ilerliyor.":"Bu ay genel harcama dengesi korunmu\u015f g\u00f6r\u00fcn\u00fcyor.";
        summary="Bu ay toplam "+f(exp)+" harcand\u0131"+(inc>0?". Gelirin yakla\u015f\u0131k %"+Math.round(Math.min(999,coverage*100))+" kadarl\u0131k k\u0131sm\u0131 kullan\u0131ld\u0131.":".");
      }else if(aiMode===1){
        headline=ai.totals.deltaAmount>0?"Bu ay para ak\u0131\u015f\u0131nda biraz daha dikkat isteyen bir tablo var.":ai.totals.deltaAmount<0?"Bu ay para y\u00f6netimi ge\u00e7en aya g\u00f6re daha rahat g\u00f6r\u00fcn\u00fcyor.":"Bu ay para ak\u0131\u015f\u0131 dengeli bir \u00e7izgide ilerliyor.";
        summary="Harcamalar\u0131n ana resmi daha net: toplam gider "+f(exp)+(inc>0?" ve bu rakam gelirin %"+Math.round(Math.min(999,coverage*100))+" seviyesinde.":".");
      }else{
        headline=ai.totals.deltaAmount>0?"Bu ay ufak bir kontrol hamlesi yapmak iyi gelebilir.":ai.totals.deltaAmount<0?"Bu ay kontrol sende, ayn\u0131 tempoyu korumak yeterli g\u00f6r\u00fcn\u00fcyor.":"Bu ay ekstra bir bask\u0131 sinyali g\u00f6r\u00fcnm\u00fcyor.";
        summary="K\u0131sa bak\u0131\u015fta toplam gider "+f(exp)+(inc>0?" ve gelirinin %"+Math.round(Math.min(999,coverage*100))+" kadarl\u0131k b\u00f6l\u00fcm\u00fc harcamaya gitmi\u015f.":".");
      }
    }else{
      if(aiMode===0){
        headline=ai.totals.deltaAmount>0?"Spending pressure looks higher this month.":ai.totals.deltaAmount<0?"Spending looks more controlled this month.":"Spending balance looks stable this month.";
        summary="Total spending is "+f(exp)+(inc>0?", with spending at "+Math.round(Math.min(999,coverage*100))+"% of income.":".");
      }else if(aiMode===1){
        headline=ai.totals.deltaAmount>0?"Cash flow needs closer attention this month.":ai.totals.deltaAmount<0?"Money management looks easier than last month.":"Cash flow looks balanced this month.";
        summary="Total spending is "+f(exp)+(inc>0?", with spending at "+Math.round(Math.min(999,coverage*100))+"% of income.":".");
      }else{
        headline=ai.totals.deltaAmount>0?"A more careful pace may help this month.":ai.totals.deltaAmount<0?"You seem to be in control this month.":"The overall balance is holding steady.";
        summary="This month total spending reached "+f(exp)+(inc>0?" and used "+Math.round(Math.min(999,coverage*100))+"% of income.":".");
      }
    }
    var bullets=[];
    if(ai.topCategories[0])bullets.push(lang==="tr"?ai.topCategories[0].label+" bu ay toplam harcaman\u0131n %"+Math.round(ai.topCategories[0].sharePct)+" kadar\u0131n\u0131 olu\u015fturuyor.":ai.topCategories[0].label+" makes up "+Math.round(ai.topCategories[0].sharePct)+"% of this month's spending.");
    if(ai.notable.anomaly)bullets.push(lang==="tr"?ai.notable.anomaly.date+" tarihinde "+f(ai.notable.anomaly.amount)+" tutar\u0131nda dikkat isteyen bir harcama g\u00f6r\u00fcn\u00fcyor.":"There is a notable "+f(ai.notable.anomaly.amount)+" expense on "+ai.notable.anomaly.date+".");
    else if(ai.notable.topDay)bullets.push(lang==="tr"?ai.notable.topDay.date+" tarihinde "+f(ai.notable.topDay.amount)+" ile ay\u0131n en yo\u011fun harcama g\u00fcn\u00fc ya\u015fand\u0131.":"The heaviest spending day was "+ai.notable.topDay.date+" with "+f(ai.notable.topDay.amount)+".");
    if(ai.budget)bullets.push(lang==="tr"?ai.budget.category+" b\u00fct\u00e7esi \u015fu an %"+Math.round(ai.budget.ratio*100)+" seviyesinde.":ai.budget.category+" budget usage is at "+Math.round(ai.budget.ratio*100)+"%.");
    else if(ai.recurring.sharePct>=35)bullets.push(lang==="tr"?"Tekrarlayan harcamalar toplam giderin %"+Math.round(ai.recurring.sharePct)+" kadar\u0131n\u0131 olu\u015fturuyor.":"Recurring expenses account for "+Math.round(ai.recurring.sharePct)+"% of spending.");
    bullets=bullets.slice(0,3);
    var actions=[];
    if(ai.budget&&ai.budget.ratio>=0.85)actions.push(lang==="tr"?ai.budget.category+" limitini ay bitmeden bir kez daha kontrol et.":"Watch the "+ai.budget.category+" budget again before month-end.");
    if(ai.topCategories[0])actions.push(lang==="tr"?"Tasarruf i\u00e7in ilk bakman gereken yer "+ai.topCategories[0].label+" kategorisi olabilir.":"The first place to review for savings could be "+ai.topCategories[0].label+".");
    if(ai.recurring.sharePct>=35)actions.push(lang==="tr"?"Tekrarlayan \u00f6demeleri tek tek g\u00f6zden ge\u00e7irmek faydal\u0131 olabilir.":"It may help to review recurring payments one by one.");
    if(actions.length===0)actions.push(lang==="tr"?"Belirgin bir risk g\u00f6r\u00fcnm\u00fcyor; mevcut tempoyu koruman yeterli.":"There is no strong risk signal; keeping the same pace is enough.");
    return{headline:headline,summary:summary,bullets:bullets,actions:actions.slice(0,2),mode:aiMode,modeLabel:lang==="tr"?["Dengeli Yorum","Analitik Yorum","Aksiyon Oda\u011f\u0131"][aiMode]:["Balanced","Analytical","Action"] [aiMode]};
}
function eskiYillik(S,cats,now,mkk){
  function fc(id){return cats.find(function(c){return c.id===id})||{icon:"📦",label:id,color:"#78716c"}}
    var yr=now.getFullYear();var totalInc=0;var totalExp=0;var catMap={};
    for(var m=0;m<12;m++){
      var mk2=mkk(yr,m);
      var exps=S.expenses.filter(function(e){return e.date&&e.date.startsWith(mk2)});
      totalExp+=exps.reduce(function(s,e){return s+e.amount},0);
      exps.forEach(function(e){catMap[e.category]=(catMap[e.category]||0)+e.amount});
      var incE=(S.incomeEntries||[]).filter(function(e){return e.monthKey===mk2});
      totalInc+=incE.length>0?incE.reduce(function(s,e){return s+e.amount},0):((S.incomes&&S.incomes[mk2])||0);
    }
    var topCatId=null,topCatAmt=0;Object.keys(catMap).forEach(function(k){if(catMap[k]>topCatAmt){topCatAmt=catMap[k];topCatId=k}});
    var net=totalInc-totalExp;var rate=totalInc>0?Math.round((net/totalInc)*100):null;
    return{income:totalInc,expense:totalExp,net:net,rate:rate,topCat:topCatId?fc(topCatId):null};
}
if (typeof module !== "undefined") module.exports = { eskiTuret: eskiTuret, eskiAiTaslak: eskiAiTaslak, eskiYillik: eskiYillik };

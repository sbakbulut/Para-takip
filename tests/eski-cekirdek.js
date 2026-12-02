/**
 * eski-cekirdek.js — Rust/WASM'a tasinan fonksiyonlarin ESKI JavaScript uygulamalari (v12.8).
 * Yalniz test-cekirdek.js kullanir: ayni girdilerde WASM sonucu bununla karsilastirilir.
 * Uygulamada YUKLENMEZ. Bagimliliklar (ini, DC) cagiran tarafindan baglama verilir.
 */
var DRIVE_MAX={
  expenses:20000,incomeEntries:5000,debts:50,payments:2000,categories:200,
  templates:200,recurring:200,budgetProfiles:50,aiNotes:20,aiList:8,jevAnomalies:12,
  noteLen:200,labelLen:60,textLen:600,monthKeyLen:7,maxAmount:1e9
};
var JEV_SEVERITIES={high:1,warn:1,info:1};
var JEV_KINDS={cat_daily_spike:1,freq_spike:1,budget_projection:1,overspend_rate:1,mom_shift:1,amount_outlier:1,silent_recurring:1};
var JEV_PROB_EPS=1e-6;
var JEV_QUESTION_TYPES={choice:1,score:1,noul:1};
var JEV_STOP={"ve":1,"ile":1,"bir":1,"bu":1,"icin":1,"aldik":1,"aldim":1,"aldi":1,"alindi":1,
  "yaptim":1,"yaptik":1,"odeme":0,"gittim":1,"geldi":1,"olan":1,"daha":1,"cok":1,"az":1,
  "tl":1,"try":1,"lira":1,"tane":1,"adet":1,"kadar":1,"sonra":1,"yeni":1,"ilk":1,"bugun":1,
  "the":1,"for":1,"and":1,"with":1,"from":1};
function parseNum(input){
  if(typeof input==="number")return isFinite(input)?input:NaN;
  if(input===null||typeof input==="undefined")return NaN;
  var s=String(input).trim();
  if(!s)return NaN;
  s=s.replace(/[^\d.,-]/g,"");
  if(!s||s==="-"||s==="-."||s==="-,")return NaN;
  var lastComma=s.lastIndexOf(","),lastDot=s.lastIndexOf(".");
  if(lastComma>-1&&lastDot>-1){
    /* Ikisi de var: en sagdaki ondalik ayiricidir, digeri binlik */
    if(lastComma>lastDot)s=s.replace(/\./g,"").replace(",",".");
    else s=s.replace(/,/g,"");
  }else{
    var sep=lastComma>-1?",":(lastDot>-1?".":"");
    if(sep){
      var parts=s.split(sep);
      var intPart=parts[0].replace("-","");
      var lastGrp=parts[parts.length-1];
      var isThousands=(parts.length>1)&&(parts.length>2||(lastGrp.length===3&&intPart.length>0&&intPart!=="0"));
      if(isThousands)s=parts.join("");
      else if(parts.length===2)s=parts[0]+"."+parts[1];
    }
  }
  var v=parseFloat(s);
  return isNaN(v)?NaN:v;
}
function mkk(y,m){return y+"-"+String(m+1).padStart(2,"0")}
function dueDateForMonth(y,m,day){var maxDay=new Date(y,m+1,0).getDate();var due=Math.min(maxDay,Math.max(1,parseInt(day,10)||1));return y+"-"+String(m+1).padStart(2,"0")+"-"+String(due).padStart(2,"0")}
function dueDateForMonthKey(mk,day){var p=mk.split("-");return dueDateForMonth(+p[0],+p[1]-1,day)}
function prd(s){var p=s.split("-");return{y:+p[0],m:+p[1]-1,d:+p[2]}}
function sStr(v,max){
  if(v===null||typeof v==="undefined")return "";
  return String(v).slice(0,max);
}
function sText(v,max){
  return sStr(v,max).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/g,"");
}
function sIcon(v){
  return sText(v,8).replace(/[\r\n\t]/g,"").trim()||"📦";
}
function sId(v){
  return sStr(v,64).replace(/[^A-Za-z0-9_.:-]/g,"");
}
function sColor(v){
  var c=sStr(v,16).trim().toLowerCase();
  return /^#[0-9a-f]{6}$/.test(c)?c:null;
}
function sNum(v,min,max){
  var n=(typeof v==="number")?v:parseFloat(v);
  if(!isFinite(n)||isNaN(n))return null;
  return Math.max(min,Math.min(max,n));
}
function sDateStr(v){
  var d=sStr(v,32).trim().slice(0,10);
  if(!/^\d{4}-\d{2}-\d{2}$/.test(d))return null;
  var p=d.split("-"),y=+p[0],m=+p[1],day=+p[2];
  if(y<2000||y>2100||m<1||m>12||day<1||day>31)return null;
  return d;
}
function sMonthKey(v){
  var m=sStr(v,16).trim().slice(0,DRIVE_MAX.monthKeyLen);
  return /^\d{4}-(0[1-9]|1[0-2])$/.test(m)?m:null;
}
function sanitizeRemote(raw){
  if(!raw||typeof raw!=="object"||Array.isArray(raw))return null;
  var dropped=0,kept=0;
  var out=ini();

  /* --- Kategoriler (color/icon enjeksiyonuna karsi tek savunma hatti) --- */
  var cats=[],rawCats=Array.isArray(raw.categories)?raw.categories.slice(0,DRIVE_MAX.categories):[];
  for(var i=0;i<rawCats.length;i++){
    var rc=rawCats[i];
    if(!rc||typeof rc!=="object"){dropped++;continue}
    var cid=sStr(rc.id,40).replace(/[^A-Za-z0-9_]/g,"");
    var clabel=sText(rc.label,DRIVE_MAX.labelLen).trim();
    var ccolor=sColor(rc.color);
    if(!cid||!clabel||!ccolor){dropped++;continue}
    cats.push({id:cid,label:clabel,icon:sIcon(rc.icon),color:ccolor});kept++;
  }
  if(cats.length===0)cats=DC.map(function(c){return Object.assign({},c)});
  out.categories=cats;
  var catIds={};cats.forEach(function(c){catIds[c.id]=true});
  var fallbackCat=cats[0].id;
  function catOk(v){var id=sStr(v,40).replace(/[^A-Za-z0-9_]/g,"");return catIds[id]?id:fallbackCat}

  /* --- Harcamalar --- */
  var ex=[],rawEx=Array.isArray(raw.expenses)?raw.expenses.slice(0,DRIVE_MAX.expenses):[];
  for(var j=0;j<rawEx.length;j++){
    var re=rawEx[j];
    if(!re||typeof re!=="object"){dropped++;continue}
    var eAmt=sNum(re.amount,-DRIVE_MAX.maxAmount,DRIVE_MAX.maxAmount);
    var eDate=sDateStr(re.date);
    if(eAmt===null||!eDate){dropped++;continue}
    var item={id:sId(re.id)||("ex_"+j),amount:eAmt,category:catOk(re.category),note:sText(re.note,DRIVE_MAX.noteLen),date:eDate,time:sText(re.time,16)};
    if(re.recurringId)item.recurringId=sId(re.recurringId);
    if(re.autoRecurring)item.autoRecurring=true;
    ex.push(item);kept++;
  }
  out.expenses=ex;

  /* --- Gelir girişleri --- */
  var inc=[],rawInc=Array.isArray(raw.incomeEntries)?raw.incomeEntries.slice(0,DRIVE_MAX.incomeEntries):[];
  for(var k=0;k<rawInc.length;k++){
    var ri=rawInc[k];
    if(!ri||typeof ri!=="object"){dropped++;continue}
    var iAmt=sNum(ri.amount,0,DRIVE_MAX.maxAmount);
    var iMk=sMonthKey(ri.monthKey);
    if(iAmt===null||!iMk){dropped++;continue}
    inc.push({id:sId(ri.id)||("ie_"+k),monthKey:iMk,amount:iAmt,category:sText(ri.category,40),note:sText(ri.note,DRIVE_MAX.noteLen)});kept++;
  }
  out.incomeEntries=inc;

  /* --- Eski gelir haritasi (ay -> tutar) --- */
  var incMap={};
  if(raw.incomes&&typeof raw.incomes==="object"&&!Array.isArray(raw.incomes)){
    Object.keys(raw.incomes).slice(0,240).forEach(function(mk){
      var key=sMonthKey(mk),val=sNum(raw.incomes[mk],0,DRIVE_MAX.maxAmount);
      if(key&&val!==null)incMap[key]=val;else dropped++;
    });
  }
  out.incomes=incMap;

  /* --- Borçlar --- */
  var debts=[],rawDebts=Array.isArray(raw.debts)?raw.debts.slice(0,DRIVE_MAX.debts):[];
  for(var d=0;d<rawDebts.length;d++){
    var rd=rawDebts[d];
    if(!rd||typeof rd!=="object"){dropped++;continue}
    var dTotal=sNum(rd.total,0,DRIVE_MAX.maxAmount);
    var dPaid=sNum(rd.paid,0,DRIVE_MAX.maxAmount);
    if(dTotal===null||dPaid===null){dropped++;continue}
    var pays=[],rawPays=Array.isArray(rd.payments)?rd.payments.slice(0,DRIVE_MAX.payments):[];
    for(var q=0;q<rawPays.length;q++){
      var rp=rawPays[q];
      if(!rp||typeof rp!=="object"){dropped++;continue}
      var pAmt=sNum(rp.amount,0,DRIVE_MAX.maxAmount),pDate=sDateStr(rp.date);
      if(pAmt===null||!pDate){dropped++;continue}
      pays.push({id:sId(rp.id)||("p_"+q),amount:pAmt,date:pDate});
    }
    debts.push({id:sId(rd.id)||("d_"+d),label:sText(rd.label,DRIVE_MAX.labelLen).trim()||"Borç",icon:sIcon(rd.icon),total:dTotal,paid:dPaid,payments:pays});
    kept++;
  }
  out.debts=debts.length?debts:ini().debts;

  /* --- Butce limitleri (kategori id -> tutar) --- */
  var budgets={};
  if(raw.budgets&&typeof raw.budgets==="object"&&!Array.isArray(raw.budgets)){
    Object.keys(raw.budgets).slice(0,DRIVE_MAX.categories).forEach(function(bk){
      var catId=sStr(bk,40).replace(/[^A-Za-z0-9_]/g,"");
      var val=sNum(raw.budgets[bk],0,DRIVE_MAX.maxAmount);
      if(catId&&catIds[catId]&&val!==null&&val>0)budgets[catId]=val;else dropped++;
    });
  }
  out.budgets=budgets;

  /* --- Hizli sablonlar --- */
  var tpls=[],rawTpls=Array.isArray(raw.templates)?raw.templates.slice(0,DRIVE_MAX.templates):[];
  for(var z=0;z<rawTpls.length;z++){
    var rt=rawTpls[z];
    if(!rt||typeof rt!=="object"){dropped++;continue}
    var tAmt=sNum(rt.amount,0,DRIVE_MAX.maxAmount);
    if(tAmt===null){dropped++;continue}
    tpls.push({id:sId(rt.id)||("tp_"+z),category:catOk(rt.category),amount:tAmt,note:sText(rt.note,DRIVE_MAX.noteLen),label:sText(rt.label,DRIVE_MAX.labelLen)});
    kept++;
  }
  out.templates=tpls;

  /* --- Tekrarlayan harcamalar --- */
  var recs=[],rawRecs=Array.isArray(raw.recurring)?raw.recurring.slice(0,DRIVE_MAX.recurring):[];
  for(var w=0;w<rawRecs.length;w++){
    var rr=rawRecs[w];
    if(!rr||typeof rr!=="object"){dropped++;continue}
    var rAmt=sNum(rr.amount,0,DRIVE_MAX.maxAmount);
    var rDay=sNum(rr.dayOfMonth,1,31);
    if(rAmt===null||rDay===null){dropped++;continue}
    var paidMonths=[];
    if(Array.isArray(rr.paidMonths)){
      rr.paidMonths.slice(0,240).forEach(function(pm){var p=sMonthKey(pm);if(p)paidMonths.push(p)});
    }
    recs.push({id:sId(rr.id)||("r_"+w),label:sText(rr.label,DRIVE_MAX.labelLen).trim()||"Ödeme",category:catOk(rr.category),amount:rAmt,dayOfMonth:Math.round(rDay),paidMonths:paidMonths});
    kept++;
  }
  out.recurring=recs;

  /* --- Tasarruf hedefi --- */
  var goal=sNum((raw.savings||{}).goal,0,DRIVE_MAX.maxAmount);
  out.savings={goal:(goal===null?0:goal),label:sText((raw.savings||{}).label,DRIVE_MAX.labelLen).trim()||"Tasarruf Hedefi"};

  /* --- Butce profilleri --- */
  var profs=[],rawProfs=Array.isArray(raw.budgetProfiles)?raw.budgetProfiles.slice(0,DRIVE_MAX.budgetProfiles):[];
  for(var v=0;v<rawProfs.length;v++){
    var rpr=rawProfs[v];
    if(!rpr||typeof rpr!=="object"){dropped++;continue}
    var pName=sText(rpr.name,DRIVE_MAX.labelLen).trim();
    if(!pName){dropped++;continue}
    var pBud={};
    if(rpr.budgets&&typeof rpr.budgets==="object"&&!Array.isArray(rpr.budgets)){
      Object.keys(rpr.budgets).slice(0,DRIVE_MAX.categories).forEach(function(bk){
        var cid2=sStr(bk,40).replace(/[^A-Za-z0-9_]/g,"");
        var val2=sNum(rpr.budgets[bk],0,DRIVE_MAX.maxAmount);
        if(cid2&&val2!==null) pBud[cid2]=val2; else dropped++;
      });
    }
    profs.push({id:sId(rpr.id)||("bp_"+v),name:pName,budgets:pBud});
    kept++;
  }
  out.budgetProfiles=profs;

  /* --- AI notlari (metin sinirlari) --- */
  var notes={};
  if(raw.aiNotes&&typeof raw.aiNotes==="object"&&!Array.isArray(raw.aiNotes)){
    Object.keys(raw.aiNotes).slice(0,240).forEach(function(nk){
      var mk=sMonthKey(nk);
      if(!mk||!Array.isArray(raw.aiNotes[nk])){dropped++;return}
      var list=[];
      raw.aiNotes[nk].slice(0,DRIVE_MAX.aiNotes).forEach(function(rn,idx){
        if(!rn||typeof rn!=="object"){dropped++;return}
        var bullets=[],actions=[];
        if(Array.isArray(rn.bullets))rn.bullets.slice(0,DRIVE_MAX.aiList).forEach(function(b){bullets.push(sText(b,DRIVE_MAX.textLen))});
        if(Array.isArray(rn.actions))rn.actions.slice(0,DRIVE_MAX.aiList).forEach(function(ac){actions.push(sText(ac,DRIVE_MAX.textLen))});
        var ts=sNum(rn.ts,0,4102444800000);
        list.push({id:sId(rn.id)||("ai_"+idx),ts:(ts===null?Date.now():ts),mode:sText(rn.mode,40),headline:sText(rn.headline,DRIVE_MAX.textLen),summary:sText(rn.summary,DRIVE_MAX.textLen),bullets:bullets,actions:actions});
      });
      notes[mk]=list;
    });
  }
  out.aiNotes=notes;

  /* --- Jev anomali kayitlari (tipli, beyaz liste) --- */
  var jAn=[];
  if(Array.isArray(raw.jevAnomalies)){
    raw.jevAnomalies.slice(0,DRIVE_MAX.jevAnomalies).forEach(function(ra,ix){
      if(!ra||typeof ra!=="object"){dropped++;return}
      var kind=String(ra.kind||"");
      var sev=String(ra.severity||"");
      if(!JEV_KINDS[kind]||!JEV_SEVERITIES[sev]){dropped++;return}
      var data={};
      if(ra.data&&typeof ra.data==="object"&&!Array.isArray(ra.data)){
        Object.keys(ra.data).slice(0,12).forEach(function(dk){
          var dv=ra.data[dk];
          var kk=String(dk).slice(0,32);
          if(typeof dv==="number"){if(isFinite(dv))data[kk]=dv;return}
          if(typeof dv==="string"){data[kk]=sText(dv,120);return}
          if(typeof dv==="boolean"){data[kk]=dv}
        });
      }
      var score=sNum(ra.score,0,1e6);
      var pv=sNum(ra.pValue,0,1);
      var ts=sNum(ra.ts,0,4102444800000);
      jAn.push({
        id:sId(ra.id)||(kind+"|"+ix),
        kind:kind,
        severity:sev,
        categoryId:catOk(ra.categoryId),
        score:(score===null?0:score),
        pValue:(pv===null?0:pv),
        data:data,
        ts:(ts===null?Date.now():ts)
      });
      kept++;
    });
  }
  out.jevAnomalies=jAn;
  var jSeen=[];
  if(raw.jevMeta&&typeof raw.jevMeta==="object"&&Array.isArray(raw.jevMeta.seen)){
    raw.jevMeta.seen.slice(0,DRIVE_MAX.jevAnomalies).forEach(function(sv){
      var s=sId(sv);
      if(s)jSeen.push(s);
    });
  }
  var jScan=(raw.jevMeta&&sNum(raw.jevMeta.scanTs,0,4102444800000))||0;
  out.jevMeta={scanTs:jScan,seen:jSeen};

  return {state:out,dropped:dropped,kept:kept};
}
function remoteSuspicious(remote,local){
  var lE=((local&&local.expenses)||[]).length,rE=((remote&&remote.expenses)||[]).length;
  if(lE>0&&rE===0)return "empty_remote";
  var lSum=((local&&local.expenses)||[]).reduce(function(s,e){return s+(+e.amount||0)},0);
  var rSum=((remote&&remote.expenses)||[]).reduce(function(s,e){return s+(+e.amount||0)},0);
  if(lSum>0&&rSum<lSum*0.1)return "tiny_remote";
  return "";
}
function stateRecordCount(state){
  if(!state||typeof state!=="object")return 0;
  var n=0;
  n+=((state.expenses||[]).length);
  n+=((state.incomeEntries||[]).length);
  n+=(Object.keys(state.incomes||{}).length);
  n+=((state.templates||[]).length);
  n+=((state.recurring||[]).length);
  n+=((state.budgetProfiles||[]).length);
  n+=(Object.keys(state.budgets||{}).length);
  n+=((state.debts||[]).filter(function(d){return (+d.total||0)>0||(+d.paid||0)>0||((d.payments||[]).length>0)}).length);
  if(state.savings&&(+state.savings.goal||0)>0)n+=1;
  return n;
}
function drivePushBlocked(state,force){
  if(force)return null;
  if(stateRecordCount(state)===0)return "empty_local";
  return null;
}
function jevErr(x){
  var s=(x<0)?-1:1;
  x=Math.abs(x);
  var t=1/(1+0.3275911*x);
  var y=1-((((1.061405429*t-1.453152027)*t+1.421413741)*t-0.284496736)*t+0.254829592)*t*Math.exp(-x*x);
  return s*y;
}
function jevNormCdf(z){return 0.5*(1+jevErr(z/Math.SQRT2))}
function jevNormSf(z){return 1-jevNormCdf(z)}
function jevSum(a){var s=0;for(var i=0;i<a.length;i++)s+=a[i];return s}
function jevMean(a){return a.length?jevSum(a)/a.length:0}
function jevVariance(a,m){
  if(a.length<2)return 0;
  m=(typeof m==="number")?m:jevMean(a);
  var s=0;
  for(var i=0;i<a.length;i++){var d=a[i]-m;s+=d*d}
  return s/(a.length-1);
}
function jevStd(a){return Math.sqrt(jevVariance(a))}
function jevMedian(a){
  if(!a.length)return 0;
  var b=a.slice().sort(function(x,y){return x-y});
  var mid=Math.floor(b.length/2);
  return b.length%2?b[mid]:(b[mid-1]+b[mid])/2;
}
function jevMad(a){
  if(!a.length)return 0;
  var m=jevMedian(a),dev=[];
  for(var i=0;i<a.length;i++)dev.push(Math.abs(a[i]-m));
  return jevMedian(dev);
}
function jevModifiedZ(values,x){
  if(!values||values.length<4)return 0;
  var m=jevMedian(values),mad=jevMad(values);
  if(mad>1e-9)return 0.6745*(x-m)/mad;
  var sum=0;
  for(var i=0;i<values.length;i++)sum+=Math.abs(values[i]-m);
  var meanAD=sum/values.length;
  if(meanAD>1e-9)return (x-m)/(1.253*meanAD);
  return 0;
}
function jevLogFact(n){
  var s=0;
  for(var i=2;i<=n;i++)s+=Math.log(i);
  return s;
}
function jevPoissonTailGe(k,lambda){
  if(!(lambda>0))return (k<=0)?1:0;
  k=Math.max(0,Math.round(k));
  if(k<=0)return 1;
  if(lambda>60){
    var z=(k-0.5-lambda)/Math.sqrt(lambda);           /* sureklilik duzeltmesi */
    return Math.max(0,Math.min(1,jevNormSf(z)));
  }
  var cum=0,lf=0;
  for(var i=0;i<k;i++){
    if(i>0)lf+=Math.log(i);
    cum+=Math.exp(i*Math.log(lambda)-lambda-lf);
  }
  return Math.max(0,Math.min(1,1-cum));
}
function jevWilsonUpper(k,n,z){
  if(n<=0)return 1;
  z=(typeof z==="number")?z:1.645;                    /* %95 tek yonlu */
  var p=k/n,z2=z*z;
  return (p+z2/(2*n)+z*Math.sqrt(p*(1-p)/n+z2/(4*n*n)))/(1+z2/n);
}
function jevWelch(a,b){
  var na=a.length,nb=b.length;
  if(na<2||nb<2)return null;
  var ma=jevMean(a),mb=jevMean(b);
  var va=jevVariance(a,ma),vb=jevVariance(b,mb);
  var se=Math.sqrt(va/na+vb/nb);
  if(!(se>1e-9))return null;
  var t=(ma-mb)/se;
  var num=Math.pow(va/na+vb/nb,2);
  var den=(Math.pow(va/na,2)/(na-1))+(Math.pow(vb/nb,2)/(nb-1));
  if(!(den>0))return null;
  var df=num/den;
  if(!isFinite(df)||df<=0)return null;
  return {t:t,df:df,p:Math.max(0,Math.min(1,2*jevNormSf(Math.abs(t)))),meanA:ma,meanB:mb};
}
function jevClamp01(v){
  if(v===null||typeof v==="undefined"||v==="")return null;
  var n=(typeof v==="number")?v:parseFloat(v);
  if(!isFinite(n))return null;
  return Math.max(0,Math.min(1,n));
}
function jevProb01(v){
  if(v===null||typeof v==="undefined"||v==="")return null;
  var n=(typeof v==="number")?v:parseFloat(v);
  if(!isFinite(n))return null;
  if(n<-JEV_PROB_EPS||n>1+JEV_PROB_EPS)return null;
  return Math.max(0,Math.min(1,n));
}
function jevSoftmax(logits){
  var res={probabilities:{},best:"",top:0,second:0,confidence:0,abstain:true};
  var keys=Object.keys(logits||{});
  if(keys.length===0)return res;
  var finite=keys.filter(function(k){return typeof logits[k]==="number"&&isFinite(logits[k])});
  if(finite.length===0)return res;
  var max=-Infinity;
  finite.forEach(function(k){if(logits[k]>max)max=logits[k]});
  var sum=0,exps={};
  finite.forEach(function(k){var e=Math.exp(logits[k]-max);exps[k]=e;sum+=e});
  keys.forEach(function(k){res.probabilities[k]=(typeof exps[k]==="number")?(exps[k]/sum):0});
  keys.forEach(function(k){
    var p=res.probabilities[k];
    if(p>res.top){res.second=res.top;res.top=p;res.best=k}
    else if(p>res.second){res.second=p}
  });
  res.confidence=Math.max(0,Math.min(1,res.top-0.5*res.second));
  res.abstain=false;
  return res;
}
function jevLocalAnswer(q,raw){
  if(!q||!JEV_QUESTION_TYPES[q.type])return null;
  var isAbstain=(raw===null||typeof raw==="undefined");

  if(q.type==="noul"){
    var p=isAbstain?null:jevClamp01((typeof raw==="number")?raw:raw.p);
    if(p===null)return {type:"noul",noul:0.5,confidence:0,valid:true,abstain:true};
    var c=(!isAbstain&&raw&&typeof raw.confidence==="number")?raw.confidence:0;
    return {type:"noul",noul:p,confidence:c,valid:true,abstain:false};
  }

  if(q.type==="choice"){
    var opts=Object.keys(q.criteria||{});
    if(opts.length===0)return null;
    var logits={};
    opts.forEach(function(o){
      var v=(!isAbstain&&raw&&raw.logits&&typeof raw.logits[o]==="number")?raw.logits[o]:null;
      logits[o]=v;
    });
    var sm=jevSoftmax(logits);
    if(sm.abstain){
      var u={};
      opts.forEach(function(o){u[o]=1/opts.length});
      return {type:"choice",choice:opts[0],confidence:0,probabilities:u,valid:true,abstain:true};
    }
    return {type:"choice",choice:sm.best,confidence:sm.confidence,probabilities:sm.probabilities,valid:true,abstain:false};
  }

  /* score */
  var levels=Array.isArray(q.criteria)?q.criteria:[];
  if(levels.length===0)return null;
  var legend={};
  levels.forEach(function(lv,i){legend[String(i)]=String(lv)});
  var logits2={};
  levels.forEach(function(_lv,i){
    var v=(!isAbstain&&raw&&raw.logits&&typeof raw.logits[String(i)]==="number")?raw.logits[String(i)]:null;
    logits2[String(i)]=v;
  });
  var sm2=jevSoftmax(logits2);
  if(sm2.abstain){
    var u2={};
    levels.forEach(function(_lv,i){u2[String(i)]=1/levels.length});
    return {type:"score",score:Math.floor((levels.length-1)/2),confidence:0,legend:legend,probabilities:u2,valid:true,abstain:true};
  }
  return {type:"score",score:parseInt(sm2.best,10)||0,confidence:sm2.confidence,legend:legend,probabilities:sm2.probabilities,valid:true,abstain:false};
}
function jevNorm(s){
  var t=String(s===null||typeof s==="undefined"?"":s);
  try{if(t.normalize)t=t.normalize("NFD").replace(/[\u0300-\u036f]/g,"")}catch(e){}
  try{t=t.toLocaleLowerCase("tr-TR")}catch(e){t=t.toLowerCase()}
  return t.replace(/ı/g,"i").replace(/İ/g,"i").replace(/ş/g,"s").replace(/ğ/g,"g")
          .replace(/ü/g,"u").replace(/ö/g,"o").replace(/ç/g,"c")
          .replace(/[^a-z0-9]+/g," ").replace(/^ +| +$/g,"");
}
function jevTokens(s){
  var norm=jevNorm(s);
  if(!norm)return [];
  return norm.split(" ").filter(function(t){return t.length>=3&&!JEV_STOP[t]});
}

/**
 * eski-jev-mantik.js — Rust/WASM'a tasinan Jev MANTIK katmaninin ESKI JavaScript kodu (v12.9),
 * index.html'den AYNEN kopyalanmistir (tek istisna: v13.1 onem sirasi duzeltmesi, bkz. jevScanAnomalies). Yalniz test-cekirdek.js kullanir; uygulamada YUKLENMEZ.
 * Bagimliliklar (parseNum, prd, jevNorm, jevTokens, jevProb01, jevClamp01, jevSoftmax,
 * jevLocalAnswer, istatistik) eski-cekirdek.js ile ayni baglamdan gelir.
 */
var JEV_CONFIG={reviewThreshold:0.55,maxAnomalies:12};
/* Test baglantisi: yerlesik skorlayiciyi adla cagirir (Rust "jevScorer" karsiligi). */
function jevScorer(name,state){return JEV_SCORERS[name](state)}

function jevNormalizeAnswers(raw,asked){
  var out={},invalid=[];
  var answers=(raw&&typeof raw==="object"&&raw.answers&&typeof raw.answers==="object")?raw.answers:{};
  Object.keys(asked||{}).forEach(function(k){
    var q=asked[k]||{},a=answers[k];
    if(!a||typeof a!=="object"){invalid.push({q:k,reason:"missing"});return}
    var type=String(a.type||q.type||"");
    if(!JEV_QUESTION_TYPES[type]){invalid.push({q:k,reason:"unknown_type"});return}

    if(type==="choice"){
      var opts=Object.keys(q.criteria||{});
      var pick=String(a.choice||"");
      if(opts.length===0||opts.indexOf(pick)===-1){invalid.push({q:k,reason:"choice_out_of_set"});return}
      var probs={},bad=false,sum=0;
      opts.forEach(function(o){
        var p=jevProb01((a.probabilities||{})[o]);
        if(p===null){bad=true;return}
        probs[o]=p;sum+=p;
      });
      if(bad){invalid.push({q:k,reason:"bad_probabilities"});return}
      if(sum<=0){invalid.push({q:k,reason:"zero_probabilities"});return}
      if(Math.abs(sum-1)>0.02)opts.forEach(function(o){probs[o]=probs[o]/sum});
      var conf=jevClamp01(a.confidence);
      out[k]={type:"choice",choice:pick,confidence:(conf===null?probs[pick]:conf),probabilities:probs,valid:true,abstain:false};
      return;
    }

    if(type==="score"){
      var levels=Array.isArray(q.criteria)?q.criteria:[];
      if(levels.length===0){invalid.push({q:k,reason:"no_levels"});return}
      var sc=(typeof a.score==="number")?a.score:parseFloat(a.score);
      if(!isFinite(sc)||sc<0||sc>levels.length-1){invalid.push({q:k,reason:"score_out_of_range"});return}
      var probs2={},legend={},sum2=0,bad2=false;
      levels.forEach(function(lv,i){
        var p=jevProb01((a.probabilities||{})[String(i)]);
        if(p===null){bad2=true;return}
        probs2[String(i)]=p;sum2+=p;legend[String(i)]=String(lv);
      });
      if(bad2){invalid.push({q:k,reason:"bad_probabilities"});return}
      if(sum2>0&&Math.abs(sum2-1)>0.02)levels.forEach(function(_lv,i){probs2[String(i)]=probs2[String(i)]/sum2});
      var conf2=jevClamp01(a.confidence);
      out[k]={type:"score",score:Math.round(sc),confidence:(conf2===null?0:conf2),legend:legend,probabilities:probs2,valid:true,abstain:false};
      return;
    }

    /* noul: "evet" olasiligi (confidence opsiyoneldir) */
    var p2=jevProb01(a.noul);
    if(p2===null){invalid.push({q:k,reason:"bad_noul"});return}
    out[k]={type:"noul",noul:p2,confidence:jevClamp01(a.confidence),valid:true,abstain:false};
  });
  return {answers:out,invalid:invalid};
}

/* --- Sonuc zarfi: her cikis ayni sekilde, her zaman tipli --- */
function jevResult(engine,answers,invalid,extra){
  var r={
    ok:(invalid||[]).length===0,
    engine:engine,
    answers:answers||{},
    invalid:invalid||[],
    error:null,
    model:null,
    usage:null,
    latencyMs:0,
    generatedAt:Date.now()
  };
  if(extra)Object.keys(extra).forEach(function(k){r[k]=extra[k]});
  return r;
}
function jevFail(engine,code,message,extra){
  var r=jevResult(engine,{},[{q:"*",reason:code}],extra);
  r.ok=false;
  r.error={code:code,message:String(message||"").slice(0,240)};
  return r;
}

/* --- Guvenli ayristirma: "JSON parse hatasi" riskini kaldirir ---
   Bos/kirpik/```json sarmali/metin ici JSON -> nesne ya da null.
   Asla throw etmez, asla ham metin dondurmez. */
function jevParseLoose(text){
  if(text&&typeof text==="object")return text;
  var s=String(text===null||typeof text==="undefined"?"":text);
  if(!s)return null;
  s=s.replace(/^\uFEFF/,"").trim();
  s=s.replace(/^```(?:json)?/i,"").replace(/```$/,"").trim();
  if(s.charAt(0)!=="{"){
    var i=s.indexOf("{"),j=s.lastIndexOf("}");
    if(i>-1&&j>i)s=s.slice(i,j+1);
  }
  try{return JSON.parse(s)}catch(e){return null}
}
var JEV_SCORERS={};
function jevRegisterScorer(name,fn){JEV_SCORERS[name]=fn}
/* Yerel yanitlar: senkron, ag yok, ~0 ms. */
function jevAskLocal(state,questions,plan,lang){
  var out={},invalid=[];
  Object.keys(questions||{}).forEach(function(k){
    var q=questions[k];
    if(!q||!JEV_QUESTION_TYPES[q.type]){invalid.push({q:k,reason:"bad_question"});return}
    var name=plan?plan[k]:null;
    var fn=name?JEV_SCORERS[name]:null;
    var raw=null;
    if(typeof fn==="function"){
      try{raw=fn(state,q,lang||"tr")}catch(e){raw=null}
    }
    var a=jevLocalAnswer(q,raw);
    if(!a){invalid.push({q:k,reason:"no_local_answer"});return}
    if(a.abstain)invalid.push({q:k,reason:"abstain"});
    out[k]=a;
  });
  return jevResult("local",out,invalid,{latencyMs:0,model:"local-system-one"});
}
/* Kategori anahtar sozlugu: "*" isaretli olanlar marka/guclu sinyaldir.
   Anahtarlar varsayilan kategori id'leriyle aynidir; kullanici kendi
   kategorisini eklerse eslesme kategori etiketi uzerinden de yapilir. */
var JEV_LEX={
  market:"*migros *a101 *bim *sok *carrefour *sokmarket *metro *macrocenter *getir market supermarket manav kasap sebze meyve ekmek sut yumurta peynir zeytin makarna pirinc yag deterjan temizlik kagit havlu bakliyat kola cips biskuvi kahvaltilik konserve dondurulmus salca un seker cay kahve",
  yemek:"*yemeksepeti *mcdonalds *burger *starbucks *dominos *pizza *kfc lokanta restoran kafe kahve cay corba doner kebap pide lahmacun tost simit borek tatl tatli pastane buf agiz yemek ogle aksam yemegi",
  ulasim:"*istanbulkart *ankarakart *shell *opet *petrol *bp *total benzin motorin mazot yakit otobus metro metrobus tramvay taksi uber bitaksi dolmus bilet otopark kopru otoyol hgs ogs servis ucus ucak tren",
  fatura:"*elektrik *dogalgaz *dogal *su *internet *turkcell *vodafone *turk *telekom fatura abonelik sayac endeks dogalgaz kwh kw elektrik su dogal gaz telefon fatura odeme aidat",
  kira:"*kira kiraya ev kiralik apart daire konut mulk emlak aidat site yonetim",
  abonelik:"*netflix *spotify *youtube *exxen *blutv *disney *amazon *apple *icloud *google *microsoft abonelik subscription uyelik aylik paket premium dergi gazete platform",
  saglik:"*eczane *hastane *klinik *optik *medikal eczane ilac recete doktor muayene dis saglik tahlil laboratuvar vitamin takviye maske termometre fizyoterapi psikolog",
  giyim:"*trendyol *hepsiburada *zara *lcw *koton *mavi *adidas *nike *boyner *defacto tisort gomlek pantolon ayakkabi ceket mont kazak corap camasir elbise etek kaban bot kiyafet giyim",
  eglence:"*sinema *cinemaximum *biletix *biletinial *steam *playstation *xbox *nintendo sinema konser tiyatro festival oyun oyunu playstation kutu oyunu muzik album bar alkol bira sarap raki gezi tatil muze lunapark eglence",
  krediodeme:"*kredi *bank *ziraat *garanti *isbank *akbank *yapikredi *vakif *halk *qnb *teb taksit kredi karti ekstre borclanma faiz anapara odeme aidat",
  nakitavans:"*avans *nakit nakit avans cekim atm limit komisyon gecikme",
  diger:"diger cesitli muhtelif belirsiz extra ekstra"
};

/* Sozluk indeksi: bir kez ayristirilir (her cagride split maliyeti olmasin) */
var _jevLexIndex=null;
function jevLexIndex(){if(_jevLexIndex)return _jevLexIndex;_jevLexIndex=(function(){
  var idx={};
  Object.keys(JEV_LEX).forEach(function(cat){
    var list=[];
    String(JEV_LEX[cat]).split(" ").forEach(function(p){
      if(!p)return;
      var strong=(p.charAt(0)==="*");
      var kw=jevNorm(strong?p.slice(1):p);
      if(kw)list.push({kw:kw,w:strong?1.8:1.0});
    });
    idx[cat]=list;
  });
  return idx;
})();return _jevLexIndex}

/* Serbest metinden tutar ve not cikarma — MODEL DEGIL, SAF KOD.
   "Trendyol'dan kulaklik aldik, 1200 TL" -> {amount:1200, note:"Trendyol'dan kulaklik"}
   Turkce biçimler: "1.200,50 TL", "1200tl", "₺1.200", "1200 lira". */
var JEV_CUR_RE=/(?:tl|try|lira|₺)/i;
function s_textSafe(v){return (v===null||typeof v==="undefined")?"":String(v)}
function jevExtractAmount(text){
  var s=s_textSafe(text);
  var re=/\d[\d.,]*/g,m,best=null,last=null;
  while((m=re.exec(s))!==null){
    var raw=m[0].replace(/[.,]+$/,"");
    if(!raw)continue;
    var v=parseNum(raw);
    if(!isFinite(v)||v<=0)continue;
    var after=s.slice(re.lastIndex,re.lastIndex+12);
    var before=s.slice(Math.max(0,m.index-2),m.index);
    /* yil / adet / tarih gibi sayilari ele */
    if(/^\s*(adet|tane|kisi|gun|ay)\b/i.test(after))continue;
    if(/^\d{1,2}[./]\d{1,2}[./]\d{2,4}/.test(raw))continue;
    var cur=(JEV_CUR_RE.test(after)||JEV_CUR_RE.test(before));
    var cand={value:v,index:m.index,raw:raw,currency:cur};
    last=cand;
    if(cur){best=cand;break}
  }
  return (best||last)||null;
}
/* Tutar ve para birimi kelimelerini nottan temizle */
function jevCleanNote(text,amountInfo){
  var s=String(s_textSafe(text));
  if(amountInfo){
    var i=s.indexOf(amountInfo.raw);
    if(i>-1)s=s.slice(0,i)+" "+s.slice(i+amountInfo.raw.length);
  }
  s=s.replace(/(?:^|\s)[₺]?\s*(?:tl|try|lira)\b/gi," ");
  s=s.replace(/\s*[₺]\s*/g," ");
  s=s.replace(/\b(?:fiyat[ıi]?|tutar[ıi]?|toplam)\b/gi," ");
  s=s.replace(/^[\s,;:\-–—.]+|[\s,;:\-–—.]+$/g,"");
  s=s.replace(/\s{2,}/g," ");
  s=s.replace(/^[,;:\-–—]\s*/,"");
  return s.slice(0,200).trim();
}

/* ============================================================
   MODUL 2 — AKILLI VE HIZLI ISLEM KATEGORIZASYONU
   Giris : serbest metin ("Trendyol'dan kulaklik aldik, 1200 TL")
   Cikis : TIPLI {category, confidence, requiresManualReview, amount, note}
   Yaklasim: log-oncelik (kisisel gecmis) + log-olabilirlik (sozluk,
   ek toleransli onek eslesmesi). JSON ayristirma YOK; cikti hep nesne.
/* Kullanicinin kendi gecmisinden kategori onceligi + token->kategori ipucu */
function jevHistoryStats(expenses,cats){
  var cut=Date.now()-90*24*60*60*1000,share={},pairs={},tot=0;
  (cats||[]).forEach(function(c){share[c.id]=0});
  (expenses||[]).forEach(function(e){
    if(!e||!e.category||share[e.category]===undefined)return;
    var ts=Date.parse(e.date||"");
    if(!isNaN(ts)&&ts<cut)return;
    share[e.category]+=(+e.amount||0);tot+=(+e.amount||0);
    jevTokens(e.note||"").forEach(function(tk){
      if(!pairs[tk])pairs[tk]={};
      pairs[tk][e.category]=(pairs[tk][e.category]||0)+1;
    });
  });
  var prior={};
  (cats||[]).forEach(function(c){prior[c.id]=tot>0?(share[c.id]/tot):(1/Math.max(1,cats.length))});
  return {prior:prior,pairs:pairs,share:share,total:tot};
}

/* Kategori logitleri: log(oncelik) + sozluk kaniti + gecmis kaniti
   Oncelik kutlesi 0.85 / 0.15 bolunur: %15 "harcama degil" secenegine
   ayrilir. Boylece hicbir kanit yokken model "belirsiz" der, rastgele
   bir kategori secmez. */
var JEV_PRIOR_MASS=0.85;
function jevCategoryLogits(state){
  var cats=state.cats||[],tokens=state.tokens||[],hist=state.hist||{prior:{},pairs:{}};
  var logits={},anyEvidence=false;
  cats.forEach(function(c){
    var pr=(hist.prior&&typeof hist.prior[c.id]==="number")?hist.prior[c.id]:(1/Math.max(1,cats.length));
    var score=Math.log(Math.max(pr*JEV_PRIOR_MASS,0.002));
    var evidence=0;
    var list=jevLexIndex()[c.id];
    if(list&&tokens.length){
      for(var i=0;i<tokens.length;i++){
        var tk=tokens[i];
        for(var j=0;j<list.length;j++){
          var kw=list[j].kw,w=list[j].w;
          if(tk===kw)evidence+=2.2*w;
          else if(kw.length>=4&&tk.indexOf(kw)===0)evidence+=1.8*w;   /* marketten ~ market */
          else if(tk.length>=4&&kw.indexOf(tk)===0)evidence+=1.4*w;   /* market ~ markette  */
        }
      }
    }
    var lbl=jevNorm(c.label||"");
    if(lbl){
      tokens.forEach(function(t){
        if(t===lbl)evidence+=2.6;
        else if(lbl.length>=4&&t.indexOf(lbl)===0)evidence+=1.6;
      });
    }
    if(hist.pairs&&tokens.length){
      var best=0;
      tokens.forEach(function(t){
        var p=hist.pairs[t];
        if(p&&p[c.id])best=Math.max(best,Math.min(3,p[c.id]));
      });
      evidence+=1.2*best;
    }
    if(evidence>0)anyEvidence=true;
    logits[c.id]=score+evidence;
  });
  /* "harcama degil" tabani; hic kanit yoksa acikca one gecer */
  logits.__none__=Math.log(0.15)+(anyEvidence?0:2.0);
  return logits;
}

jevRegisterScorer("catPick",function(state){return {logits:jevCategoryLogits(state)}});
jevRegisterScorer("catReview",function(state){
  /* Birden fazla kategori one cikiyorsa ya da hic kanit yoksa "review" olasiligi artar */
  var lg=jevCategoryLogits(state);
  var keys=Object.keys(lg).filter(function(k){return k!=="__none__"});
  keys.sort(function(a,b){return lg[b]-lg[a]});
  var top=lg[keys[0]],second=(keys.length>1?lg[keys[1]]:top);
  var p=1/(1+Math.exp((top-second)-0.9));
  if(top<=Math.log(0.13))p=Math.max(p,0.8);
  return {p:Math.round(p*1000)/1000};
});

function jevCategoryQuestions(cats,lang){
  var tr=(lang==="tr");
  var criteria={};
  (cats||[]).forEach(function(c){criteria[c.id]=(c.icon?c.icon+" ":"")+c.label});
  criteria.__none__=tr?"Harcama degil / alakasiz metin":"Not an expense / unrelated text";
  return {
    category:{
      type:"choice",
      instructions:{
        question:tr?"Bu metin hangi harcama kategorisine ait?":"Which spending category does this text belong to?",
        focus:tr?"Isletme/urun adlarina ve harcama turune bak; tutar ve tarih kategoriyi belirlemez.":"Look at merchant/product names and the type of spending; amounts and dates do not decide the category."
      },
      criteria:criteria
    },
    needs_review:{
      type:"noul",
      instructions:tr?"Metin birden fazla kategoriye uyuyor ya da kategori belirsiz":"The text fits several categories or the category is ambiguous"
    }
  };
}
var JEV_LOCAL_PLAN_CAT={category:"catPick",needs_review:"catReview"};

/* TIPLI SONUC birlestirici: model yargisi + kod gercekleri.
   {ok, category, confidence, requiresManualReview, amount, note, alternatives, engine} */
function jevCategorizeCompose(text,cats,res,lang,amountInfo){
  var tr=(lang==="tr");
  var out={
    ok:true,
    text:s_textSafe(text),
    category:null,
    confidence:0,
    requiresManualReview:true,
    amount:(amountInfo?amountInfo.value:null),
    amountRaw:(amountInfo?amountInfo.raw:null),
    note:jevCleanNote(text,amountInfo),
    alternatives:[],
    engine:(res?res.engine:"local"),
    latencyMs:(res?res.latencyMs:0),
    error:null
  };
  var pick=(res&&res.answers)?res.answers.category:null;
  if(!pick||pick.abstain||pick.confidence<=0){
    /* Cekirdek/model karar veremedi: uydurmak yerine kullaniciya sor */
    out.error=tr?"Kategori icin guvenilir karar yok; sen sec.":"No confident category decision; please choose.";
    return out;
  }
  var probs=pick.probabilities||{};
  var ranked=Object.keys(probs).map(function(k){return{k:k,p:probs[k]}}).sort(function(a,b){return b.p-a.p});
  out.alternatives=ranked.slice(0,3).map(function(r){
    return {category:(r.k==="__none__"?null:r.k),probability:Math.round(r.p*1000)/1000};
  });
  var review=(res&&res.answers)?res.answers.needs_review:null;
  var reviewP=(review&&!review.abstain)?review.noul:0.5;

  if(pick.choice==="__none__"){
    out.confidence=pick.confidence;
    out.error=tr?"Metin bir harcama gibi gorunmuyor.":"This text does not look like an expense.";
    return out;
  }
  out.category=pick.choice;
  out.confidence=pick.confidence;
  var second=(out.alternatives.length>1?out.alternatives[1].probability:0);
  var topP=probs[pick.choice]||0;
  out.requiresManualReview=(
    pick.confidence<JEV_CONFIG.reviewThreshold ||
    reviewP>=0.6 ||
    (topP>0&&second/topP>0.75)
  );
  return out;
}

/* Senkron (aninda, agsiz) kategori onerisi — yerel cekirdek.
   Arayuz bunu render icinde cagirabilir; bekleme yoktur. */
function jevCategorizeLocal(text,cats,hist,lang){
  var amountInfo=jevExtractAmount(text);
  var state={text:s_textSafe(text),tokens:jevTokens(text),cats:cats||[],hist:hist||{prior:{},pairs:{}}};
  var questions=jevCategoryQuestions(cats,lang);
  var res=jevAskLocal(state,questions,JEV_LOCAL_PLAN_CAT,lang);
  return jevCategorizeCompose(text,cats,res,lang,amountInfo);
}

/* Asenkron surum: yerel sonucu ANINDA dondurur, sonra Jev API'si
   daha emin bir karar verirse onu kullanir. Hata halinde yerel kalir. */
async function jevCategorize(text,cats,hist,lang){
  var amountInfo=jevExtractAmount(text);
  var state={text:s_textSafe(text),tokens:jevTokens(text),cats:cats||[],hist:hist||{prior:{},pairs:{}}};
  var questions=jevCategoryQuestions(cats,lang);
  var res=await jevAsk({
    state:state,
    questions:questions,
    plan:JEV_LOCAL_PLAN_CAT,
    lang:lang,
    onEarly:null
  });
  return jevCategorizeCompose(text,cats,res,lang,amountInfo);
}
var JEV_RISK_LEVELS=["safe","watch","strain","breach"];
function jevRiskIdx(lv){var i=JEV_RISK_LEVELS.indexOf(lv);return i<0?0:i}
function jevRiskMax(a,b){return jevRiskIdx(a)>=jevRiskIdx(b)?a:b}

var JEV_KW_REPEAT=["taksit","aidat","abonelik","her ay","aylik","kira","fatura","senet","vade","otomatik odeme","yenileme"];
var JEV_KW_ESSENTIAL=["market","gida","ekmek","sut","yumurta","ilac","eczane","kira","fatura","elektrik","su","dogalgaz","internet","ulasim","benzin","otobus","okul","kitap","bebek","mama","kirtasiye"];
var JEV_KW_LUXURY=["tatil","oyun","konser","sinema","hediye","lüks","alkol","sigara","kumar","takı","mücevher","abonelik"];
function jevKeywordHits(text,list){
  var n=jevNorm(text);
  if(!n)return 0;
  var hits=0;
  (list||[]).forEach(function(k){
    var kk=jevNorm(k);
    if(kk&&n.indexOf(kk)!==-1)hits++;
  });
  return hits;
}

/* Kapinin yapisal durumu (Jev'e gonderilen "state") */
function jevGateState(input){
  var amount=+input.amount||0;
  var budget=+input.budget||0;
  var spent=+input.spent||0;
  var after=spent+amount;
  var deficit=budget>0?Math.max(0,after-budget):0;
  var ratio=budget>0?(after/budget):0;
  var dom=Math.max(1,+input.dayOfMonth||1);
  var dim=Math.max(1,+input.daysInMonth||30);
  var rem=Math.max(0,dim-dom);
  var dailyRate=dom>0?(spent/dom):0;
  var projected=budget>0?Math.round(after+dailyRate*rem):0;
  var incRatio=(+input.monthIncome>0)?(amount/(+input.monthIncome)):0;
  return {
    amount:Math.round(amount*100)/100,
    category:input.catLabel||input.categoryId||"",
    note:String(s_textSafe(input.note)).slice(0,120),
    budget:Math.round(budget*100)/100,
    spentThisMonth:Math.round(spent*100)/100,
    spentAfter:Math.round(after*100)/100,
    deficit:Math.round(deficit*100)/100,
    budgetUsedRatio:Math.round(ratio*1000)/1000,
    dayOfMonth:dom,
    daysInMonth:dim,
    projectedMonthEnd:projected,
    monthIncome:Math.round((+input.monthIncome||0)*100)/100,
    monthExpense:Math.round((+input.monthExpense||0)*100)/100,
    amountToIncomeRatio:Math.round(incRatio*1000)/1000,
    prevMonthSameCategory:Math.round((+input.prevMonthSpent||0)*100)/100,
    repeatWords:jevKeywordHits(input.note,JEV_KW_REPEAT),
    essentialWords:jevKeywordHits(input.note,JEV_KW_ESSENTIAL),
    luxuryWords:jevKeywordHits(input.note,JEV_KW_LUXURY)
  };
}

/* --- Yerel skorlayicilar (hepsi SAF MATEMATIK, uydurma yok) --- */
jevRegisterScorer("gateBudgetFit",function(st){
  var p;
  if(st.budget>0){
    var r=st.budgetUsedRatio;
    /* r=0.92 -> 0.5 ; r>=1.02 -> ~0.1 ; r<=0.6 -> ~0.95 */
    p=1/(1+Math.exp((r-0.92)/0.10));
  }else{
    /* Butce tanimli degil: aylik gelire oranla */
    p=st.amountToIncomeRatio<=0.05?0.92:(st.amountToIncomeRatio<=0.12?0.65:0.35);
    if(st.amountToIncomeRatio<=0)p=0.85;
  }
  if(st.repeatWords>0)p-=0.12;                 /* tekrarlayan -> butceyi daha cok zorlar */
  if(st.essentialWords>0)p+=0.10;
  if(st.luxuryWords>0)p-=0.08;
  return {p:Math.max(0.02,Math.min(0.98,Math.round(p*1000)/1000))};
});
jevRegisterScorer("gateRisk",function(st){
  var logits;
  if(st.budget>0){
    var r=st.budgetUsedRatio;
    logits={
      safe:2.2*(0.95-r),
      watch:2.2*(1-Math.abs(r-0.74)/0.26),
      strain:2.4*(1-Math.abs(r-0.95)/0.17),
      breach:3.0*(r-1.0)
    };
  }else{
    var i=st.amountToIncomeRatio;
    logits={
      safe:2.0*(0.08-i)*10,
      watch:1.8*(1-Math.abs(i-0.06)/0.06),
      strain:2.0*(1-Math.abs(i-0.14)/0.10),
      breach:-1.2
    };
  }
  if(st.essentialWords>0){logits.safe+=0.35;logits.breach-=0.25}
  if(st.luxuryWords>0){logits.watch+=0.3;logits.strain+=0.2}
  return {logits:logits};
});
jevRegisterScorer("gateRepeat",function(st){
  var p=0.06;
  if(st.repeatWords>0)p+=0.45+0.12*Math.min(3,st.repeatWords);
  if(st.prevMonthSameCategory>0&&st.amount>0){
    /* Gecen ay ayni kategoride benzer tutar varsa tekrar olasiligi artar */
    var sim=1-Math.min(1,Math.abs(st.prevMonthSameCategory-st.amount)/Math.max(st.amount,st.prevMonthSameCategory,1));
    p+=0.35*sim;
  }
  return {p:Math.max(0.02,Math.min(0.97,Math.round(p*1000)/1000))};
});
jevRegisterScorer("gateEssential",function(st){
  var p=0.35;
  p+=0.22*Math.min(3,st.essentialWords);
  p-=0.25*Math.min(3,st.luxuryWords);
  return {p:Math.max(0.03,Math.min(0.97,Math.round(p*1000)/1000))};
});
var JEV_LOCAL_PLAN_GATE={budget_fit:"gateBudgetFit",risk_class:"gateRisk",repeat_risk:"gateRepeat",essential:"gateEssential"};

/* Risk kapisinin soru seti — Jev'e gonderilen tek istek, 4 tipLI soru */
function jevGateQuestions(lang){
  var tr=(lang==="tr");
  return {
    budget_fit:{
      type:"noul",
      instructions:tr?"state.amount tutarindaki bu harcama, state.budget butcesini asmadan karsilanabilir":"This expense of state.amount fits within state.budget without exceeding it"
    },
    risk_class:{
      type:"choice",
      instructions:{
        question:tr?"Bu harcamanin butce riski hangi sinifta?":"Which risk class does this expense fall into?",
        focus:tr?"state.budgetUsedRatio, state.deficit ve state.projectedMonthEnd alanlarina bak.":"Look at state.budgetUsedRatio, state.deficit and state.projectedMonthEnd."
      },
      criteria:{
        safe:tr?"Butce rahat; sorun yok":"Budget is comfortable; no concern",
        watch:tr?"Butce icinde ama takip edilmeli":"Within budget but worth watching",
        strain:tr?"Butceyi zorluyor; ay sonu riskli":"Straining the budget; month-end looks risky",
        breach:tr?"Butce asiliyor":"Budget is exceeded"
      }
    },
    repeat_risk:{
      type:"noul",
      instructions:tr?"Bu harcamanin tekrarlayan bir odeme olmasi muhtemel (taksit, aidat, abonelik vb.)":"This expense is likely a recurring payment (installment, dues, subscription, etc.)"
    },
    essential:{
      type:"noul",
      instructions:tr?"Bu harcama zorunlu/temel bir ihtiyac (market, ilac, kira, fatura, ulasim)":"This expense is a necessary/essential need (groceries, medicine, rent, bills, transport)"
    }
  };
}

/* ============================================================
   TIPLI KAPI KARARI
   Donen nesne (arayuzun bekledigi sozlesme):
   {ok, isAllowed, riskLevel, deficitAmount, confidence, source,
    reasons[], projectedMonthEnd, repeatRisk, essential, engine, latencyMs}
   ============================================================ */
function jevComposeGateVerdict(input,res,lang){
  var st=jevGateState(input);
  var out={
    ok:true,
    isAllowed:true,
    riskLevel:"safe",
    deficitAmount:st.deficit,
    confidence:0,
    source:"code",
    reasons:[],
    projectedMonthEnd:st.projectedMonthEnd,
    repeatRisk:null,
    essential:null,
    amount:st.amount,
    budget:st.budget,
    spentAfter:st.spentAfter,
    budgetUsedRatio:st.budgetUsedRatio,
    engine:(res?res.engine:"local"),
    latencyMs:(res?res.latencyMs:0),
    error:null
  };

  /* --- 1) KOD KARARI: para gercekleri --- */
  var codeLevel;
  if(st.budget>0){
    if(st.deficit>0)codeLevel="breach";
    else if(st.budgetUsedRatio>=0.9)codeLevel="strain";
    else if(st.budgetUsedRatio>=0.72)codeLevel="watch";
    else codeLevel="safe";
  }else{
    if(st.amountToIncomeRatio>=0.15)codeLevel="strain";
    else if(st.amountToIncomeRatio>=0.07)codeLevel="watch";
    else codeLevel="safe";
  }

  /* --- 2) MODEL YARGISI: yalnizca riski YUKSELTEBILIR --- */
  var A=(res&&res.answers)||{};
  var riskAns=A.risk_class, fitAns=A.budget_fit, repAns=A.repeat_risk, essAns=A.essential;
  var modelLevel=null,modelConf=0;
  if(riskAns&&!riskAns.abstain&&riskAns.confidence>0){
    modelLevel=riskAns.choice;modelConf=riskAns.confidence;
    if(st.budget<=0&&modelLevel==="breach")modelLevel="strain";  /* butce yoksa blok yok */
  }
  var finalLevel=codeLevel;
  if(modelLevel&&modelConf>=0.2){
    finalLevel=jevRiskMax(codeLevel,modelLevel);
  }
  out.riskLevel=finalLevel;
  out.confidence=modelConf>0?Math.min(1,modelConf):0;
  if(modelLevel)out.source=out.engine;

  /* --- 3) SEBEP KODLARI (arayuz bunlari yerellestirir) --- */
  if(st.budget<=0)out.reasons.push("no_budget");
  if(st.deficit>0)out.reasons.push("over_budget");
  else if(st.budget>0&&st.budgetUsedRatio>=0.9)out.reasons.push("near_limit");
  if(st.budget>0&&st.projectedMonthEnd>st.budget)out.reasons.push("projection_over");
  if(fitAns&&!fitAns.abstain&&fitAns.noul<0.3&&st.budget>0)out.reasons.push("model_veto");
  if(repAns&&!repAns.abstain&&repAns.noul>=0.6){out.reasons.push("likely_recurring");out.repeatRisk=repAns.noul}
  if(essAns&&!essAns.abstain){out.essential=essAns.noul;if(essAns.noul<0.3)out.reasons.push("non_essential")}

  /* --- 4) IZIN: yalnizca DARALTILIR --- */
  out.isAllowed=(out.riskLevel!=="breach");
  if(out.reasons.indexOf("model_veto")!==-1)out.isAllowed=false;

  /* Kaynak etiketi: model yargisi yoksa karar tamamen koddan gelmistir */
  if(!modelLevel||modelConf<=0)out.source="code";
  out.ok=true;
  return out;
}

/* Senkron (aninda) kapi karari: ag yok, bekleme yok -> "Ekle" aninda uyari.
   Arayuz bunu render icinde cagirir; hicbir Promise beklenmez. */
function jevRiskGateSync(input,lang){
  var state=jevGateState(input);
  var questions=jevGateQuestions(lang);
  var res=jevAskLocal(state,questions,JEV_LOCAL_PLAN_GATE,lang);
  return jevComposeGateVerdict(input,res,lang);
}

/* Asenkron kapi: once yerel karari ANINDA verir (onEarly), Jev API'si
   daha iyi bir yargi dondururse onu kullanir (onFinal). */
async function jevRiskGate(input,lang,onEarly,onFinal){
  var state=jevGateState(input);
  var questions=jevGateQuestions(lang);
  var res=await jevAsk({
    state:state,
    questions:questions,
    plan:JEV_LOCAL_PLAN_GATE,
    lang:lang,
    onEarly:function(localRes){
      if(typeof onEarly==="function")onEarly(jevComposeGateVerdict(input,localRes,lang));
    }
  });
  var verdict=jevComposeGateVerdict(input,res,lang);
  if(typeof onFinal==="function")onFinal(verdict);
  return verdict;
}
/* Esikler tek yerde: ayarlanabilir, test edilebilir */
var JEV_THRESHOLDS={
  dailySpikeZ:3.5,        /* |degistirilmis z| esigi */
  dailySpikeP:0.02,
  freqSpikeP:0.01,        /* Poisson kuyruk olasiligi */
  budgetBreachP:0.6,      /* ay sonu asim olasiligi esigi */
  overspendRate:0.4,      /* Wilson ust siniri esigi */
  momShiftP:0.05,         /* Welch t p-degeri */
  amountOutlierZ:3.0,
  minHistoryDays:5,
  maxAnomalyAgeDays:30
};

function jevDayList(expenses){
  var byDay={};
  (expenses||[]).forEach(function(e){
    var d=String((e&&e.date)||"").slice(0,10);
    if(!/^\d{4}-\d{2}-\d{2}$/.test(d))return;
    if(!byDay[d])byDay[d]=[];
    byDay[d].push(e);
  });
  return byDay;
}
/* Bir kategori icin son `days` gunun gunluk toplamlari (bos gun = 0) */
function jevDailySeries(byDay,catId,days,todayKey){
  var values=[],keys=[];
  var t=prd(todayKey);
  for(var i=days-1;i>=0;i--){
    var d=new Date(t.y,t.m,t.d-i);
    var k=d.getFullYear()+"-"+String(d.getMonth()+1).padStart(2,"0")+"-"+String(d.getDate()).padStart(2,"0");
    var s=0;
    (byDay[k]||[]).forEach(function(e){if(e.category===catId)s+=(+e.amount||0)});
    values.push(s);keys.push(k);
  }
  return {values:values,keys:keys};
}

/* Tek anomali kaydi: tipli ve yerellestirilebilir (metin arayuzde uretilir) */
function jevAnomaly(kind,severity,categoryId,score,pValue,data){
  data=data||{};
  return {
    id:kind+"|"+categoryId+"|"+(data.dayKey||""),
    kind:kind,
    severity:severity,
    categoryId:categoryId,
    score:Math.round(score*1000)/1000,
    pValue:Math.round(pValue*100000)/100000,
    data:data,
    ts:Date.now()
  };
}

/* ============================================================
   ANA TARAMA — saf kod, ~1 ms, ag yok.
   tc: {expenses, budgets, categories}
   Donus: tipli anomali listesi (onem sirali, tekrarsiz, sinirli).
   ============================================================ */
function jevScanAnomalies(tc,lang,todayKey){
  var out=[];
  var expenses=(tc&&tc.expenses)||[];
  var cats=(tc&&tc.categories)||[];
  var budgets=(tc&&tc.budgets)||{};
  var today=todayKey||tdy();
  if(expenses.length<6||cats.length===0)return out;

  var byDay=jevDayList(expenses);
  var t=prd(today);
  var dim=new Date(t.y,t.m+1,0).getDate();
  var mk=today.slice(0,7);
  var prevDate=new Date(t.y,t.m-1,1);
  var prevMK=prevDate.getFullYear()+"-"+String(prevDate.getMonth()+1).padStart(2,"0");
  var dom=t.d;
  var TH=JEV_THRESHOLDS;

  cats.forEach(function(c){
    var series=jevDailySeries(byDay,c.id,TH.maxAnomalyAgeDays,today);
    var prior=series.values.slice(0,-1);
    var todayVal=series.values[series.values.length-1]||0;
    var todayCount=((byDay[today]||[]).filter(function(e){return e.category===c.id})).length;

    /* A1) Gunluk toplam sicramasi — degistirilmis z (MAD tabanli, dayanikli) */
    var nonZero=prior.filter(function(v){return v>0});
    if(nonZero.length>=TH.minHistoryDays&&todayVal>0){
      var z=jevModifiedZ(prior,todayVal);
      var med=jevMedian(nonZero);
      if(Math.abs(z)>=TH.dailySpikeZ&&todayVal>med*1.8){
        var p=jevNormSf(Math.abs(z));
        if(p<=TH.dailySpikeP){
          out.push(jevAnomaly("cat_daily_spike",(Math.abs(z)>=5?"high":"warn"),c.id,z,p,{
            today:Math.round(todayVal*100)/100,
            typical:Math.round(med*100)/100,
            dayKey:today
          }));
        }
      }
    }

    /* A2) Islem sikligi sicramasi — Poisson kuyruk testi P(X>=k) */
    var totalTx=0;
    series.keys.forEach(function(k){
      totalTx+=((byDay[k]||[]).filter(function(e){return e.category===c.id})).length;
    });
    var activeDays=series.keys.filter(function(k){
      return ((byDay[k]||[]).filter(function(e){return e.category===c.id})).length>0;
    }).length;
    if(activeDays>=TH.minHistoryDays&&todayCount>=3){
      var lambda=totalTx/Math.max(1,series.keys.length);
      var pf=jevPoissonTailGe(todayCount,lambda);
      if(pf<=TH.freqSpikeP){
        out.push(jevAnomaly("freq_spike",(pf<=0.001?"high":"warn"),c.id,Math.min(9,-Math.log10(Math.max(pf,1e-9))),pf,{
          todayCount:todayCount,
          expected:Math.round(lambda*100)/100,
          dayKey:today
        }));
      }
    }

    /* A3) Ay sonu butce asim projeksiyonu.
       Kalan harcama X ~ Normal(mu, sigma); P(spent+X > budget) hesaplanir. */
    var budget=+budgets[c.id]||0;
    var spentSoFar=jevSum(series.values);
    var remDays=Math.max(0,dim-dom);
    var dailyAvg=spentSoFar/Math.max(1,dom);
    var projected=spentSoFar+dailyAvg*remDays;
    if(budget>0){
      var breachP=0;
      if(spentSoFar>=budget)breachP=1;
      else if(dailyAvg>0&&remDays>0){
        var mu=dailyAvg*remDays;
        var sd=Math.max(dailyAvg*0.5,budget*0.03,1)*Math.sqrt(remDays);
        breachP=jevNormSf((budget-spentSoFar-mu)/sd);
      }
      if(projected>budget&&breachP>=TH.budgetBreachP){
        out.push(jevAnomaly("budget_projection",(breachP>=0.8?"high":"warn"),c.id,breachP,1-breachP,{
          budget:Math.round(budget*100)/100,
          projected:Math.round(projected*100)/100,
          spent:Math.round(spentSoFar*100)/100,
          breachProbability:Math.round(breachP*1000)/1000,
          dayKey:today
        }));
      }
    }

    /* A3b) Sik asim orani — Wilson ust siniri (az veride guvenilir oran tahmini) */
    if(budget>0&&dim>0){
      var dailyCap=budget/dim;
      var win=series.values.slice(-15,-1);          /* son 14 tam gun */
      if(win.length>=7){
        var over=win.filter(function(v){return v>dailyCap*1.4}).length;
        var upper=jevWilsonUpper(over,win.length,1.645);
        if(upper>=TH.overspendRate&&over>=3){
          out.push(jevAnomaly("overspend_rate",(upper>=0.6?"high":"warn"),c.id,upper,1-upper,{
            daysOver:over,
            daysChecked:win.length,
            dailyCap:Math.round(dailyCap*100)/100,
            upperRate:Math.round(upper*1000)/1000,
            dayKey:today
          }));
        }
      }
    }

    /* A4) Ay-ay sapma — Welch t testi (gunluk seriler, bu ay vs gecen ay) */
    var prevDays=new Date(prevDate.getFullYear(),prevDate.getMonth()+1,0).getDate();
    var curDaily=[],prevDaily=[];
    for(var i=0;i<dom;i++){
      var k=today.slice(0,8)+String(i+1).padStart(2,"0");
      var s=0;
      (byDay[k]||[]).forEach(function(e){if(e.category===c.id)s+=(+e.amount||0)});
      curDaily.push(s);
    }
    for(var j=0;j<prevDays;j++){
      var kp=prevMK+"-"+String(j+1).padStart(2,"0");
      var sp=0;
      (byDay[kp]||[]).forEach(function(e){if(e.category===c.id)sp+=(+e.amount||0)});
      prevDaily.push(sp);
    }
    var w=jevWelch(curDaily,prevDaily);
    if(w&&w.p<=TH.momShiftP&&w.meanA>w.meanB&&w.meanA>0){
      out.push(jevAnomaly("mom_shift",(w.p<=0.01?"high":"warn"),c.id,Math.min(9,Math.abs(w.t)),w.p,{
        thisMonthDailyAvg:Math.round(w.meanA*100)/100,
        lastMonthDailyAvg:Math.round(w.meanB*100)/100,
        dayKey:mk
      }));
    }

    /* A5) Tek tutar aykirisi — log-normal z (tutarlar carpik dagilir) */
    var amounts=[];
    expenses.forEach(function(e){if(e.category===c.id&&(+e.amount||0)>0)amounts.push(+e.amount)});
    if(amounts.length>=8){
      var logs=amounts.map(function(v){return Math.log(v)});
      var lm=jevMean(logs),lsd=Math.max(jevStd(logs),1e-6);
      (byDay[today]||[]).filter(function(e){return e.category===c.id}).forEach(function(e){
        var v=+e.amount||0;
        if(v<=0)return;
        var z=(Math.log(v)-lm)/lsd;
        if(z>=TH.amountOutlierZ){
          out.push(jevAnomaly("amount_outlier",(z>=4?"high":"warn"),c.id,z,jevNormSf(z),{
            amount:Math.round(v*100)/100,
            typical:Math.round(Math.exp(lm)*100)/100,
            note:String(s_textSafe(e.note)).slice(0,80),
            dayKey:today
          }));
        }
      });
    }
  });

  /* B) SESSIZ ABONELIK: ayni not+tutar 3+ ayda tekrar ediyor ama kayitli degil.
     Bu, "farkinda olmadigin harcama" sinifidir; olasilik testi degil sayim. */
  var sig={};
  expenses.forEach(function(e){
    var n=jevNorm(e.note||"");
    if(!n||n.length<4)return;
    var amt=Math.round(+e.amount||0);
    if(amt<=0)return;
    var key=n+"|"+amt;
    if(!sig[key]){
      sig[key]={months:{},cat:e.category,note:String(s_textSafe(e.note)).slice(0,60),amount:amt,count:0,lastDay:""};
    }
    var mkx=String(e.date||"").slice(0,7);
    if(/^\d{4}-\d{2}$/.test(mkx))sig[key].months[mkx]=1;
    sig[key].count++;
    var dk=String(e.date||"").slice(0,10);
    if(dk>sig[key].lastDay)sig[key].lastDay=dk;
  });
  Object.keys(sig).forEach(function(k){
    var s=sig[k];
    var months=Object.keys(s.months).length;
    if(months>=3&&s.cat){
      out.push(jevAnomaly("silent_recurring",(months>=5?"high":"info"),s.cat,months,Math.pow(0.5,months-2),{
        note:s.note,
        amount:s.amount,
        months:months,
        dayKey:s.lastDay
      }));
    }
  });

  /* Onem sirasi: high -> warn -> info, sonra skor; ayni tur+kategori teke iner */
  var rank={high:0,warn:1,info:2};
  out.sort(function(a,b){
    /* v13.1 DUZELTMESI (Rust ile ayni): eski kod "(rank[x]||9)" idi; high=0 falsy oldugu icin
       "high" sona dusuyordu. Esdegerlik testi duzeltilmis siralamayi karsilastirir. */
    var ra=(a.severity in rank)?rank[a.severity]:9,rb=(b.severity in rank)?rank[b.severity]:9;
    var r=ra-rb;
    if(r!==0)return r;
    return b.score-a.score;
  });
  var seen={},uniq=[];
  out.forEach(function(a){
    var key=a.kind+"|"+a.categoryId;
    if(seen[key])return;
    seen[key]=true;
    uniq.push(a);
  });
  return uniq.slice(0,JEV_CONFIG.maxAnomalies);
}

/* Anomali metni: yapisal veri -> yerellestirilmis baslik/detay/durum.
   Karar metni DEGIL, saf kod; DeepSeek metnini bu katman uretmez. */
function jevAnomalyText(a,catLabel,lang){
  var tr=(lang==="tr"),d=(a&&a.data)||{};
  var out={icon:"⚠️",title:"",detail:"",color:"var(--amber)"};
  if(!a)return out;
  var cv=function(v){return fmt(v,{sym:"₺",loc:tr?"tr-TR":"en-US"})};
  switch(a.kind){
    case "cat_daily_spike":
      out.icon="📈";
      out.title=tr?catLabel+" bugun alisilmadik sekilde yuksek":"Unusually high "+catLabel+" spend today";
      out.detail=tr?(cv(d.today)+" — tipik gunluk "+cv(d.typical)+" (z="+a.score+")"):(cv(d.today)+" vs typical "+cv(d.typical)+" (z="+a.score+")");
      out.color="var(--red)";
      break;
    case "freq_spike":
      out.icon="🔁";
      out.title=tr?catLabel+" icin islem sikligi artti":"Transaction frequency up for "+catLabel;
      out.detail=tr?(d.todayCount+" islem bugun; beklenen "+d.expected+"/gun (p="+a.pValue+")"):(d.todayCount+" today; expected "+d.expected+"/day (p="+a.pValue+")");
      break;
    case "budget_projection":
      out.icon="🚨";
      out.title=tr?catLabel+" butcesi asilacak gibi":" "+catLabel+" budget looks set to break";
      out.detail=tr?("Ay sonu tahmini "+cv(d.projected)+" / butce "+cv(d.budget)+" — olasilik %"+Math.round((d.breachProbability||0)*100)):("Projected "+cv(d.projected)+" vs budget "+cv(d.budget)+" — probability "+Math.round((d.breachProbability||0)*100)+"%");
      out.color="var(--red)";
      break;
    case "overspend_rate":
      out.icon="📊";
      out.title=tr?catLabel+" gunluk ortalamanin sikca uzerinde":" "+catLabel+" frequently above daily average";
      out.detail=tr?("Son "+d.daysChecked+" gunun "+d.daysOver+" tanesi limitin uzerinde (ust sinir %"+Math.round((d.upperRate||0)*100)+")"):(" "+d.daysOver+" of last "+d.daysChecked+" days over the cap (upper bound "+Math.round((d.upperRate||0)*100)+"%)");
      break;
    case "mom_shift":
      out.icon="📅";
      out.title=tr?catLabel+" gecen aya gore artti":" "+catLabel+" up versus last month";
      out.detail=tr?("Gunluk ort. "+cv(d.thisMonthDailyAvg)+" (gecen ay "+cv(d.lastMonthDailyAvg)+", p="+a.pValue+")"):("Daily avg "+cv(d.thisMonthDailyAvg)+" (last month "+cv(d.lastMonthDailyAvg)+", p="+a.pValue+")");
      break;
    case "amount_outlier":
      out.icon="💥";
      out.title=tr?"Alisilmadik buyuk tutar":"Unusually large amount";
      out.detail=tr?((d.note?("\""+d.note+"\" "):"")+catLabel+" • "+cv(d.amount)+" (tipik "+cv(d.typical)+")"):((d.note?("\""+d.note+"\" "):"")+catLabel+" • "+cv(d.amount)+" (typical "+cv(d.typical)+")");
      out.color="var(--red)";
      break;
    case "silent_recurring":
      out.icon="🕵️";
      out.title=tr?"Sessiz tekrarlayan odeme":"Silent recurring payment";
      out.detail=tr?("\""+d.note+"\" "+cv(d.amount)+" • "+d.months+" aydir tekrar ediyor, kayitli degil"):("\""+d.note+"\" "+cv(d.amount)+" • recurring for "+d.months+" months, not registered");
      break;
    default:
      out.title=tr?"Beklenmedik harcama deseni":"Unexpected spending pattern";
      out.detail=tr?"Jev arka plan taramasi bir sapma buldu.":"The Jev background scan found a deviation.";
  }
  if(a.severity==="info")out.color="var(--blue2)";
  return out;
}

/* Anomali -> DeepSeek (System 2) devir istemi.
   Rozete tiklayinca DeepSeek sohbeti bu baglamla acilir. */
function jevAnomalyToPrompt(a,catLabel,lang){
  var tr=(lang==="tr"),d=(a&&a.data)||{};
  if(!a)return "";
  var head=tr?"Jev arka plan taramasi su anormalligi buldu. Nedenini ve ne yapmam gerektigini kisaca acikla.":"The Jev background scan found this anomaly. Briefly explain why and what I should do.";
  var lines=[head,"","kind: "+a.kind,"severity: "+a.severity,"category: "+catLabel,"score: "+a.score,"p_value: "+a.pValue];
  Object.keys(d).forEach(function(k){lines.push(k+": "+d[k])});
  return lines.join("\n");
}

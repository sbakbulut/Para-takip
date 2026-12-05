/**
 * test-arayuz.js — Rust gorunumu ile ESKI React/htm arayuzunun DOM esdegerligi.
 *
 * tests/eski-v13.1.html (arayuz Rust'a tasinmadan onceki surum) ve index.html ayni sabit saat
 * (simdi) ve ayni Math.random tohumuyla jsdom'da acilir. Her adimda AYNI kullanici eylemi iki
 * pencereye uygulanir; #root innerHTML ve localStorage birebir karsilastirilir.
 */
const path = require("path");
const { createSuite } = require("./tiny");
const { boot, click } = require("./harness");

const s = createSuite("test-arayuz.js");
const ESKI = path.join(__dirname, "eski-v13.1.html");
const SIMDI = new Date(2026, 2, 18, 12, 30, 0).getTime(); /* yerel saat: 18 Mart 2026 */
const bekle = (ms) => new Promise((r) => setTimeout(r, ms));

function depo(w) {
  const o = {};
  for (let i = 0; i < w.localStorage.length; i++) {
    const k = w.localStorage.key(i);
    if (k !== "pk_last_date" && !/^pk_jev_/.test(k)) o[k] = w.localStorage.getItem(k);
  }
  return o;
}
/* Surum metni (APP_VERSION) bilerek farkli: karsilastirmada esitlenir. */
/* Jev "Son cagri" satirindaki gecikme (ms) gercek saattir: karsilastirmada esitlenir. */
const kok = (w) => w.document.getElementById("root").innerHTML.replace(/Para Kontrol v\d+\.\d+/g, "Para Kontrol vX")
  .replace(/((?:Son çağrı|Last call): [^<]*? · )\d+ ms/g, "$1N ms");

function fark(a, b) {
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  return "konum " + i + "\n  eski: " + JSON.stringify(a.slice(Math.max(0, i - 120), i + 160)) +
    "\n  yeni: " + JSON.stringify(b.slice(Math.max(0, i - 120), i + 160));
}

/* Tam metinli ya da metni iceren n. dugme */
function dugme(w, metin, n = 0, tam = false) {
  const l = Array.from(w.document.querySelectorAll("button"))
    .filter((b) => (tam ? (b.textContent || "").trim() === metin : (b.textContent || "").indexOf(metin) !== -1));
  return l[n];
}
function yaz(w, el, deger) {
  const set = Object.getOwnPropertyDescriptor(w.HTMLInputElement.prototype, "value").set;
  set.call(el, deger);
  el.dispatchEvent(new w.Event("input", { bubbles: true }));
}
function enter(w, el) {
  el.dispatchEvent(new w.KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }));
}
const girdi = (w, ph) => Array.from(w.document.querySelectorAll("input")).find((i) => i.placeholder === ph);

async function senaryo(ad, ayar, adimlar) {
  const ortak = Object.assign({ simdi: SIMDI, tohum: 7, confirmAnswer: true }, ayar);
  const eski = await boot(Object.assign({ dosya: ESKI }, ortak));
  const yeni = await boot(ortak);
  await bekle(60);
  let ilk = null, n = 0;
  const karsilastir = (adim) => {
    n++;
    const a = kok(eski), b = kok(yeni);
    if (a !== b && !ilk) ilk = adim + " (DOM): " + fark(a, b);
    const da = JSON.stringify(depo(eski)), db = JSON.stringify(depo(yeni));
    if (da !== db && !ilk) ilk = adim + " (localStorage): " + fark(da, db);
  };
  karsilastir("acilis");
  for (const [adimAd, f] of adimlar) {
    let hata = null;
    for (const w of [eski, yeni]) {
      try { f(w); } catch (e) { hata = e; }
    }
    if (hata && !ilk) ilk = adimAd + ": eylem hatasi: " + hata.message;
    await bekle(40);
    karsilastir(adimAd);
  }
  s.ok(ad + ": " + n + " adimda eski arayuzle ayni DOM + depo", !ilk, ilk || "");
  const hatalar = (yeni.__consoleErrors || []).map((e) => e.message || String(e));
  s.ok(ad + ": yeni arayuzde konsol hatasi yok", hatalar.length === 0, hatalar.slice(0, 3).join(" | "));
  eski.close();
  yeni.close();
}

(async () => {
  /* v14.0: arayuz agacinin tamami Rust'ta; uygulamada htm sablonu ve htm CDN etiketi kalmadi. */
  const kaynak = require("fs").readFileSync(path.join(__dirname, "..", "index.html"), "utf8");
  s.ok("index.html'de htm sablonu ve htm CDN etiketi yok", kaynak.indexOf("html`") === -1 && !/libs\/htm\//.test(kaynak));

  const tutar = (w) => w.document.querySelector('input[inputmode="decimal"][placeholder="0"]');

  await senaryo("harcama ekleme", {}, [
    ["tutar yaz", (w) => yaz(w, tutar(w), "1.250,50")],
    ["not yaz", (w) => yaz(w, girdi(w, "Not ekle (isteğe bağlı)") || w.document.querySelectorAll("input.inp-field")[0], "Migros market alisverisi")],
    ["kategori sec", (w) => click(w, w.document.querySelectorAll(".cat-pill")[2])],
    ["ekle", (w) => click(w, w.document.querySelector(".btn-primary"))],
    ["tutar 2", (w) => yaz(w, tutar(w), "80")],
    ["enter ile kaydet", (w) => enter(w, tutar(w))],
    ["sablon icin tutar", (w) => yaz(w, tutar(w), "45")],
    ["sablon kaydet", (w) => click(w, dugme(w, "Şablon"))],
    ["sablon duzenle ac", (w) => click(w, dugme(w, "Düzenle", 0, true))],
    ["sablon sil", (w) => click(w, dugme(w, "×", 0, true))],
  ]);

  await senaryo("takvim + arama", {}, [
    ["onceki ay", (w) => click(w, dugme(w, "◀", 0, true))],
    ["gun sec 10", (w) => click(w, Array.from(w.document.querySelectorAll(".cal-day")).find((b) => b.textContent.trim() === "10"))],
    ["sonraki ay", (w) => click(w, dugme(w, "▶", 0, true))],
    ["hizli: dun", (w) => click(w, dugme(w, "Dün", 0, true))],
    ["hizli: bugun", (w) => click(w, dugme(w, "Bugün", 0, true))],
    ["arama ac", (w) => click(w, dugme(w, "🔍", 0, true))],
    ["arama yaz", (w) => yaz(w, w.document.querySelectorAll("input.inp-field")[1], "market")],
    ["kategori filtresi", (w) => click(w, dugme(w, "🛒", 1, true) || dugme(w, "🛒", 0, true))],
    ["tum kategoriler", (w) => click(w, dugme(w, "Tümü", 0, true))],
    ["sonuc yok", (w) => yaz(w, w.document.querySelectorAll("input.inp-field")[1], "zzzz-yok")],
    ["arama kapat", (w) => click(w, dugme(w, "✕", 0, true))],
  ]);

  await senaryo("harcama satiri", {}, [
    ["hizli: dun", (w) => click(w, dugme(w, "Dün", 0, true))],
    ["satir duzenle", (w) => click(w, w.document.querySelectorAll(".exp-row button")[0])],
    ["tutar degistir", (w) => yaz(w, w.document.querySelector(".edit-overlay input"), "999")],
    ["kategori degistir", (w) => click(w, w.document.querySelectorAll(".edit-overlay button")[3])],
    ["kaydet", (w) => click(w, w.document.querySelector(".edit-overlay").lastElementChild.firstElementChild)],
    ["cogalt", (w) => click(w, w.document.querySelectorAll(".exp-row button")[1])],
    ["sil", (w) => click(w, w.document.querySelectorAll(".exp-row button")[2])],
    ["duzenle (2)", (w) => click(w, w.document.querySelectorAll(".exp-row button")[0])],
    ["iptal", (w) => click(w, w.document.querySelector(".edit-overlay").lastElementChild.lastElementChild)],
  ]);

  const yeniAd = (w) => w.document.querySelector('input.inp-field[placeholder="' + "Kalem adı" + '"]');
  await senaryo("kategori duzenleme", {}, [
    ["duzenle ac", (w) => click(w, dugme(w, "⚙️ Düzenle", 0, true))],
    ["ikon paneli", (w) => click(w, w.document.querySelectorAll('button[aria-label="Yukarı taşı"]')[1].parentElement.parentElement.querySelector("button"))],
    ["ikon sec", (w) => click(w, dugme(w, "🎁", 0, true))],
    ["ikon paneli (2)", (w) => click(w, w.document.querySelectorAll('button[aria-label="Yukarı taşı"]')[1].parentElement.parentElement.querySelector("button"))],
    ["renk sec", (w) => click(w, Array.from(w.document.querySelectorAll("button")).filter((b) => b.style.width === "28px")[5])],
    ["ad duzenle", (w) => click(w, w.document.querySelectorAll('button[aria-label="Yukarı taşı"]')[2].parentElement.parentElement.querySelector("span"))],
    ["ad yaz", (w) => yaz(w, w.document.querySelector('input.inp-field[type="text"]:not([placeholder])'), "Yeni Ad")],
    ["ad enter", (w) => enter(w, w.document.querySelector('input.inp-field[type="text"]:not([placeholder])'))],
    ["asagi tasi", (w) => click(w, w.document.querySelectorAll('button[aria-label="Aşağı taşı"]')[0])],
    ["sil", (w) => click(w, dugme(w, "×", 2, true))],
    ["yeni kategori", (w) => click(w, dugme(w, "Yeni Gider Kalemi"))],
    ["yeni ad", (w) => yaz(w, yeniAd(w), "Hobi")],
    ["ikon secici", (w) => click(w, yeniAd(w).previousElementSibling)],
    ["yeni ikon", (w) => click(w, yeniAd(w).parentElement.nextElementSibling.children[7])],
    ["yeni renk", (w) => click(w, Array.from(yeniAd(w).parentElement.parentElement.querySelectorAll("button")).filter((b) => b.style.width === "28px")[3])],
    ["ekle", (w) => click(w, yeniAd(w).parentElement.parentElement.lastElementChild.firstElementChild)],
    ["bitti", (w) => click(w, dugme(w, "✓ Tamam", 0, true))],
  ]);

  await senaryo("tekrarlayan odemeler", {}, [
    ["form ac", (w) => click(w, dugme(w, "+ Yeni", 0, true))],
    ["etiket", (w) => yaz(w, w.document.querySelectorAll(".glass input")[0], "Internet")],
    ["tutar", (w) => yaz(w, w.document.querySelectorAll(".glass input")[1], "349,90")],
    ["gun", (w) => yaz(w, w.document.querySelector('.glass input[type="number"]'), "28")],
    ["kategori", (w) => click(w, w.document.querySelectorAll(".glass div button")[2])],
    ["kaydet", (w) => click(w, dugme(w, "Kaydet", 0, true))],
    ["bekleyen: ekle", (w) => { const b = dugme(w, "Ekle", 0, true); if (b && b.style.fontSize === "11px") click(w, b); }],
    ["duzenle", (w) => click(w, Array.from(w.document.querySelectorAll("button")).filter((b) => b.textContent.trim() === "✏️").pop())],
    ["etiket degistir", (w) => yaz(w, w.document.querySelector('input[autofocus], input.inp-field[type="text"]:not([placeholder])'), "Fiber")],
    ["kaydet (duzenleme)", (w) => click(w, dugme(w, "✓ Kaydet", 0, true))],
    ["sil", (w) => click(w, Array.from(w.document.querySelectorAll("button")).filter((b) => b.textContent.trim() === "×").pop())],
  ]);

  await senaryo("ingilizce + dolar", { storage: { pk_lang: "en", pk_cur: "USD" } }, [
    ["amount", (w) => yaz(w, tutar(w), "12.5")],
    ["previous month", (w) => click(w, dugme(w, "◀", 0, true))],
    ["day 3", (w) => click(w, Array.from(w.document.querySelectorAll(".cal-day")).find((b) => b.textContent.trim() === "3"))],
    ["add", (w) => click(w, w.document.querySelector(".btn-primary"))],
    ["new recurring", (w) => click(w, dugme(w, "+ New", 0, true))],
    ["search", (w) => click(w, dugme(w, "🔍", 0, true))],
  ]);

  /* ---- Borc sekmesi (v13.3) ---- */
  const odeGirdi = (w) => Array.from(w.document.querySelectorAll("button")).find((b) => b.textContent.trim().indexOf("💳 ") === 0 && b.previousElementSibling && b.previousElementSibling.tagName === "INPUT").previousElementSibling;
  const ph = (w, metin) => girdi(w, metin);
  await senaryo("borc sekmesi", { search: "?tab=borc" }, [
    ["borc sec", (w) => click(w, dugme(w, "🏦 İhtiyaç Kredisi", 0, true))],
    ["odeme yaz", (w) => yaz(w, odeGirdi(w), "1.500,5")],
    ["ode", (w) => click(w, odeGirdi(w).nextElementSibling)],
    ["borca ekle yaz", (w) => yaz(w, ph(w, "Ekle"), "250")],
    ["borca ekle enter", (w) => enter(w, ph(w, "Ekle"))],
    ["aylik odeme", (w) => yaz(w, ph(w, "Aylık Ödeme"), "3000")],
    ["aylik odeme kesirli", (w) => yaz(w, ph(w, "Aylık Ödeme"), "7.000")],
    ["duzenle ac", (w) => click(w, dugme(w, "Düzenle", 0, true))],
    ["ad degistir", (w) => yaz(w, ph(w, "Borç adı"), "Konut Kredisi")],
    ["toplam degistir", (w) => yaz(w, ph(w, "Borç adı").nextElementSibling.querySelector("input"), "60000")],
    ["kaydet", (w) => click(w, dugme(w, "Kaydet", 0, true))],
    ["yeni borc", (w) => click(w, dugme(w, "+ Yeni", 0, true))],
    ["yeni ad", (w) => yaz(w, ph(w, "Borç adı"), "Araba")],
    ["yeni toplam", (w) => yaz(w, ph(w, "Toplam tutar"), "12000")],
    ["ekle", (w) => click(w, dugme(w, "Ekle", 0, true))],
    ["yeni borca ode", (w) => { yaz(w, odeGirdi(w), "100"); }],
    ["ode enter", (w) => enter(w, odeGirdi(w))],
    ["sil", (w) => click(w, dugme(w, "Sil", 0, true))],
    ["ilk borc", (w) => click(w, w.document.querySelector(".fade-in > div:nth-child(2) > button"))],
    ["duzenle + sifirla", (w) => click(w, dugme(w, "Düzenle", 0, true))],
    ["sifirla", (w) => click(w, dugme(w, "Borcu Sıfırla", 0, true))],
    ["duzenle kapat ac", (w) => { click(w, dugme(w, "Düzenle", 0, true)); }],
    ["kapat", (w) => click(w, dugme(w, "✕", 0, true))],
  ]);

  await senaryo("borc ingilizce + dolar", { search: "?tab=borc", storage: { pk_lang: "en", pk_cur: "USD" } }, [
    ["monthly", (w) => yaz(w, ph(w, "Monthly Payment") || w.document.querySelectorAll(".glass input")[w.document.querySelectorAll(".glass input").length - 1], "1234.5")],
    ["pay", (w) => yaz(w, odeGirdi(w), "99.99")],
    ["pay click", (w) => click(w, odeGirdi(w).nextElementSibling)],
    ["edit", (w) => click(w, dugme(w, "Edit", 0, true))],
  ]);

  /* ---- Butce sekmesi (v13.4) ---- */
  const limitDugme = (w, n) => Array.from(w.document.querySelectorAll("button")).filter((b) => b.style.padding === "4px 9px")[n];
  const gecmisSatir = (w, n) => Array.from(w.document.querySelectorAll("div")).filter((d) => d.style.padding === "6px 8px")[n];
  const gelirTutar = (w) => w.document.querySelector('.glass input[inputmode="decimal"]');
  await senaryo("butce sekmesi", { search: "?tab=butce" }, [
    ["gelir formu", (w) => click(w, dugme(w, "+ Ekle", 0, true))],
    ["gelir kategori", (w) => click(w, gelirTutar(w).parentElement.previousElementSibling.children[1])],
    ["gelir tutar", (w) => yaz(w, gelirTutar(w), "2.750,25")],
    ["gelir not", (w) => yaz(w, girdi(w, "Not (opsiyonel)"), "Prim")],
    ["gelir enter", (w) => enter(w, girdi(w, "Not (opsiyonel)"))],
    ["gelir sil", (w) => click(w, dugme(w, "×", 0, true))],
    ["onceki ay", (w) => click(w, dugme(w, "◀", 0, true))],
    ["onceki ay 2", (w) => click(w, dugme(w, "◀", 0, true))],
    ["gecmis satiri", (w) => click(w, gecmisSatir(w, 1))],
    ["sonraki ay", (w) => click(w, dugme(w, "▶", 0, true))],
    ["sonraki ay 2", (w) => click(w, dugme(w, "▶", 0, true))],
    ["sonraki ay (son)", (w) => click(w, dugme(w, "▶", 0, true))],
    ["form ac + iptal", (w) => click(w, dugme(w, "+ Ekle", 0, true))],
    ["iptal", (w) => click(w, dugme(w, "İptal", 0, true))],
    ["hedef duzenle", (w) => click(w, dugme(w, "Düzenle", 0, true))],
    ["hedef ad", (w) => yaz(w, girdi(w, "Hedef adı (ör. Tatil, Araba)"), "Araba")],
    ["hedef tutar", (w) => yaz(w, girdi(w, "Hedef adı (ör. Tatil, Araba)").nextElementSibling.querySelector("input"), "3000")],
    ["hedef enter", (w) => enter(w, girdi(w, "Hedef adı (ör. Tatil, Araba)"))],
    ["hedef sifir", (w) => click(w, dugme(w, "Düzenle", 0, true))],
    ["hedef 0", (w) => yaz(w, girdi(w, "Hedef adı (ör. Tatil, Araba)").nextElementSibling.querySelector("input"), "0")],
    ["hedef kaydet", (w) => click(w, girdi(w, "Hedef adı (ör. Tatil, Araba)").nextElementSibling.querySelector("button"))],
    ["limit duzenle", (w) => click(w, limitDugme(w, 0))],
    ["limit yaz", (w) => yaz(w, limitDugme(w, 0).parentElement.nextElementSibling.querySelector("input"), "500")],
    ["limit enter", (w) => enter(w, limitDugme(w, 0).parentElement.nextElementSibling.querySelector("input"))],
    ["limitsiz kategori", (w) => click(w, Array.from(w.document.querySelectorAll("button")).find((b) => b.textContent.trim() === "Limit"))],
    ["limit yaz 2", (w) => yaz(w, w.document.querySelector('input[placeholder="Limit"]'), "100")],
    ["limit kaydet", (w) => click(w, w.document.querySelector('input[placeholder="Limit"]').nextElementSibling)],
    ["limit kaldir ac", (w) => click(w, limitDugme(w, 1))],
    ["limit kaldir", (w) => click(w, dugme(w, "🗑️", 0, true))],
    ["profil ac", (w) => click(w, dugme(w, "+ Yeni Profil", 0, true))],
    ["profil ad", (w) => yaz(w, girdi(w, "Profil adı"), "Sıkı Ay")],
    ["profil kaydet", (w) => click(w, dugme(w, "Profili Kaydet", 0, true))],
    ["limit degistir", (w) => click(w, limitDugme(w, 2))],
    ["profil yukle", (w) => click(w, dugme(w, "Yükle", 0, true))],
    ["profil sil", (w) => click(w, Array.from(w.document.querySelectorAll("button")).filter((b) => b.textContent.trim() === "×").pop())],
  ]);

  await senaryo("butce ingilizce + dolar", { search: "?tab=butce", storage: { pk_lang: "en", pk_cur: "USD" } }, [
    ["add income", (w) => click(w, dugme(w, "+ Add", 0, true))],
    ["amount", (w) => yaz(w, gelirTutar(w), "1200.5")],
    ["save", (w) => enter(w, gelirTutar(w))],
    ["prev", (w) => click(w, dugme(w, "◀", 0, true))],
    ["goal", (w) => click(w, dugme(w, "Edit", 0, true))],
    ["new profile", (w) => click(w, dugme(w, "+ New Profile", 0, true))],
  ]);

  /* ---- Ozet sekmesi (v13.5: ust bolum Rust'ta, grafikler yuvada) ---- */
  await senaryo("ozet sekmesi", { search: "?tab=ozet" }, [
    ["prompt goster", (w) => click(w, dugme(w, "Promptu Gör", 0, true))],
    ["yorumu yenile", (w) => click(w, dugme(w, "Yorumu Yenile", 0, true))],
    ["not kaydet", (w) => click(w, dugme(w, "Not Olarak Kaydet", 0, true))],
    ["not kaydet 2", (w) => click(w, dugme(w, "Not Olarak Kaydet", 0, true))],
    ["not sil", (w) => click(w, dugme(w, "Sil", 0, true))],
    ["prompt gizle", (w) => click(w, dugme(w, "Promptu Gizle", 0, true))],
    ["onceki ay", (w) => click(w, dugme(w, "◀", 0, true))],
    ["onceki ay 2", (w) => click(w, dugme(w, "◀", 0, true))],
    ["onceki ay 3", (w) => click(w, dugme(w, "◀", 0, true))],
    ["sonraki ay", (w) => click(w, dugme(w, "▶", 0, true))],
    ["sonraki ay 2", (w) => click(w, dugme(w, "▶", 0, true))],
    ["sonraki ay 3", (w) => click(w, dugme(w, "▶", 0, true))],
    ["ai'ya sor", (w) => click(w, dugme(w, "💬 AI'ya Sor", 0, true))],
  ]);

  await senaryo("ozet ingilizce + dolar", { search: "?tab=ozet", storage: { pk_lang: "en", pk_cur: "USD" } }, [
    ["show prompt", (w) => click(w, dugme(w, "Show Prompt", 0, true))],
    ["save note", (w) => click(w, dugme(w, "Save as Note", 0, true))],
    ["prev", (w) => click(w, dugme(w, "◀", 0, true))],
  ]);

  /* ---- Ozet grafikleri (v13.6): buyuk harcama -> negatif net, "K" etiketleri, dikkat ceken harcama ---- */
  await senaryo("ozet grafikleri", {}, [
    ["buyuk tutar", (w) => yaz(w, tutar(w), "123.456,78")],
    ["kategori", (w) => click(w, w.document.querySelectorAll(".cat-pill")[4])],
    ["ekle", (w) => click(w, w.document.querySelector(".btn-primary"))],
    ["onceki gun", (w) => click(w, dugme(w, "Dün", 0, true))],
    ["kucuk tutar", (w) => yaz(w, tutar(w), "0,5")],
    ["ekle 2", (w) => click(w, w.document.querySelector(".btn-primary"))],
    ["ozet sekmesi", (w) => click(w, Array.from(w.document.querySelectorAll("button")).find((b) => (b.textContent || "").indexOf("Özet") !== -1 && b.textContent.length < 12))],
    ["onceki ay", (w) => click(w, dugme(w, "◀", 0, true))],
    ["sonraki ay", (w) => click(w, dugme(w, "▶", 0, true))],
    ["borc sekmesi", (w) => click(w, Array.from(w.document.querySelectorAll("button")).find((b) => (b.textContent || "").indexOf("Borçlar") !== -1 && b.textContent.length < 14))],
    ["odeme", (w) => yaz(w, w.document.querySelector('input[inputmode="decimal"][style*="font-size: 15px"]'), "2500")],
    ["ode", (w) => enter(w, w.document.querySelector('input[inputmode="decimal"][style*="font-size: 15px"]'))],
    ["ozet tekrar", (w) => click(w, Array.from(w.document.querySelectorAll("button")).find((b) => (b.textContent || "").indexOf("Özet") !== -1 && b.textContent.length < 12))],
  ]);

  /* ---- Uygulama kabugu (v13.7): baslik, demo uyarisi, geri al, sekme cubugu ---- */
  const sekmeDugme = (w, ad) => Array.from(w.document.querySelectorAll("button.tab-btn")).find((b) => (b.textContent || "").indexOf(ad) !== -1);
  await senaryo("uygulama kabugu", {}, [
    ["tema", (w) => click(w, dugme(w, "🌙", 0, true))],
    ["ayarlar ac", (w) => click(w, dugme(w, "⚙️", 0, true))],
    ["dil bolumu", (w) => click(w, dugme(w, "Dil"))],
    ["ingilizce", (w) => click(w, dugme(w, "🇬🇧 English", 0, true))],
    ["turkce", (w) => click(w, dugme(w, "🇹🇷 Türkçe", 0, true))],
    ["ayarlar kapat", (w) => click(w, dugme(w, "⚙️", 0, true))],
    ["harcama sil", (w) => click(w, w.document.querySelectorAll(".exp-row button")[2])],
    ["geri al", (w) => click(w, dugme(w, "Geri Al", 0, true))],
    ["harcama sil 2", (w) => click(w, w.document.querySelectorAll(".exp-row button")[2])],
    ["borc sekmesi", (w) => click(w, sekmeDugme(w, "Borçlar"))],
    ["butce sekmesi", (w) => click(w, sekmeDugme(w, "Bütçe"))],
    ["ozet sekmesi", (w) => click(w, sekmeDugme(w, "Özet"))],
    ["harcama sekmesi", (w) => click(w, sekmeDugme(w, "Harcama"))],
    ["demo temizle", (w) => click(w, dugme(w, "Temizle", 0, true))],
    ["tema geri", (w) => click(w, dugme(w, "☀️", 0, true))],
  ]);

  /* ---- AI pencereleri (v13.8): ag sahte (fetch), iki pencerede ayni yanit ---- */
  const aiYanit = (metin) => () => Promise.resolve({ ok: true, status: 200,
    text: async () => JSON.stringify({ choices: [{ message: { content: metin } }] }),
    json: async () => ({ choices: [{ message: { content: metin } }] }) });
  const aiHata = () => Promise.resolve({ ok: false, status: 401,
    text: async () => JSON.stringify({ error: { message: "Authentication Fails" } }),
    json: async () => ({ error: { message: "Authentication Fails" } }) });
  const soruKutusu = (w) => w.document.querySelector("textarea");
  await senaryo("ai pencereleri", { storage: { pk_ai_key: "sk-test-1234567890" }, fetch: aiYanit("Bu ay market harcaman yüksek.\nAbonelikleri gözden geçir.") }, [
    ["tutar", (w) => yaz(w, tutar(w), "750")],
    ["on kontrol", (w) => click(w, dugme(w, "Akıl Danış"))],
    ["bekle", () => {}],
    ["bekle 2", () => {}],
    ["vazgec", (w) => click(w, dugme(w, "Vazgeçtim", 0, true))],
    ["on kontrol 2", (w) => click(w, dugme(w, "Akıl Danış"))],
    ["bekle 3", () => {}],
    ["yine de kaydet", (w) => click(w, dugme(w, "Yine de Kaydet", 0, true))],
    ["ozet", (w) => click(w, Array.from(w.document.querySelectorAll("button.tab-btn")).find((b) => b.textContent.indexOf("Özet") !== -1))],
    ["ai'ya sor", (w) => click(w, dugme(w, "💬 AI'ya Sor", 0, true))],
    ["soru yaz", (w) => { const t = soruKutusu(w); const set = Object.getOwnPropertyDescriptor(w.HTMLTextAreaElement.prototype, "value").set; set.call(t, "Market harcamam fazla mı?"); t.dispatchEvent(new w.Event("input", { bubbles: true })); }],
    ["gonder", (w) => click(w, dugme(w, "↑", 0, true))],
    ["bekle 4", () => {}],
    ["bekle 5", () => {}],
    ["yeni sohbet", (w) => click(w, dugme(w, "Yeni Sohbet"))],
    ["kapat", (w) => click(w, dugme(w, "×", 0, true))],
  ]);

  await senaryo("ai hata", { storage: { pk_ai_key: "sk-test-1234567890", pk_lang: "en" }, fetch: aiHata }, [
    ["amount", (w) => yaz(w, tutar(w), "120")],
    ["pre check", (w) => click(w, dugme(w, "Ask AI (Before"))],
    ["wait", () => {}],
    ["wait 2", () => {}],
    ["close", (w) => click(w, dugme(w, "×", 0, true))],
  ]);

  /* ---- Ayarlar paneli (v14.0): tum bolumler, Jev ayarlari dahil ---- */
  const sifre = (w, n) => w.document.querySelectorAll('input[type="password"]')[n || 0];
  const metinGirdi = (w, n) => w.document.querySelectorAll('.glass input.inp-field[type="text"]')[n || 0];
  const kutu = (w) => w.document.querySelector('input[type="checkbox"]');
  await senaryo("ayarlar paneli", {}, [
    ["ac", (w) => click(w, dugme(w, "⚙️", 0, true))],
    ["para birimi", (w) => click(w, dugme(w, "💱"))],
    ["euro", (w) => click(w, dugme(w, "EUR"))],
    ["lira", (w) => click(w, dugme(w, "TRY"))],
    ["veri", (w) => click(w, dugme(w, "💾"))],
    ["ai anahtari", (w) => click(w, dugme(w, "🔑"))],
    ["anahtar yaz", (w) => yaz(w, sifre(w), "deneme-anahtar")],
    ["oturum modu", (w) => click(w, dugme(w, "Sadece bu oturum"))],
    ["derin dusunme", (w) => click(w, kutu(w))],
    ["kaydet", (w) => click(w, dugme(w, "Kaydet", 0, true))],
    ["sil", (w) => click(w, dugme(w, "Sil", 0, true))],
    ["cihaz modu", (w) => click(w, dugme(w, "Bu cihazda hatırla"))],
    ["drive", (w) => click(w, dugme(w, "☁️"))],
    ["url yaz", (w) => yaz(w, metinGirdi(w, 0), "https://script.google.com/macros/s/test/exec")],
    ["kisa token", (w) => yaz(w, metinGirdi(w, 1), "abc")],
    ["uzun token", (w) => yaz(w, metinGirdi(w, 1), "abcdefghijklmnopqrstuvwxyz0123456789")],
    ["drive test", (w) => click(w, dugme(w, "📡 Test", 0, true))],
    ["bekle", () => {}],
    ["bildirim", (w) => click(w, dugme(w, "🔔"))],
    ["bildirim ac", (w) => click(w, w.document.querySelector(".fade-in .fade-in button") || dugme(w, "Bildirim"))],
    ["bekle 2", () => {}],
    ["kasa", (w) => click(w, dugme(w, "🔒"))],
    ["parola degistir ac", (w) => click(w, w.document.querySelector(".fade-in .fade-in button"))],
    ["parola 1", (w) => yaz(w, sifre(w, 0), "uzun-bir-parola-1")],
    ["parola 2", (w) => yaz(w, sifre(w, 1), "uzun-bir-parola-2")],
    ["vazgec", (w) => click(w, dugme(w, "İptal", 0, true) || Array.from(w.document.querySelectorAll(".fade-in .fade-in button")).pop())],
    ["dil", (w) => click(w, dugme(w, "🌐"))],
    ["ingilizce", (w) => click(w, dugme(w, "🇬🇧 English", 1, true) || dugme(w, "🇬🇧 English", 0, true))],
    ["kapat bolum", (w) => click(w, dugme(w, "🌐"))],
  ]);
  await senaryo("ayarlar jev", {}, [
    ["ac", (w) => click(w, dugme(w, "⚙️", 0, true))],
    ["jev", (w) => click(w, dugme(w, "Jev (System One)"))],
    ["saglayici 2", (w) => { const l = Array.from(w.document.querySelectorAll(".fade-in .fade-in div[style*='flex-wrap'] button")); click(w, l[1] || l[0]); }],
    ["saglayici 1", (w) => { const l = Array.from(w.document.querySelectorAll(".fade-in .fade-in div[style*='flex-wrap'] button")); click(w, l[0]); }],
    ["model yaz", (w) => yaz(w, metinGirdi(w, 0), "typesafe/jev-9.99")],
    ["uygula", (w) => click(w, dugme(w, "Uygula", 0, true))],
    ["geri al", (w) => click(w, dugme(w, "↺", 0, true))],
    ["anahtar yaz", (w) => yaz(w, sifre(w), "sk-or-v1-deneme")],
    ["oturum", (w) => click(w, dugme(w, "Sadece bu oturum", 0, true))],
    ["kaydet", (w) => click(w, dugme(w, "Kaydet", 0, true))],
    ["sadece yerel", (w) => click(w, dugme(w, "sadece yerel", 0, true))],
    ["sadece api", (w) => click(w, dugme(w, "sadece Jev API", 0, true))],
    ["proxy", (w) => click(w, dugme(w, "Apps Script proxy", 0, true))],
    ["dogrudan", (w) => click(w, dugme(w, "dogrudan (api.typesafe.ai)", 0, true))],
    ["test", (w) => click(w, dugme(w, "📡 Test", 0, true))],
    ["bekle", () => {}],
    ["bekle 2", () => {}],
    ["oz test", (w) => click(w, dugme(w, "🧪 Yerel cekirdek testi", 0, true))],
    ["oz test gizle", (w) => click(w, dugme(w, "Kendi kendini testi gizle", 0, true))],
    ["anahtar sil", (w) => click(w, dugme(w, "Sil", 0, true))],
    ["auto", (w) => click(w, dugme(w, "auto (yerel + yukseltme)", 0, true))],
  ]);
  await senaryo("ayarlar ingilizce", { storage: { pk_lang: "en", pk_cur: "USD", pk_ai_key: "sk-test-1234567890" } }, [
    ["open", (w) => click(w, dugme(w, "⚙️", 0, true))],
    ["ai key", (w) => click(w, dugme(w, "🔑"))],
    ["remove", (w) => click(w, dugme(w, "Remove", 0, true))],
    ["jev", (w) => click(w, dugme(w, "Jev (System One)"))],
    ["self test", (w) => click(w, dugme(w, "🧪 Local core self-test", 0, true))],
    ["pin", (w) => click(w, dugme(w, "🔒"))],
  ]);

  /* ---- Jev panelleri (v13.9): risk kapisi, kategori onerisi, ozet anomali karti ---- */
  const notGirdi = (w) => girdi(w, "Not ekle (isteğe bağlı)") || girdi(w, "Add a note (optional)") || w.document.querySelectorAll("input.inp-field")[0];
  await senaryo("jev kapisi + oneri", {}, [
    ["kucuk tutar", (w) => yaz(w, tutar(w), "40")],
    ["buyuk tutar", (w) => yaz(w, tutar(w), "9000")],
    ["kategori sec", (w) => click(w, w.document.querySelectorAll(".cat-pill")[1])],
    ["orta tutar", (w) => yaz(w, tutar(w), "1450,75")],
    ["not yaz", (w) => yaz(w, notGirdi(w), "migros market 250 tl")],
    ["doldur", (w) => click(w, dugme(w, "Doldur", 0, true))],
    ["belirsiz not", (w) => yaz(w, notGirdi(w), "xq 12")],
    ["not sil", (w) => yaz(w, notGirdi(w), "")],
    ["tutar sil", (w) => yaz(w, tutar(w), "")],
  ]);
  await senaryo("jev ingilizce + dolar", { storage: { pk_lang: "en", pk_cur: "USD" } }, [
    ["amount", (w) => yaz(w, tutar(w), "9000")],
    ["note", (w) => yaz(w, notGirdi(w), "uber taxi 35")],
    ["fill", (w) => click(w, dugme(w, "Fill", 0, true))],
  ]);

  const demoPencere = await boot({ simdi: SIMDI, tohum: 7, confirmAnswer: true });
  const anomaliDepo = (dil) => {
    const d = demoPencere.sampleDemo();
    const c = d.categories;
    d.jevAnomalies = [
      { id: "a1", kind: "cat_daily_spike", categoryId: c[0].id, severity: "high", score: 3.4, data: { today: 1850, typical: 420.5 } },
      { id: "a2", kind: "freq_spike", categoryId: c[1].id, severity: "medium", pValue: 0.012, data: { todayCount: 5, expected: 1.2 } },
      { id: "a3", kind: "amount_outlier", categoryId: "yok", severity: "high", data: { note: "TV", amount: 12500, typical: 900 } },
      { id: "a4", kind: "silent_recurring", categoryId: c[2].id, severity: "info", data: { note: "Spotify", amount: 59.99, months: 4 } },
      { id: "a5", kind: "mom_shift", categoryId: c[3].id, severity: "medium", pValue: 0.03, data: { thisMonthDailyAvg: 210, lastMonthDailyAvg: 120 } },
    ];
    const o = { para_kontrol_demo_v2: JSON.stringify(d), pk_ai_key: "sk-test-1234567890" };
    if (dil) o.pk_lang = dil;
    return o;
  };
  await senaryo("jev anomali karti", { search: "?tab=ozet", storage: anomaliDepo(), fetch: aiYanit("Market harcaması bugün yüksek.") }, [
    ["gordum", (w) => click(w, dugme(w, "Gordum", 0, true))],
    ["gordum 2", (w) => click(w, dugme(w, "Gordum", 1, true))],
    ["deepseek'e sor", (w) => click(w, dugme(w, "DeepSeek'e sor", 0, true))],
    ["bekle", () => {}],
    ["bekle 2", () => {}],
    ["kapat", (w) => click(w, dugme(w, "×", 0, true))],
    ["tumunu temizle", (w) => click(w, dugme(w, "Tumunu temizle", 0, true))],
  ]);
  await senaryo("jev anomali ingilizce", { search: "?tab=ozet", storage: anomaliDepo("en"), fetch: aiYanit("ok") }, [
    ["dismiss", (w) => click(w, dugme(w, "Dismiss", 2, true))],
    ["rescan", (w) => click(w, w.document.querySelector('button[title="Rescan"]'))],
  ]);
  demoPencere.close();

  s.done();
})().catch((e) => { console.error(e); process.exit(1); });

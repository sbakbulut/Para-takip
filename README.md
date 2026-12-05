# Para Kontrol (Para-takip)

Kişisel harcama / gelir / borç takip uygulaması. **Tek dosya** (`index.html`), kurulum gerekmez, veriler yalnızca tarayıcıda (`localStorage`) durur.

- **Canlı:** https://sbakbulut.github.io/Para-takip/
- **Sürüm:** `v14.2` (sürüm numarası tek yerde: `index.html` içindeki `APP_VERSION` sabiti)
- **Testler:** `npm ci && npm test` — 443 kontrol, jsdom, ağ erişimi gerekmez (bkz. [Testler](#testler))

## Yerel AI taslağı ve yıllık özet Rust'ta (v14.2)

- **Yerel AI taslağı** (`monthlyAiDraftSafe`: başlık, özet, maddeler, aksiyonlar; 3 ton × 2 dil):
  `PK.cagir("aiTaslak", ...)` (`turet::ai_taslak`). Para metni (`Intl`) JS'te biçimlenip verilir.
- **Yıllık özet** (`annualData`) artık `turet` çıktısında.
- **Ölü kod silindi:** `monthlyAiDraft` ve `monthlyAiPrompt` hiçbir yerde kullanılmıyordu
  (yalnız "Safe" sürümleri kullanılıyor).
- **Eşdeğerlik:** eski gövdeler `index.html`'den betikle (değiştirilmeden) `tests/eski-turet.js`'e
  kopyalandı; `test-turet.js` taslağı ~2.600 dolu girdide (3 ton × 2 dil, ayırt edici sahte `f()`),
  yıllık özeti 1500 durumda birebir karşılaştırır.

## Türetilmiş veriler Rust'ta (v14.1)

`App` içindeki hesap `useMemo`'ları tek bir Rust çağrısında: `PK.cagir("turet", [S, cats, seçenek])`
(`cekirdek/src/turet.rs`). `S` ya da seçim (ay, gün, gelir ayı) değişince bir kez hesaplanır.

- Rust'ta: ay/gün/bugün toplamları (`tM`, `tSe`, `tT`), kategori ve gün toplamları (`cTo`, `eDs`),
  bugün en çok kategori, aylık içgörüler (`monthlyInsights`), AI girdisi (`monthlyAiInput`),
  gelirler (`mIn`, `cIn`, `incMKval`), bu ay harcama (`cSp`), toplam borç (`tD`), 6 aylık
  karşılaştırma (`mComp`), nakit akışı, bütçe uyarısı.
- JS'te kalan: harcama listeleri (`mEx`, `sEx`, `incMKEntries`, arama sonucu `filteredExp`;
  düzenleme için nesne kimliği), ay listeleri (`avM`, `incHistMonths`), AI istem metni
  (`JSON.stringify` sayı biçimi JS'e özgü).
- **Eşdeğerlik:** `tests/test-turet.js`, 1500 rastgele durumda 16 alanı eski hesapla
  (`tests/eski-turet.js`) `JSON.stringify` ile **birebir** karşılaştırır (anahtar ve toplama sırası
  dahil, tolerans yok). Ayrıca 47 arayüz senaryosu değişmeden geçer.

## Ayarlar paneli Rust'ta (v14.0) — arayüz ağacının tamamı Rust'ta

Ayarlar paneli (dil, para birimi, veri, DeepSeek anahtarı, Jev, Drive senkron, bildirim, kasa
parolası) ve Jev ayar bölümü Rust'ta (`cekirdek/src/gorunum/ayarlar.rs`). Böylece `index.html`
içinde **hiç htm şablonu kalmadı**: htm CDN etiketi ve `html` bağlaması kaldırıldı. React yalnız
Rust'un ürettiği sanal ağacı çizer.

- JS'te kalanlar: durum (`useState`), yan etkiler, ağ (DeepSeek, Jev API, Drive), dosya içe/dışa
  aktarma, WebCrypto kasa, `Intl` biçimleri (saat metni modelde hazırlanır).
- `tests/harness.js`: htm etiketi artık isteğe bağlı (yalnız eski referans dosyada var).
- **Eşdeğerlik:** 3 yeni senaryo: tüm bölümler (para birimi, anahtar kaydet/sil, derin düşünme,
  Drive URL/token uyarısı + test, bildirim, kasa parolası formu, dil), Jev ayarları (sağlayıcı,
  model slug uygula/geri al, anahtar, çalışma modu, taşıma, 📡 Test teşhis kutusu, öz test),
  İngilizce. Jev "Son çağrı" satırındaki gerçek gecikme (ms) karşılaştırmada eşitlenir.
- Kapsam dışı: Jev test yanıt satırları ("güven %") yalnız gerçek bir Jev API yanıtında görünür.

## Jev panelleri Rust'ta (v13.9)

Üç Jev paneli Rust'ta (`cekirdek/src/gorunum/jev.rs`):

- **Anlık risk kapısı** (tutar alanının altı): risk düzeyi, kaynak/güven etiketi, bütçe çubuğu,
  sebep satırları (`jevReasonLines` artık Rust'ta).
- **Kategori önerisi** (not alanının üstü): "Doldur" ve "↻ Jev API" düğmeleri.
- **Özet anomali kartı**: en çok 4 satır, "DeepSeek'e sor", "Gördüm", "↻", "Tümünü temizle".
  Anomali metinleri (`jevAnomalyText`, `Intl` kullanır) JS modelinde hazırlanır.
- Yeni yardımcı: `js::to_fixed` (JS `toFixed` ile birebir; kesin ondalık açılım + yarım yukarı).
- **Eşdeğerlik:** 4 yeni senaryo: kapı (küçük/büyük/orta tutar), öneri + Doldur, İngilizce + dolar,
  anomali kartı (5 sahte anomali: gördüm, DeepSeek'e sor + sahte yanıt, tümünü temizle, yeniden tara).

## AI pencereleri Rust'ta (v13.8)

"AI'a Sor" sohbeti ve harcama öncesi "Akıl Danışma" penceresi Rust'ta (`cekirdek/src/gorunum/ai.rs`).
Ağ çağrıları (DeepSeek), odak/kaydırma ve Enter ile gönderme JS işleyicilerinde kalır.

- **Eşdeğerlik:** 2 yeni senaryo, sahte `fetch` ile (iki pencere aynı yanıtı alır): ön kontrol →
  karar → vazgeç / yine de kaydet; sohbet → yanıt → yeni sohbet; İngilizce 401 hata yolu.

## Uygulama kabuğu Rust'ta (v13.7)

`App` artık `pkCiz("kabuk", ...)` döner (`cekirdek/src/gorunum/kabuk.rs`): başlık (tarih, Drive
senkron rozeti, tema düğmesi), demo uyarısı, 3 özet kartı, "bugün en çok" satırı, geri al bildirimi
ve alt sekme çubuğu (bütçe/anomali rozetleri).

- JS yuvaları: `ayarlar` (ayarlar paneli), `aiAsk` / `aiPre` (AI pencereleri) ve dört sekme.
- Her sekme kendi konumunda kalır (eski yapı). Tek bir ortak konum kullanılınca React, sekme
  değişiminde eski sekmenin DOM'unu yeniden kullanıyordu (stil sırası değişti, `fade-in` animasyonu
  tekrar oynamazdı); eşdeğerlik testi bunu yakaladı.
- **Eşdeğerlik:** yeni senaryo: tema, ayarlar (dil), harcama sil + geri al, sekme geçişleri, demo
  temizle. Sürüm metni (`Para Kontrol vX`) karşılaştırmada eşitlenir.

## Özet grafikleri Rust'ta (v13.6) — dört sekmenin tamamı Rust görünümünde

Özet sekmesinin kalan bölümleri de Rust'ta: nakit akışı (SVG çubuk), kategori halkası (SVG),
günlük trend (SVG çizgi + alan), aylık karşılaştırma (SVG), yıllık özet ve borç durumu.
`ozetGrafik` JS yuvası kaldırıldı. Artık **Harcama, Borçlar, Bütçe ve Özet** sekmelerinin tüm
HTML ağacı Rust'ta üretilir.

- SVG koordinatları JS ile aynı işlem sırasıyla hesaplanır; sayılar JSON sayısı olarak gider ve
  React `String(n)` ile yazar (çıktı birebir aynı). `Math.round` = `floor(x + 0.5)`.
- Yeni özel nesne: `{"$f": n, "p": 0}` → `f(n).split(" ")[0]` (halka ortasındaki tutar).
- **Eşdeğerlik:** yeni senaryo: büyük harcama (negatif net, "K" etiketleri, dikkat çeken
  harcama metni), sekme geçişi, borç ödemesi sonrası borç durumu.
- WASM 640 KB (gzip ~205 KB).

## Özet sekmesi (bölüm 1) Rust'ta (v13.5)

**📈 Özet** sekmesinin üst bölümü Rust'ta üretilir (`cekirdek/src/gorunum/ozet.rs`): ay gezinme,
4 özet kartı, canlı AI paneli, Akıllı Özet (4 içgörü metni), AI taslak kartı (öne çıkanlar, ilk
adımlar, prompt, kayıtlı notlar) ve günlük limit kartı.

- Akıllı Özet metinleri (artış/azalış, kategori hareketi, dikkat çeken harcama, ilk öneri) Rust'ta
  kurulur; para ve sayı biçimi `$f` / `$y` ile JS'te kalır.
- Tarih/saat metinleri (`toLocaleTimeString`, `toLocaleString`) JS modelinden hazır gelir.
- Grafikler (nakit akışı, kategori halkası, günlük trend, aylık karşılaştırma), yıllık özet ve borç
  durumu şimdilik `ozetGrafik` yuvasında (JS, `React.Fragment`); v13.6'da taşınacak.
- **Eşdeğerlik:** 2 yeni senaryo (Türkçe 13 adım, İngilizce + USD): prompt göster/gizle, yorumu
  yenile, not kaydet/sil, ay gezinme, AI'ya Sor penceresi.
- **Kasa kayıt düzeltmesi:** art arda iki kayıtta (`sv`) şifreleme asenkron olduğundan eski kayıt
  yenisinden sonra bitip onun üstüne yazabiliyordu. Artık sıra sayacı var: yalnız en yeni kayıt yazar.
  `tests/test-category-order.js` son sıranın kasaya yazılmasını bekler (CI'de görülen yarış).

## Bütçe sekmesi görünümü Rust'ta (v13.4)

**📊 Bütçe** sekmesi Rust'ta üretilir (`cekirdek/src/gorunum/butce.rs`): gelir yönetimi (ay seçici,
gelir formu, gelir kalemleri, gelir geçmişi), birikim hedefi, kategori limitleri ve bütçe profilleri.
Tekrarlayan ödemeler bölümü bir yuva (`$s: "rec"`) ile Harcama sekmesindeki Rust görünümünü kullanır.

- JS'ten hazır gelen ortak değerler: `incMKlabel`, `incMKval`, `incMKEntries`, `incHistMonths`,
  `cTo`, `mComp[].net` (uygulama genelinde `useMemo`). Satır içi hesaplar (geçmiş ay toplamı,
  birikim yüzdesi, limit yüzdesi ve aşım rengi) Rust'ta.
- **Eşdeğerlik:** 2 yeni senaryo (Türkçe 35 adım, İngilizce + USD): gelir ekle/sil, ay gezinme,
  geçmiş satırı, hedef düzenle/sıfırla, limit ekle/aş/kaldır, profil kaydet/yükle/sil.

## Borç sekmesi görünümü Rust'ta (v13.3)

**💳 Borçlar** sekmesi de Rust'ta üretilir (`cekirdek/src/gorunum/borc.rs`): toplam borç kartı,
borç seçici, yeni borç formu, düzenleme / sıfırlama, ilerleme çubuğu, ödeme geçmişi ve geri ödeme
tahmini. Türetilmiş değerler (toplam borç, yüzde, kalan, ay sayısı) Rust'ta hesaplanır.

- Yeni özel nesneler: `$x` → `sayi.toFixed(n)`, `$y` → `sayi.toLocaleString(t("locale"), o)`
  (sayı biçimi JS'te kalır, `Intl` gibi).
- **Eşdeğerlik:** `tests/test-arayuz.js` 2 yeni senaryo (Türkçe 23 adım, İngilizce + USD):
  ödeme, borca ekleme, aylık ödeme hesabı, ad/toplam düzenleme, yeni borç, silme, sıfırlama.
  Her adımda DOM ve `localStorage` eski arayüzle birebir aynı.

## Harcama sekmesi görünümü Rust'ta (v13.2)

**💸 Harcama** sekmesinin HTML ağacı artık Rust'ta üretilir (`cekirdek/src/gorunum.rs`,
`cekirdek/src/gorunum/harcama.rs`). React yalnız çizer; durum (`useState`) ve yan etkiler JS'te kalır.

- **Biçim:** Rust bir "sanal ağaç" JSON'u döner: `["etiket", {özellikler}, çocuklar...]`.
  Özel nesneler: `$t` çeviri, `$f` para biçimi (`Intl`), `$k` metin birleştirme, `$l` anahtarlı liste,
  `$s` JS yuvası (Jev paneli), `$h` olay işleyicisi, `$r` React `ref`.
- **JS tarafı:** `pkGorunum` ağacı `React.createElement` çağrılarına çevirir; `pkHarcamaModel()`
  modeli, `pkH` işleyicileri verir. Eski `expRow` ve `recurringSection` gövdesi kaldırıldı.
- **Eşdeğerlik:** `tests/test-arayuz.js` eski arayüzü (`tests/eski-v13.1.html`, uygulamada yüklenmez)
  ve yenisini aynı sabit saat ve aynı `Math.random` tohumuyla açar. 6 senaryoda (ekleme, takvim + arama,
  satır düzenle/çoğalt/sil, kategori düzenleme, tekrarlayan ödemeler, İngilizce + USD) her adımdan sonra
  `#root` HTML'i ve `localStorage` birebir aynıdır; konsol hatası yoktur.
- **WASM boyutu:** sabit stil nesneleri JSON metni olarak tutulur (`sj` / `sjv`), `json!` makrosu yerine.
  WASM 482 KB. Birim testi tüm şablonların geçerli JSON olduğunu kontrol eder.
- v14.0 ile tüm arayüz ağacı Rust'ta (bkz. en üstteki bölüm). (her biri ayrı sürüm ve eşdeğerlik testiyle).

## Jev mantık katmanı Rust'ta (v13.0)

Jev'in **karar mantığı** da Rust/WASM çekirdeğine taşındı (`cekirdek/src/jev_mantik.rs`).
Arayüz ve davranış aynı; JS'te yalnız ince sarmalayıcılar kaldı.

| Fonksiyon | Görev |
|---|---|
| `jevNormalizeAnswers`, `jevParseLoose` | uzak yanıtı tipli doğrulama, güvenli JSON ayrıştırma |
| `jevExtractAmount`, `jevCleanNote` | serbest metinden tutar ve not (JS RegExp anlamı, UTF-16 indeks) |
| `jevHistoryStats`, `jevCategoryLogits`, `jevCategoryQuestions`, `jevCategorizeCompose` | kategori önerisi (Modül 2), sözlük `JEV_LEX` dahil |
| `jevKeywordHits`, `jevGateState`, `jevGateQuestions`, `jevComposeGateVerdict` | harcama risk kapısı (Modül 1) |
| yerleşik skorlayıcılar (`catPick`, `catReview`, `gate*`) | `jevRegisterScorer` ile JS kaydına Rust işlevi olarak bağlı |
| `jevDayList`, `jevDailySeries`, `jevScanAnomalies`, `jevAnomalyToPrompt` | arka plan anomali taraması (Modül 3), takvim aritmetiği dahil |

- JS'te kalanlar: `Date.now()` / `Date.parse` / `tdy()` (sarmalayıcı argüman olarak verir),
  `JEV_CONFIG` eşikleri (argüman), `jevAskLocal` / `jevAsk` düzenleyicileri, uzak (ağ) katman,
  `jevAnomalyText` (`Intl` para biçimi).
- **Eşdeğerlik:** `tests/test-cekirdek.js` 21 yeni karşılaştırma ile ~32.000 rastgele girdide
  Rust sonucunu eski JS koduyla (`tests/eski-jev-mantik.js`, `index.html`'den aynen kopya,
  uygulamada yüklenmez) karşılaştırır; uygulama sarmalayıcıları (`w.jevX`) üzerinden çağrılır.
  Anomali taramasında 7 anomali türünün hepsi üretilir: hepsi aynı.
- **v13.1 düzeltmesi:** anomali sıralamasında eski `(rank[x]||9)` ifadesi `high` (0) için 9 verdiği
  için en önemli uyarılar listenin sonuna düşüyordu. Artık sıra `high → warn → info`; test,
  her rastgele taramada sıranın bozulmadığını kontrol eder.
- WASM 376 KB (gzip ~140 KB).

## Rust/WebAssembly çekirdek (v12.9)

Hesaplama çekirdeği Rust'a taşındı ve WebAssembly olarak `index.html` içine gömüldü. Uygulama hâlâ
**tek dosya** ve kurulumsuz; GitHub Pages'te aynı şekilde açılır.

| Katman | Dil | Neden |
|---|---|---|
| `parseNum`, ay/tarih yardımcıları | Rust/WASM | saf hesap |
| Drive verisi temizliği (`sanitizeRemote`, `s*`), veri kaybı koruması (`stateRecordCount`, `drivePushBlocked`, `remoteSuspicious`) | Rust/WASM | güvenlik sınırı |
| Jev yerel çekirdeği: istatistik (`jevErr` … `jevWelch`), `jevSoftmax`, `jevLocalAnswer`, `jevNorm`, `jevTokens` | Rust/WASM | saf hesap |
| Arayüz ağacı (tüm sekmeler, kabuk, AI pencereleri, Jev panelleri, ayarlar) | Rust/WASM | `cekirdek/src/gorunum/` |
| React ile çizim, durum, para birimi biçimi (`Intl`), kasa şifrelemesi (WebCrypto), ağ | JavaScript | tarayıcı API'si |

- Kaynak: `cekirdek/` (Rust 1.97, bağımlılık: `serde_json`). Derleme ve gömme: `cekirdek/derle.sh`
  (`rustup target add wasm32-unknown-unknown` gerekir). WASM 256 KB (gzip ~100 KB).
- JS tarafında fonksiyon adları aynı kaldı; her biri `PK.cagir("<ad>", [...])` sarmalayıcısıdır.
  Değerler JSON ile taşınır; `undefined`, `NaN` ve `Infinity` nöbetçi nesnelerle korunur.
- WASM tarayıcıda async derlenir (Chrome ana iş parçacığında 4 KB üstü senkron derlemeye izin vermez);
  uygulama `pkCekirdekHazir` sözü çözülünce başlar.
- **Eşdeğerlik:** `tests/test-cekirdek.js`, 37 fonksiyonu ~45.000 rastgele girdide eski JS uygulamasıyla
  (`tests/eski-cekirdek.js`, uygulamada yüklenmez) karşılaştırır: hepsi aynı.
- CI: `cargo fmt/clippy/test` + `derle.sh --denetle` (gömülü WASM kaynakla aynı mı; derleme
  dizinden bağımsız, aynı baytı üretir).
- Bilinçli fark: UTF-16 sınırında ikiye bölünen emoji (yalnız 8 karakterlik ikon sınırında olabilir)
  yarım vekil karakter bırakmak yerine tamamen düşürülür.

## Boş yerel veri uzağı ezmiyor (v12.8)

Drive senkronunda **veri kaybı koruması**: yerelde hiç kayıt yokken (yeni profil, temizlenmiş tarayıcı
deposu ya da yanlışlıkla açılan eski bir yerel kopya) otomatik `put` artık **yapılmaz** — böylece uzağa
yazılmış dolu veri boş bir durumla ezilemez.

- `drivePushBlocked(state, force)` + `stateRecordCount(state)`: harcama, gelir kaydı, aylık gelir,
  borç (tutar/ödeme), bütçe, şablon, tekrarlayan ödeme, bütçe profili ve tasarruf hedefi sayılır;
  toplam **0** ise yazma engellenir.
- Engellendiğinde senkron durumu "Beklemede" kalır ve bildirim çıkar: *"Yerel veri boş — uzağa
  yazılmadı (veri kaybı koruması)."*
- **Kullanıcının açık eylemi üstündür:** Ayarlar → ☁️ Drive Senkron'daki **"Yereli gönder"** butonu
  `drivePush(true)` ile korumayı atlar (ör. tüm kayıtları bilinçli sildiysen uzak taraf da sıfırlanır).
- Uzak veri zaten boşsa davranış değişmez.

İlgili test: `tests/test-sync.js` bölüm 10 (11 kontrol) — kayıt sayacı, boş/dolu durum ayrımı,
`force` ile açık onay ve `drivePush`'ın korumayı gerçekten çağırdığı.

```
== test.js:               ALL PASS  98/98
== test-sync.js:          ALL PASS  75/75
== test-jev.js:           ALL PASS  104/104
== test-category-order.js: ALL PASS  34/34
== test-cekirdek.js:      ALL PASS  65/65
== test-turet.js:         ALL PASS  18/18
== test-arayuz.js:        ALL PASS  47/47
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 443 kontrol, 0 hata
```

## Sesli sohbet kaldırıldı (v12.7)

**📈 Özet → DeepSeek V4.1 Flash Canlı Yorum** panelindeki **🎤 Sesli Sohbet** özelliği tamamen
kaldırıldı: panelde artık yalnızca **🪄 AI ile Yorumla** ve **💬 AI'ya Sor** butonları var.

Kaldırılanlar:
- Sesli sohbet butonu + tam ekran sesli sohbet modalı (Live modu, mikrofon butonu, dinliyor/Konuşuyor durumları)
- `SpeechRecognition` / `webkitSpeechRecognition` (mikrofon girişi) ve `speechSynthesis` (sesli okuma)
- Ses seçici (voiceURI listesi, `pk_voice_uri`) ve konuşma hızı ayarı (`pk_voice_speed`)
- `_voice*` yardımcıları, `voiceModal/voiceLive/voiceListening/voiceSpeaking` state'leri ve ilgili `useEffect`
- `tests/harness.js` içindeki `speechSynthesis` / `SpeechRecognition` stub'ları (artık gerekmiyor)

**Dokunulmayanlar** (diğer AI fonksiyonları aynen çalışır): `callDeepSeekAI()` ile aylık canlı yorum,
**AI'ya Sor** sohbet modalı, kaydetmeden önce **💡 Akıl Danışma** ve **🧠 Derin düşünme**; Jev
(yerel çekirdek + API) kararları ve kategori önerisi.

İlgili test: `tests/test.js` bölüm 11 (9 kontrol) — `index.html` ve render edilen arayüzde sesli sohbet
izi olmaması (`Sesli Sohbet`/`Voice Chat`, `speechSynthesis`, `SpeechRecognition`, `pk_voice_`,
`voiceClose`/`voiceToggle`, 🎤 butonu), AI panelinde 2 buton kalması ve konsol hatası olmaması.

### Ölçülen test sonucu (v12.7)

```
$ npm test
== test.js:               ALL PASS  98/98
== test-sync.js:          ALL PASS  65/65
== test-jev.js:           ALL PASS  104/104
== test-category-order.js: ALL PASS  34/34
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 302 kontrol, 0 hata
```

## Not alanı klavye açıkken erişilebilir (v12.6)

**✏️ Harcama** ekranında **Not ekle** alanı, kategori ızgarasının altından alınıp **tutar alanının hemen
altına** taşındı. Böylece klavye açıkken (tutar yazarken) not alanı ekranın görünür bandında kalır:
klavyeyi kapatıp aşağı inmek gerekmez, tutarı yazdıktan sonra doğrudan not alanına dokunup yazabilirsin.

- Form akışı: **tutar → anlık analiz şeridi → kategori önerisi (varsa) → not alanı → KATEGORİ → Ekle**
- Not alanı hâlâ `onKeyDown` = `quickSaveKey` taşır: klavyedeki **↵** ile de kaydedilir.
- Kategori önerisi şeridi not alanının **hemen üstünde** (v12.5 kuralı korunur), anlık analiz şeridi ise
  tutar alanının hemen altında (v12.4) — üçü birlikte klavye bölgesinde kalır.

İlgili test: `tests/test-jev.js` bölüm 16 (5 kontrol) — not alanının tutar alanından **sonra**,
KATEGORİ başlığından ve kategori ızgarasından **önce** gelmesi, tutar+not ile eklemenin kaydedilmesi,
konsol hatası olmaması.

### Ölçülen test sonucu (v12.6)

```
$ npm test
== test.js:               ALL PASS  89/89
== test-sync.js:          ALL PASS  65/65
== test-jev.js:           ALL PASS  104/104
== test-category-order.js: ALL PASS  34/34
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 293 kontrol, 0 hata
```

## Kategori önerisi de not alanının hemen üstünde (v12.5)

**✏️ Harcama → Not** alanına yazarken (`≥4` karakter) çıkan Jev kategori önerisi, artık not alanının
**hemen üstünde** kompakt bir şerit olarak durur: klavye açıkken not yazarken de ekranın dışında kalmaz,
"Doldur" butonu elinin altındadır.

- **Sol rozet**: `🪄` (emin) veya `🤔` (elle kontrol et — `requiresManualReview`)
- **Satır**: önerilen kategori (`🏠 Kira`), nottan çıkarılan tutar (`· 1.200 ₺`) ve güven yüzdesi (`· %48`)
- **Sağda**: `Doldur` (kategori + tutar + notu forma uygular) ve uzak motor açıkken `↻` (Jev API'ye tekrar sor)
- Renk kodu amber (elle kontrol) / mavi (normal) olarak korunur; yerel çekirdek 0 ms'de karar verir,
  Jev API açıksa 700 ms sonra öneri güncellenir.

İlgili test: `tests/test-jev.js` bölüm 15 (6 kontrol) — kartın not yazılınca görünmesi, not alanından
**önce** gelmesi, güven yüzdesi, `Doldur` butonunun tutar alanını doldurması, konsol hatası olmaması.

### Ölçülen test sonucu (v12.5)

```
$ npm test
== test.js:               ALL PASS  89/89
== test-sync.js:          ALL PASS  65/65
== test-jev.js:           ALL PASS  99/99
== test-category-order.js: ALL PASS  34/34
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 288 kontrol, 0 hata
```

## Anlık analiz artık tutar alanının hemen altında (v12.4)

**✏️ Harcama** ekranında tutar yazarken Jev'in anlık risk analizi, tutar alanının **hemen altında**
kompakt bir şerit olarak görünür. Eski kart formun altında (not alanının altında) durduğu için klavye
açıldığında ekran dışında kalıyordu; şerit artık harcama girerken her zaman görünür:

- **Sol rozet + risk başlığı**: `BUTCENI ASIYOR` (kırmızı) · `BUTCEYI ZORLUYOR` (amber) · `BUTCE ICINDE` (yeşil)
- **Sağ rozet**: kararın kaynağı (`yerel kural` / `jev`) ve varsa kalibre güven yüzdesi (örn. `jev 82%`)
- **Bütçe çubuğu** (bütçe tanımlıysa): bu harcamadan sonraki durum — `9.670 ₺ / 7.000 ₺` · `%138`
- **En fazla iki sebep satırı**: bütçe aşımı, ay sonu projeksiyonu, tekrarlayan ödeme, zorunlu olmayan harcama
- Karar hâlâ **tamamen yerel** ve render içinde hesaplanır (`jevRiskGateSync`): tıklama/ağ beklemesi yok,
  DeepSeek'in cevabı beklenmez. Analiz yalnızca tutar girildiğinde gösterilir; sessiz durumda gürültü yapmaz.

İlgili test: `tests/test-jev.js` bölüm 14 (8 kontrol) — kartın tutar girilince görünmesi, tutar alanından
sonra / kategori başlığından ve not alanından önce gelmesi, başlık ve kaynak rozetleri, konsol hatası olmaması.

### Ölçülen test sonucu (v12.4)

```
$ npm test
== test.js:               ALL PASS  89/89
== test-sync.js:          ALL PASS  65/65
== test-jev.js:           ALL PASS  93/93
== test-category-order.js: ALL PASS  34/34
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 282 kontrol, 0 hata
```

## Güvenlik sertleştirmesi (v12.3)

- Finans verileri cihazda ve Drive senkronunda AES-GCM-256 ile şifreli kasa zarflarında tutulur; anahtar PBKDF2-SHA-256 ile en az 12 karakterlik kasa parolasından türetilir.
- İlk gerçek kayıtta kasa parolası istenir. Parola unutulursa veriler kurtarılamaz; parola uygulamaya veya repoya yazılmaz.
- Uzak cihazda ilk senkron açılışında aynı kasa parolası istenir. Yanlış parola veya değiştirilmiş veri reddedilir.
- Drive URL'si yalnızca HTTPS Google Apps Script `/exec` adreslerini kabul eder; Apps Script protokolü rev **6**'dır ve hız limiti yalnızca başarılı kimlik doğrulamalı istekleri sayar.
- API anahtarları ayrı ayardır; bunlar cihaz depolamasında tutulur. Daha güvenli kullanım için oturum modunu veya Apps Script proxy'sini tercih et.

### Kategorileri elle sıralama (v12.3)

**✏️ Harcama → Kategori → ⚙️ Düzenle** listesindeki her satırın sağında **▲ / ▼** okları var.
Kategori bu oklarla bir üst/alt sıraya taşınır: sıralama otomatik bir puanlamayla değil, tamamen
senin seçiminle değişir (`state.categories` dizisi yeniden sıralanır). En üst satırın ▲'sı, en alt
satırın ▼'si devre dışıdır; uçlarda sıralama bozulmaz.

Yeni sıra uygulamanın her yerinde geçerlidir: harcama ekranındaki kategori seçici (`.cat-pill`),
arama filtresi, düzenleme listesi ve bütçe/özet kırılımları aynı diziyi kullanır. Sıra, kasa
zarfına (AES-GCM) yazıldığı için sayfa yenilendikten sonra da korunur. Demo veride sıralama yalnızca
oturumda kalır — demo veri bilerek diske yazılmaz.

İlgili test: `tests/test-category-order.js` (34 kontrol) — oklar/ipucu metni, uç kısıtları,
yukarı/aşağı taşıma, seçici + arama filtresi, kasa zarfına yazım, yenileme sonrası kalıcılık,
demo verinin diske yazılmaması ve İngilizce etiketler.

### Ölçülen test sonucu (v12.3)

```
$ npm test
== test.js:               ALL PASS  89/89
== test-sync.js:          ALL PASS  65/65
== test-jev.js:           ALL PASS  85/85
== test-category-order.js: ALL PASS  34/34
== test-runner.js:        ALL PASS  2/2

TAMAMI GECTI — 274 kontrol, 0 hata
```

## v12.2 — Test altyapısı + CI (ve README'nin gerçekle hizalanması)

Bu sürüm **uygulama davranışını değiştirmez**; deponun doğrulanabilirliğini kurar.

| # | Ne | Neden |
|---|---|---|
| 1 | `tests/` — gerçekten çalışan testler (`test.js`, `test-sync.js`, `test-jev.js`, `run.js`, `harness.js`) | v12.1'e kadar README testlerden bahsediyordu ama **dosyalar depoda yoktu**; `/tmp/smoke` gibi yerel bir klasöre işaret ediyordu, yani kimse doğrulayamıyordu |
| 2 | `gas/Code.gs` testleri **gerçekten çalıştırır** (vm + Apps Script taklidi) | Proxy'nin güvenlik iddiaları (POST-only, token yalnızca gövdede, SSRF kapalı beyaz liste, hız/boyut limiti) artık kanıtlanıyor |
| 3 | `.github/workflows/ci.yml` | Her push/PR'da sürüm+`<title>` uyumu, `node --check` ve tüm test paketi koşar (güncel: 282 kontrol; Pages doğrudan `main`'den yayınlandığı için tek kapı buydu) |
| 4 | `package.json` + `package-lock.json` | Testler `jsdom` ile; React/ReactDOM/htm **yerel** kopyalardan gömülür — testler CDN'e çıkmaz, çevrimdışı deterministiktir |
| 5 | `LICENSE` (MIT) | Depo public'ti ve lisansı yoktu (= kullanım izni belirsiz) |
| 6 | README düzeltmeleri | Aşağıdaki "Düzeltilen yanlış iddialar" bölümü |

### Düzeltilen yanlış iddialar

| İddia (v12.1) | Gerçek |
|---|---|
| "Grafikler ve Excel dışa aktarma CDN'e bağlıdır" | Grafikler **elle yazılmış inline SVG**, CSV dışa aktarma `Blob` ile — ikisi de CDN'siz çalışır. CDN'den gelen yalnızca React/ReactDOM ve fontlar |
| "Yerel çekirdek testi (53 kontrol)" | Ölçülen: **63 kontrol** (`jevSelfTest()`) |
| "`test-jev.js` — 116 kontrol" | Ölçülen: `test-jev.js` **85 kontrol** (bunun içinde 63'lük yerel çekirdek self-testi de var) |
| "Testler: `cd /tmp/smoke && node test.js ...`" | Testler artık depoda: `npm ci && npm test` |
| "ilk yükleme ~250 KB" | Dosya ~400 KB (`index.html`) |

### Ölçülen test sonucu (v12.2)

```
$ npm test
== test.js:      ALL PASS  89/89
== test-sync.js: ALL PASS  65/65
== test-jev.js:  ALL PASS  85/85
== test-runner.js: ALL PASS  2/2

TAMAMI GECTI — 240 kontrol, 0 hata
```

## v12.1 — Jev düzeltmesi: doğru uç nokta + doğrulanmış model slug'ı

Jev katmanı `POST https://openrouter.ai/api/v1/systemone` adresine gidiyordu; **böyle bir uç yok**
(HTTP 400 `invalid_union`) ve varsayılan model **`typesafe/jev-latest` OpenRouter'da bulunmuyor**
(`400 Model typesafe/jev-latest does not exist`). Sonuç: Jev hiçbir zaman uzaktan karar döndüremiyor,
her seferinde sessizce yerel çekirdeğe düşüyordu (`📡 Test` kırmızı). Düzeltmeler:

| # | Sorun | Düzeltme |
|---|---|---|
| 1 | **Yanlış uç:** `/api/v1/systemone` (yok) | Doğru uç: **`https://openrouter.ai/api/alpha/decisions`**. Jev bir **decisions** modelidir; OpenRouter'ın kendi hatası bunu söyler: *"typesafe/jev-1.13 is a decisions model and cannot be used with the chat/completions endpoint. Use the /api/alpha/decisions endpoint instead."* |
| 2 | **Varsayılan model yok:** `typesafe/jev-latest` | Varsayılan **`typesafe/jev-1.13`** (canlı doğrulandı); yedek zinciri artık yalnızca **var olan** slug'lar: `typesafe/jev-1.13-20260917 → jev-1.13` |
| 3 | TypeSafe doğrudan sağlayıcının modeli `jev-1.13` | Resmî dokümanla uyumlu **`jev-latest`** (yedek: `jev-1.13`) |
| 4 | Proxy beyaz listesi (`gas/Code.gs`) aynı yanlış adresi taşıyordu | Proxy de `/api/alpha/decisions`'a gider; `SCRIPT_REV` **6** |
| 5 | Öz-test eski (yanlış) ucu doğruluyordu | Self-test yeni ucu, "chat/completions **değil**" kuralını ve tüm slug'ların desen denetimini doğrular |
| 6 | Ayar ekranındaki proxy ipucu "rev 4" diyordu | "rev 6" |

### Canlı doğrulama (gerçek OpenRouter anahtarıyla, v12.1)

| Test | Beklenen | Sonuç |
|---|---|---|
| `POST /api/alpha/decisions` + `typesafe/jev-1.13` | tipli `answers` | ✅ `{"model":"typesafe/jev-1.13-20260917","answers":{"alive":{"type":"noul","noul":0.75},"domain":{"type":"choice","choice":"other","confidence":0.47},"quality":{"type":"score","score":0.9,...}}}` |
| `…/chat/completions` + `typesafe/jev-1.13` | reddedilir | ✅ `400` — *"…use the /api/alpha/decisions endpoint"* |
| `POST /api/v1/systemone` (eski uç) | yok | ❌ `400 invalid_union` → **kök neden** |
| Model `typesafe/jev-latest` | yok | ❌ `400 Model typesafe/jev-latest does not exist` |
| CORS (tarayıcıdan doğrudan) | izinli | ✅ `access-control-allow-origin: *`; preflight `Authorization`, `Content-Type`, `HTTP-Referer`, `X-Openrouter-Title` başlıklarına izin veriyor |
| Uygulama içi **← Ayarlar → Jev → 📡 Test** | yeşil | ✅ "Jev ÇALIŞIYOR" + `noul` / `choice` / `score` değerleri + model adı |
| **🧪 Yerel çekirdek testi** | tümü yeşil | ✅ (yeni provider/uç kontrolleri dahil) |

> **Not:** Tarayıcı CORS'u açık olduğu için **Taşıma = doğrudan** yeterlidir; Apps Script proxy'si yalnızca
> anahtarı istemciden uzak tutmak isteyenler için opsiyoneldir (proxy kullanıyorsan `gas/Code.gs` rev 6'yı yayınla).

## v12.0 — Hibrit yapay zekâ: DeepSeek (System 2) + Jev (System 1)

DeepSeek **akıl hocası** olarak kaldı: sohbet, aylık yorum, derin analiz. Yanına
**System One** karar modeli **Jev** eklendi: milisaniyelik kararlar, **tipli** çıktılar
(`choice` / `noul` / `score` + kalibre güven) ve arka plan otomasyonları.

| | System 2 (DeepSeek V4.1 Flash) | System 1 (Jev) |
|---|---|---|
| İş | sohbet, yorum, analiz | karar, sınıflandırma, tarama |
| Çıktı | serbest metin | tipli değer + olasılık + güven |
| Gecikme | saniyeler | ~0 ms (yerel) / 70-500 ms (API) |
| Nerede | `callDeepSeekAI()` | `jevAsk()` |

### Jev nereden çağrılıyor?

**OpenRouter** hesabındaki API anahtarıyla: `POST https://openrouter.ai/api/alpha/decisions`
(model **`typesafe/jev-1.13`**). Bu, Jev'in **decisions** ucudur (`chat/completions` bu modeli
reddeder). Gövde `{state, model, questions}` → yanıt `{model, answers, usage}`. TypeSafe'a doğrudan
bağlanmak da mümkündür (Ayarlar → Jev → sağlayıcı seçimi; uç `https://api.typesafe.ai/v1/systemone`,
model `jev-latest`).

> **Model slug'ları değişebilir.** Bu yüzden istemci sabit bir ada bağlı değil:
> sıralı bir **yedek zinciri** var (`typesafe/jev-1.13 → typesafe/jev-1.13-20260917 → jev-1.13`;
> bu üç slug da canlı olarak doğrulandı).
> Bir slug `400 Model … does not exist` dönerse otomatik olarak sıradakine geçilir ve **çalışan slug
> hatırlanır**. Ayarlar → Jev → **Model (slug)** alanından elle de yazabilirsin; "Uygula" dediğinde
> yalnızca o slug denenir. Yani TypeSafe yeni sürüm yayınlarsa kod güncellemeden `typesafe/jev-1.14`
> yazıp devam edebilirsin.

### Neden iki motor var?

Ağ turu 70-500 ms ve tarayıcıdan yapılan çapraz-köken istek CORS'a takılabilir. "Ekle" anında
uyarı göstermek için bu yeterli değil. Bu yüzden `JEV_CONFIG.engine` üç mod sunar:

| Mod | Davranış |
|---|---|
| `auto` (varsayılan) | Yerel çekirdek kararı **anında** verir; Jev API'si yanıt verirse karar **yükseltilir**. Arayüz asla beklemez. |
| `typesafe` | Yalnızca Jev API'si (ağ kapalıysa yine yerel karara düşer). |
| `local` | Yalnızca yerel çekirdek; hiç ağ çağrısı yapılmaz. |

**Yerel System One çekirdeği** aynı soru tiplerini (`choice`/`noul`/`score`) aynı tipli şekilde
yanıtlar, ama skorlayıcısı kayıtlı olmayan soruda **abstain** eder (uydurmaz) ve deterministik koda
düşer. Güven formülü `top − 0.5×ikinci` TypeSafe'in yayınladığı değerlerle örtüşür
(0.85/0.15→0.78 · 0.56/0.44→0.33 · 1.0/0.0→1.0).

### Altın kural

> **Para matematiği her zaman kodda kalır.** `deficitAmount`, bütçe aşımı, projeksiyon ve eksik
> tutar saf koddan gelir. Model yalnızca yargı üretir ve izni **daraltabilir**, asla **genişletemez**.
> Bütçesi tanımsız bir kategoride model "breach" dese bile karar en fazla `strain` olur (gereksiz blok yok).

### 1) Anlık Harcama Risk Kapısı (Pre-Check / Triage)

Kullanıcı tutarı yazdığı **anda** (Ekle'ye basmadan) hesaplanır — `um()` içinde, render sırasında:

```js
var gate = jevRiskGateSync(input, lang);   // {isAllowed, riskLevel, deficitAmount, confidence, source, reasons[]}
```

Kart, **tutar alanının hemen altında** gösterilir (v12.4): klavye açıkken de ekranda kalır.

- `riskLevel`: `safe` | `watch` | `strain` | `breach`
- `deficitAmount`: **koddan** = `max(0, spent + amount − budget)`
- 4 tipli soru tek istekte: `budget_fit` (noul), `risk_class` (choice), `repeat_risk` (noul), `essential` (noul)
- DeepSeek hiç beklenmez; uyarı milisaniyeler içinde görünür. İstersen "Akıl Danış" ile
  DeepSeek'e (System 2) devredip ayrıntılı yorum alabilirsin.

### 2) Akıllı ve Hızlı İşlem Kategorizasyonu

`"Trendyol'dan kulaklık aldık, 1200 TL"` →

```js
jevCategorizeLocal(text, cats, hist, lang)
// {category:"giyim", confidence:0.62, requiresManualReview:false,
//  amount:1200, note:"Trendyol'dan kulaklık aldık", alternatives:[…]}
```

- **JSON parse edilmez.** Çıktı doğrudan tipli nesnedir; `jevParseLoose()` yalnızca ham
  yanıtı güvenle nesneye çevirir (bozuksa `null`, asla throw etmez).
- Kanıt = `log(oncelik) + log(olabilirlik)`: öncelik kullanıcının **kendi 90 günlük geçmişinden**,
  olabilirlik Türkçe marka/kelime sözlüğünden (ek toleranslı önek eşleşmesi: `marketten`~`market`).
- Öncelik kütlesinin %15'i "harcama değil" seçeneğine ayrılır; kanıt yoksa rastgele kategori seçilmez.
- `requiresManualReview`: güven `0.55` altındaysa, `needs_review` noul'u `≥0.6` ise veya
  ikinci aday birinciye çok yakınsa `true`.

### 3) Arka Planda Bütçe Anomali Taraması (Background Watcher)

Veri değiştikçe (debounce + `requestIdleCallback`) çalışan, ağsız ve ~1 ms süren tarama:

| Test | Yöntem | Yakaladığı |
|---|---|---|
| `cat_daily_spike` | değiştirilmiş z (MAD; MAD=0 ise 1.253×ortalama sapma) | "bugün alışılmadık yüksek" |
| `freq_spike` | Poisson kuyruk `P(X≥k)` | "bugün çok fazla işlem" |
| `budget_projection` | Normal kuyruk (kalan harcama) | "ay sonu bütçe aşılacak" + olasılık |
| `overspend_rate` | Wilson üst sınırı | "sık sık günlük limitin üstünde" |
| `mom_shift` | Welch t testi | "bu ay geçen aydan anlamlı yüksek" |
| `amount_outlier` | log-normal z | "tek başına dev tutar" |
| `silent_recurring` | 3+ ayda aynı not+tutar | "farkında olmadığın abonelik" |

- Sonuçlar tiplidir (`{kind, severity, score, pValue, data}`) ve metin arayüzde üretilir.
- **Ana ekranda hafif rozet:** Özet sekmesi sekme çubuğunda nokta (yüksek önemde kırmızı, diğerinde turuncu).
- Rozete/karta tıklandığında **DeepSeek sohbeti** anomali bağlamıyla açılır (`jevAnomalyToPrompt`) —
  System 1 bulur, System 2 açıklar.
- Eşikler tek yerde: `JEV_THRESHOLDS`. Anomali = istatistiksel sapma, kesin hata değildir.

### Jev anahtarı ve gizlilik

- Anahtar yalnızca cihazda (`pk_jev_key`) veya oturumda (`sessionStorage`) tutulur; **koda gömülmez**.
- **Önemli:** tarayıcıdan çıkan bir anahtar sızabilir. OpenRouter panelinden bu anahtara
  **harcama limiti** koy. Anahtarı istemciden tamamen uzak tutmak için
  **Ayarlar → Jev → Taşıma → Apps Script proxy** seç: istek kendi `gas/Code.gs`'in üzerinden geçer
  (token gövdede, URL'de asla; hedef adres sunucuda beyaz listedir — SSRF kapalı).
  Proxy için `gas/Code.gs`'in bu sürümünü yayınla: script rev **3 → 4** (`jev` action'ı eklendi).
- Anahtar yoksa ağ çağrısı **hiç** yapılmaz; her şey yerel çekirdekle anında sonuçlanır.
- Doğrulama: Ayarlar → Jev → **📡 Test** (gerçek çağrı + adım adım teşhis) ve **🧪 Yerel çekirdek testi**
  (63 kontrol, ağsız). `index.html?testjev=1` de aynı self-test'i ekranda çalıştırır.

### Jev'in çalıştığını nasıl anlarım?

Üç kademeli doğrulama — üçü de bağımsız kanıt verir:

| # | Nerede | Ne görmelisin |
|---|---|---|
| 1 | **Ayarlar → Jev → 📡 Test** | Yeşil **“✓ Jev ÇALIŞIYOR — xxx ms”** + adım listesi (anahtar okundu → istek gönderildi → JSON ayrıştırıldı → tipli cevaplar doğrulandı) + `noul`/`choice`/`score` değerleri. Kırmızı ✗ varsa teşhis **hangi adımda koptuğunu ve ne yapılacağını** yazar. |
| 2 | **Ayarlar → Jev → 🧪 Yerel çekirdek testi** | `✓ 63/63` — ağsız çalışır, yani anahtar/CORS sorunundan bağımsız olarak kodun sağlam olduğunu kanıtlar. |
| 3 | **Harcama sekmesi (canlı davranış)** | Büyük bir tutar yaz → uyarı kutusunun sağ üstündeki etikete bak: **`jev %78`** = karar Jev API'sinden geldi, **`yerel kural`** = cihaz içi çekirdek (ağ yok/anahtar yok/CORS). |

Ek olarak **Özet** sekmesinde `🛰️ Jev Arka Plan Taraması` kartı ve sekme çubuğunda anomali rozeti
görünür — bunlar yerel çekirdekle her zaman çalışır.

Ayarlar'daki **Son çağrı** satırı son denemenin kodunu, HTTP durumunu, ipucunu ve süresini gösterir
(örn. `network · cors_or_blocked · 42 ms`). Anlamları:

| Kod / ipucu | Anlamı | Ne yapmalı |
|---|---|---|
| `network` + `cors_or_blocked` | Tarayıcı isteği engelledi (CORS) | Taşıma → **Apps Script proxy** (+ `Code.gs` rev 6 yayınla) |
| `network` + `offline` | Gerçekten çevrimdışısın | Bağlantı gelince tekrar dene |
| `unauthorized` + `key` | Anahtar reddedildi (401/403) | openrouter.ai/keys'ten yeni anahtar |
| `http_error` + `model_not_found` | Model slug'ı yok (400) | Model alanına geçerli slug yaz (`typesafe/jev-1.13`) — yedek zinciri zaten otomatik denedi |
| `http_error` + `credits` | Kredi/limit yetersiz (402) | Panelden kredi veya anahtar limiti |
| `http_error` + `rate` | Çok fazla istek (429) | Biraz bekleyip tekrar dene |
| `gas_error` / `gas_proxy_not_configured` | Proxy kurulu değil | Drive Senkron URL+token gir, rev 6'yı yayınla |
| `bad_json` | Yanıt okunamadı | Genelde geçici; yerel karar devrede kalır |
| `timeout` | 6 sn içinde yanıt yok | Tekrar dene ya da `local` moda geç |

**Anahtar güvenliği:** teşhis çıktısı anahtarı **asla** göstermez; yalnızca türü ve uzunluğu
(`OpenRouter (sk-or-v1-) · 73 karakter`) raporlanır. Bu, testle de doğrulanır.


## v11.2 — Drive senkron kurulumu tamamlandı + yer tutucu düzeltmesi

Güvenli protokol (v11.1) canlıya alındı, uçtan uca doğrulandı ve kurulumun geri kalan kısmı tamamlandı:

| # | Değişiklik | Ayrıntı |
|---|---|---|
| 1 | **Apps Script güncellendi ve yayınlandı** | Projedeki eski güvensiz script yerine depodaki `gas/Code.gs` yazıldı (script rev **3**). Sadece bir dağıtım değil, **kalan tüm etkin dağıtımlar** da yeni sürüme geçirildi — hiçbir eski/güvensiz uç açık bırakılmadı. |
| 2 | **Gizli kelime (token) Script Properties'e taşındı** | En az 16 karakter zorunlu. Eski kısa örnek (`cosmic`, 6 karakter) artık sunucu tarafından kabul edilmiyor. |
| 3 | **Yer tutucu düzeltildi** | Ayarlar → ☁️ Drive Senkron'daki yanıltıcı `cosmic` örneği yerine ≥16 karakterlik gerçekçi örnek: `para-takip-2026-K9m2xQ7p` (TR + EN). |

### Doğrulama (yayındaki uçlarda)

| Test | Beklenen | Sonuç |
|---|---|---|
| `POST {action:"ping"}` | `ok:true` | ✅ `{"ok":true,"rev":"3","hasData":…}` |
| `POST {action:"get"}` | `ok:true` | ✅ `{"ok":true,"rev":"3","dataRev":…,"data":…}` |
| `GET <url>?token=…` | `method_not_allowed` | ✅ `{"ok":false,"error":"method_not_allowed","rev":"3"}` |
| `POST` yanlış token | `unauthorized` | ✅ `{"ok":false,"error":"unauthorized"}` |

> **Kurulum notu:** Token değiştiği için uygulamada **⚙️ Ayarlar → ☁️ Drive Senkron** alanına yeni gizli kelime **bir kez** girilip **Kaydet**'e basılmalı, ardından **📡 Test** ile `✓ Güvenli protokol çalışıyor` görülmelidir. Sunucu tarafı boşsa (yeni protokol Script Properties kullanır; eski `parakontrol-data.json` artık okunmaz) uygulama **çakışma uyarısı** gösterir — veri kaybı olmaması için **"Yereli gönder"** seçilmelidir (yerel veri daha güncel kabul edilir).

## v11.1 — Google Drive senkronizasyonu güvenlik sertleştirmesi

Eski kurulumda **token URL'de** (`?token=…`) taşınıyor, **Drive'dan gelen veri doğrulanmadan** uygulanıyordu ve `?debug=1` testi gerçek veriyi üzerine yazıyordu. Kapatılan açıklar:

| # | Zafiyet | Kapatma |
|---|---|---|
| 1 | Token URL'de (tarayıcı geçmişi / referrer / ara katman logları) | İstemci **sadece POST** kullanır, token **yalnızca istek gövdesinde** gider; `driveUrlFor()` hiçbir zaman token eklemez |
| 2 | Eski script `GET ?token=` kabul ediyordu | Yeni `gas/Code.gs`: `doGet` her zaman `method_not_allowed` döner; token yalnızca `e.postData.contents` içinden okunur |
| 3 | Zayıf token / kaba kuvvet koruması yok | Sunucu: **min 16 karakter** zorunlu, **sabit zamanlı** karşılaştırma, **dakikada 60 istek** limiti, 1 MB gövde limiti. İstemci: 16 karakterden kısa token için uyarı + onay |
| 4 | Uzak veri doğrulanmadan uygulanıyordu → **CSS injection** (`categories[].color` inline stile giriyor), tip karmaşası, sınırsız boyut | `sanitizeRemote()`: alan/tipler için **beyaz liste**; renk yalnızca `#rrggbb`; tarih/ay formatı, tutar üst sınırı, metin uzunluğu ve dizi boyutu limitleri; geçersiz kayıtlar atılır ve sayısı bildirilir |
| 5 | Uzaktan boş/küçük veri gelince **yerel veri sessizce siliniyordu** | `remoteSuspicious()`: `empty_remote` / `tiny_remote` durumunda veri uygulanmaz, `conflict` durumuna geçilir; **Uzağı uygula / Yereli gönder / Yok say** seçenekleri sunulur |
| 6 | Geri dönüş yoktu | Her uzak veri uygulanmadan önce yerel **anlık görüntü** (`pk_drive_snapshot`) alınır; **↩ Son senkron öncesine dön** düğmesi |
| 7 | `?debug=1` gerçek veriyi `{debug:true}` ile üzerine yazıyordu (yıkıcı test) | `?debug=1` artık veri yazmayan `ping` testini çalıştırır |
| 8 | Kurulumun doğrulanma yolu yoktu | **📡 Test** düğmesi: güvenli protokolü doğrular ve eski zayıf yolun hâlâ açık olup olmadığını ölçer (gerçek token URL'de gönderilmez) |
| 9 | Yanıt/boyut sınırı yoktu | Yanıt > 1.2 MB veya veri > 1 MB ise uygulanmaz/gönderilmez |

### Kurulum (bir kez)

1. Google Apps Script'te yeni bir proje aç, depodaki **`gas/Code.gs`** içeriğini yapıştır.
2. Editörde `setToken("en-az-16-karakter-gizli-kelime")` fonksiyonunu bir kez çalıştır (token Script Properties'e kaydedilir, koda gömülmez).
3. **Deploy → New deployment → Web app** (Execute as: *Me*, Who has access: *Anyone*) ve `/exec` URL'ini kopyala.
4. Uygulamada **⚙️ Ayarlar → ☁️ Drive Senkron** → URL + aynı token → **Kaydet**.
5. **📡 Test**'e bas: "✓ Güvenli protokol çalışıyor" ve "✓ URL'de token yolu kapalı" görmelisin. Eski script'le "⚠ GÜVENLİK: script hâlâ URL'deki token'ı kabul ediyor" uyarısı çıkar.

> Eski script'ten geçiş: yeni `Code.gs` yayınlandıktan sonra uygulamadaki **Kaydet**'e bir kez basmak yeterli. İstemci artık `?token=` göndermediği için eski script ile senkron çalışmaz (durum çubuğu `method_not_allowed` hatası ve yönlendirme mesajı gösterir).

## v11.0'da neler değişti

| # | Değişiklik | Ayrıntı |
|---|---|---|
| 1 | **MiniMax → DeepSeek V4.1 Flash** | Sohbet/analiz artık `https://api.deepseek.com/chat/completions`, model `deepseek-flash`. MiniMax TTS tamamen kaldırıldı; sesli okuma tarayıcının `speechSynthesis` motoruyla yapılır. |
| 2 | **Tekrarlayan harcamalar bölümü açıldı** | Bütçe sekmesindeki bölüm `display:none` ile gizliydi; artık Harcama sekmesindeki bileşenin aynısı görünür (`recurringSection()`). |
| 3 | **Bütçe profilleri açıldı** | Bütçe sekmesindeki profil bölümü de gizliydi; artık görünür. |
| 4 | **Kırık `pendingRecs` kodu düzeltildi** | `false&&pendingRecs…` (hiç tanımlanmayan değişken) yerine gerçek hesaplama: bu ay ödenmemiş tekrarlayan harcamalar için "Bu Ay Ödenecekler" kartı. `payRec` artık `recurringId` yazar, çift kayıt oluşmaz. |
| 5 | **Kuruşlar korunuyor** | `fmt()` `Math.round` ile kuruşu siliyordu (1.234,56 → 1.235). Artık tam sayılar sade, kuruşlu tutarlar 2 haneli. |
| 6 | **TR/EN sayı girişi** | 19 yerde `parseFloat(x.replace(",", "."))` yalnızca ilk virgülü değiştiriyordu. Yeni `parseNum()` "1.234,56", "1,234.56", "12.500", "0.500", "₺1.999,90" gibi girişlerin hepsini doğru okur. |
| 7 | **PIN güvenliği** | PIN artık düz metin değil **tuzlu SHA-256** özeti (`sha256:<salt>:<hash>`). 5 yanlış denemede 30 sn kilit. Eski 4 haneli düz metin PIN ilk başarılı girişte otomatik yükseltilir. |
| 8 | **API key saklama seçimi** | "Bu cihazda hatırla" (localStorage) veya "Sadece bu oturum" (sessionStorage — sekme kapanınca silinir). Key `sk-` ile başlamıyorsa uyarı. |
| 9 | **Drive token'ı gövdede gönderme seçeneği** | v11.0'da opsiyonel olarak eklendi; **v11.1'de tek ve zorunlu mod** oldu (URL'de token yolu tamamen kaldırıldı). |
| 10 | **Demo veri ayrımı** | Örnek veriler `_demo:true` ile işaretlenir, üstte turuncu şerit görünür. Demo veri Drive'a gönderilmez, bildirim/otomatik kayıt üretmez; ilk kendi kaydını eklediğinde otomatik temizlenir. |
| 11 | **React 18 `createRoot`** | `ReactDOM.render` (deprecated) yerine `createRoot` (eski tarayıcılar için geri dönüş korundu). |
| 12 | **Bakım altyapısı** | `README.md`, `.gitignore`, `publish.sh` (sözdizimi kontrolü + commit + push). |

## Özellikler

- **✏️ Harcama:** ay takvimi, hızlı ekleme şablonları, kategori/not, **kategorileri elle sıralama (▲/▼)**, geri al (undo), arama, "Bu Ay Ödenecekler" hatırlatması
- **💳 Borçlar:** kart/kredi takibi, ödeme geçmişi, geri ödeme tahmini
- **📊 Bütçe:** gelir girişleri, tasarruf hedefi, kategori limitleri, **tekrarlayan harcamalar**, **bütçe profilleri**
- **📈 Özet:** nakit akışı, kategori dağılımı, günlük trend, aylık karşılaştırma, yıllık özet, borç durumu
- **AI (DeepSeek):** aylık yorum, serbest soru-cevap, kaydetmeden önce "akıl danış"
- **Yedek:** CSV (Excel) dışa aktarma, JSON yedek/dışa-içe aktarma, rapor yazdırma
- **Senkron:** Google Drive (Apps Script üzerinden), PIN kilidi, bildirimler, TR/EN dil, 15 para birimi

## AI kurulumu (DeepSeek)

1. https://platform.deepseek.com adresinden bir API key al (`sk-…`)
2. Uygulama → ⚙️ Ayarlar → **🔑 DeepSeek API Key** → key'i yapıştır
3. Saklama modunu seç: **Bu cihazda hatırla** veya **Sadece bu oturum** (daha güvenli, sekme kapanınca silinir)
4. (İsteğe bağlı) **🧠 Derin düşünme**: kapalıyken hızlı yanıt (`thinking:{type:"disabled"}`), açıkken model adım adım düşünür (`thinking:{type:"enabled"}` + `reasoning_effort:"high"`)

Teknik notlar:

- İstekler tarayıcıdan doğrudan `https://api.deepseek.com` adresine gider; DeepSeek CORS'a izin verir (GitHub Pages origin'i test edildi). Dosyayı `file://` ile açarsan istekler engellenebilir — Pages adresini kullan.
- Zaman aşımı 30 sn; 401/402/429 için anlaşılır hata mesajları gösterilir.
- `content` boş dönerse `reasoning_content` kullanılır; `<think>…</think>` blokları temizlenir.
- Model adı `deepseek-flash` (= DeepSeek-V4.1-Flash). `deepseek-v4-flash` gibi eski adlar kabul edilir ama önerilmez.

## Google Drive senkronizasyonu

Senkronizasyon protokolü (v11.1 — tek ve güvenli mod, bkz. yukarıdaki kurulum):

| İstek | Gövde | Yanıt |
|---|---|---|
| `POST <web-app-url>` | `{"action":"ping","token":"…"}` | `{ok:true, rev, hasData}` |
| `POST <web-app-url>` | `{"action":"get","token":"…"}` | `{ok:true, rev, dataRev, data:"<json string>"}` |
| `POST <web-app-url>` | `{"action":"put","token":"…","data":"<json string>"}` | `{ok:true, rev, dataRev, bytes}` |
| `GET <web-app-url>` | — | `{ok:false, error:"method_not_allowed"}` (token asla URL'den kabul edilmez) |

Sunucu hata kodları: `unauthorized`, `server_token_missing`, `method_not_allowed`, `rate_limited`, `too_large`, `bad_json`, `bad_action`, `bad_data`.

- Push 2 sn gecikmeli (debounce), pull 30 sn'de bir yapılır.
- Demo (`_demo`) veriler Drive'a gönderilmez; Drive'dan gelen veri demo bayrağı taşımaz.
- Uzak veri uygulanmadan önce yerel **anlık görüntü** alınır (`pk_drive_snapshot`); **↩ Son senkron öncesine dön** ile geri dönülebilir.
- Not: `conflict` durumunda (uzak veri boş/çok küçük) hiçbir şey otomatik uygulanmaz.

## PIN ve veri güvenliği

- PIN **tuzlu SHA-256** özeti olarak saklanır; 5 yanlış denemede 30 sn kilit (kalan süre ekranda sayılır).
  HTTPS dışı bağlamlarda (`file://`) `crypto.subtle` bulunmazsa geri dönüş olarak `plain:` biçimi kullanılır.
- PIN yalnızca arayüzü kilitler; veriyi şifrelemez. Cihazı paylaşıyorsan tarayıcı profilini ayrı tut.
- AI anahtarı istersen yalnızca oturum belleğinde tutulabilir (önerilir).
- Drive token'ı **hiçbir zaman URL'de taşınmaz** (ne istemcide ne sunucuda kabul edilir).
- `localStorage` anahtarları: `para_kontrol_demo_v2` (veri), `pk_lang`, `pk_theme`, `pk_cur`, `pk_pin`, `pk_pin_lock`, `pk_notif`, `pk_ai_key`, `pk_ai_key_mode`, `pk_ai_think`, `pk_drive_url`, `pk_drive_token`, `pk_drive_snapshot`, `pk_jev_key`, `pk_jev_key_mode`, `pk_jev_mode`, `pk_jev_transport`, `pk_jev_provider`, `pk_jev_cache`.

## Demo veriler

Uygulama ilk açılışta örnek veriyle gelir (`sampleDemo()` → `_demo:true`). Üstteki turuncu şeritten **Temizle** diyebilirsin; ya da ilk kendi kaydını eklemen yeterli — o anda harcama/gelir/borç/bütçe örnekleri silinir, kategori ayarların korunur.

## Geliştirme / yayın

```bash
# yerel önizleme
python3 -m http.server 8080      # http://localhost:8080

# doğrula + commit et (push yok)
./publish.sh -n "deneme"

# yayınla (sözdizimi kontrolü + commit + push)
./publish.sh "commit mesajı"
```

`publish.sh` önce şunları kontrol eder: `APP_VERSION` var mı, `<title>` sürümle uyumlu mu, inline JS sözdizimi geçerli mi (node varsa `node --check`).

### Testler

`index.html` tek dosya olduğu için testler **jsdom ile uçtan uca** çalışır: dosya gerçekten
yüklenir, React render edilir, uygulamanın kendi fonksiyonları çağrılır. CDN'e çıkılmaz —
React/ReactDOM/htm `node_modules` içindeki yerel UMD kopyalarından gömülür, bu yüzden testler
**çevrimdışı ve deterministiktir**.

```bash
npm ci          # yalnizca jsdom + React (+ eski referans surum icin htm) (devDependencies)
npm test        # 5 dosya, 302 kontrol
```

| Dosya | Ne sınar |
|---|---|
| `tests/test.js` (98) | render, `?tab=` ve sekme geçişleri, `parseNum`/`fmt` (TR/EN ayırıcı), yerel tarih/ay yardımcıları (`tdy`/`mkk`/`dueDateForMonth`), demo veri ayrımı, sesli sohbet kaldırıldı denetimleri (`index.html`/arayüzde `speechSynthesis`,
`SpeechRecognition`, `Sesli Sohbet`, `pk_voice_` ve 🎤 butonu yok; AI panelinde 2 buton kalır), PIN (tuzlu SHA-256, düz metin sızmaması, 5 deneme → 30 sn kilit, eski düz PIN uyumu), DeepSeek istek gövdesi (thinking on/off, `reasoning_effort`, `<think>` temizliği, `reasoning_content` geri dönüşü, 401/402/429 mesajları), `sanitizeRemote` (CSS injection, tip/tarih/tutar doğrulama, `DRIVE_MAX` limitleri, kontrol karakteri temizliği), `remoteSuspicious` |
| `tests/test-sync.js` (64) | **`gas/Code.gs` gerçekten çalıştırılır** (vm + `PropertiesService`/`ContentService`/`UrlFetchApp` taklidi): `doGet` her zaman `method_not_allowed`, `setToken` min 16 karakter, token doğrulama (`server_token_missing`/`unauthorized`), `put`/`get` turu ve rev, `bad_json`/`bad_action`/`bad_data`/`too_large`, dakikada 60 istek limiti, Jev proxy'sinde **SSRF kapalı beyaz liste** (istemcinin `url`/`endpoint` alanı yok sayılır), `bad_model` desen denetimi, üst akış hata eşlemesi (401/402/429/500/unreachable). İstemci tarafı: `drivePost` POST+`no-store`+token **gövdede** (URL'de asla), `_driveEnabled` koşulu |
| `tests/test-jev.js` (104) | yerel çekirdek self-testi (63 kontrol), OpenRouter ucu `/api/alpha/decisions` + `chat/completions` **içermez**, başlıklar (`Authorization`, `HTTP-Referer`, `X-OpenRouter-Title`), TypeSafe sağlayıcısı, **model yedek zinciri** (400 "does not exist" → otomatik geçiş + çalışan slug'ın hatırlanması + tüm adaylar ölüyse açık hata), elle model override, tipli cevap doğrulama (küme dışı seçim / aralık dışı olasılık reddi), hata yollarında **throw etmeme** (ağ hatası, bozuk JSON, zaman aşımı, 401/402), Apps Script proxy taşıması, anahtar maskeleme, `📡 Test` teşhis akışı ve `?testjev=1` paneli, Jev ayarlar arayüzü (harcama limiti uyarısı), anlık analiz kartının yeri (tutar alanının hemen altı — klavye bölgesi), kategori önerisi kartının yeri (not alanının hemen üstü) ve önerinin forma uygulanması, not alanının konumu (tutar alanının hemen altı — klavye bölgesi) ve tutar+not ile eklemenin kaydedilmesi |
| `tests/test-category-order.js` (34) | kategorileri **elle sıralama**: düzenleme modunda ▲/▼ okları ve ipucu metni, uç kısıtları (ilk ▲ / son ▼ devre dışı), yukarı-aşağı taşımanın listeyi değiştirmesi, harcama kategori seçicisi + arama filtresinin yeni sırayı kullanması, kasa (AES-GCM) zarfına yazım ve yenileme sonrası kalıcılık, demo verinin diske yazılmaması, İngilizce etiketler |
| `tests/test-runner.js` (2) | test runner'ın alt süreç başlatma hatalarını ve özet ayrıştırmasını doğrular |

Yerel olarak tek dosya çalıştırmak istersen:

```bash
node tests/test-jev.js
```

Uygulamanın kendi içinde de iki self-test kancası var: `index.html?testjev=1` (yerel çekirdek,
ağsız) ve `index.html?testai=1` (DeepSeek bağlam dökümü).

## Bilinen sınırlar

- Tek `index.html` (~400 KB) → ilk yükleme tek istek; React/ReactDOM/htm ve fontlar CDN'den gelir. İnternet yoksa uygulama **açılmaz** (offline/PWA desteği yok — service worker bilerek kaydedilmez).
- Grafikler (inline SVG) ve CSV dışa aktarma (`Blob`) CDN'siz çalışır; dışa aktarmada `xlsx` kütüphanesi yok, CSV üretilir (Excel bunu açar).
- Uygulama tamamen istemci tarafıdır: sunucu yok, AI istekleri doğrudan tarayıcıdan DeepSeek'e (sohbet/analiz) ve Jev için OpenRouter'a (`api/alpha/decisions`) gider; fiyatlandırma/limitler sağlayıcılara aittir.
  Anahtarı istemciden uzak tutmak istersen **Ayarlar → Jev → Taşıma → Apps Script proxy** kullanılabilir (DeepSeek için böyle bir proxy yok).
- Jev kararları **öneri**dir: yerel çekirdek kural tabanlıdır (kalibre edilmemiş), API yanıtı ise kalibre olasılık taşır. `source` alanı hangi motorun karar verdiğini gösterir. Butce/para hesabı her zaman koddan gelir.
- Veri kaybına karşı düzenli olarak **Ayarlar → 💾 Veri → JSON Yedek Al** kullanman önerilir.

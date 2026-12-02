"""`jevNorm` icin NFD tablosu: isaretleri (U+0300-036F) atilinca ASCII harf/rakam iceren karakterler.

JS `s.normalize("NFD").replace(/[̀-ͯ]/g,"")` sonucunda ASCII harf/rakam veren her karakter
burada listelenir; geri kalan karakterler zaten `[^a-z0-9]` ile bosluga doner. Kullanim:
    python3 -I cekirdek/araclar/nfd_tablo_uret.py > cekirdek/src/nfd_tablo.rs
"""

import unicodedata

satirlar = []
for cp in range(0x110000):
    if 0xD800 <= cp <= 0xDFFF:
        continue
    c = chr(cp)
    d = unicodedata.normalize("NFD", c)
    f = "".join(x for x in d if not 0x300 <= ord(x) <= 0x36F)
    if f == c:
        continue
    if not any(x.isascii() and x.isalnum() for x in f.lower()):
        continue
    satirlar.append((cp, f))

print("//! Uretildi: araclar/nfd_tablo_uret.py (Python unicodedata", unicodedata.unidata_version + ")")
print("//! JS `normalize(\"NFD\")` + U+0300-036F atma sonucu ASCII harf/rakam iceren karakterler.")
print()
print(f"pub const NFD: [(char, &str); {len(satirlar)}] = [")
for cp, f in satirlar:
    kac = "".join(x if x.isascii() and x.isprintable() and x not in '"\\' else f"\\u{{{ord(x):x}}}" for x in f)
    print(f"    ('\\u{{{cp:x}}}', \"{kac}\"),")
print("];")

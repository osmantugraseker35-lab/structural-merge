"""Satış dökümünden aylık rapor çıkarır."""

import csv
import json
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path

SUTUNLAR = ["tarih", "sehir", "tutar"]
SINIR = 100
BICIM = {"ayrac": ";", "ondalik": ",", "kod": "utf-8-sig"}


@dataclass(frozen=True)
class Satis:
    tarih: str
    sehir: str
    tutar: float
    etiket: list = field(default_factory=list)

    @property
    def ay(self):
        return self.tarih[:7]

    def buyuk_mu(self, sinir=SINIR):
        # Eşitlik büyük sayılmaz.
        return self.tutar > sinir


def oku(yol, *, ayrac=BICIM["ayrac"]):
    with open(yol, encoding=BICIM["kod"], newline="") as dosya:
        for satir in csv.DictReader(dosya, delimiter=ayrac):
            if not satir["tutar"]:
                continue
            yield Satis(satir["tarih"], satir["sehir"], float(satir["tutar"].replace(",", ".")))


def topla(satislar):
    aylar = defaultdict(float)
    sehirler = Counter()
    for satis in satislar:
        aylar[satis.ay] += satis.tutar
        sehirler[satis.sehir] += 1
    return dict(aylar), sehirler.most_common(5)


class Rapor:
    baslik = "Aylık satış"

    def __init__(self, yol):
        self.yol = Path(yol)
        self.aylar, self.sehirler = topla(oku(self.yol))

    def yaz(self, hedef=None):
        hedef = Path(hedef or self.yol.with_suffix(".json"))
        veri = {
            "baslik": self.baslik,
            "aylar": self.aylar,
            "sehirler": [ad for ad, _ in self.sehirler],
        }
        try:
            hedef.write_text(json.dumps(veri, ensure_ascii=False, indent=2))
        except OSError as hata:
            raise SystemExit(f"yazılamadı: {hata}")
        return hedef


if __name__ == "__main__":
    import sys

    for yol in sys.argv[1:]:
        print(Rapor(yol).yaz())

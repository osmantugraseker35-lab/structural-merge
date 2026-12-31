import type { LangName } from './motor.ts';

export interface Sample {
  name: string;
  lang: LangName;
  base: string;
  left: string;
  right: string;
}

export const SAMPLES: Sample[] = [
  {
    name: 'İkisi de ekledi',
    lang: 'typescript',
    base: `import { Injectable } from '@nestjs/common';

@Injectable()
export class Sepet {
  private satirlar: Satir[] = [];

  ekle(satir: Satir) {
    this.satirlar.push(satir);
  }
}
`,
    left: `import { Injectable, Logger } from '@nestjs/common';

@Injectable()
export class Sepet {
  private satirlar: Satir[] = [];

  ekle(satir: Satir) {
    this.satirlar.push(satir);
  }

  bosalt() {
    this.satirlar = [];
  }
}
`,
    right: `import { Injectable, NotFoundException } from '@nestjs/common';

@Injectable()
export class Sepet {
  private satirlar: Satir[] = [];

  ekle(satir: Satir) {
    this.satirlar.push(satir);
  }

  bul(kod: string) {
    const satir = this.satirlar.find((s) => s.kod === kod);
    if (!satir) throw new NotFoundException(kod);
    return satir;
  }
}
`,
  },
  {
    name: 'Aynı satır',
    lang: 'python',
    base: `def oku(yol, ayrac=";"):
    with open(yol) as dosya:
        return list(csv.reader(dosya, delimiter=ayrac))
`,
    left: `def oku(yol, ayrac=";", kod="utf-8"):
    with open(yol, encoding=kod) as dosya:
        return list(csv.reader(dosya, delimiter=ayrac, strict=True))
`,
    right: `def satirlar(yol, ayrac=";"):
    with open(yol, newline="") as girdi:
        return list(csv.reader(girdi, delimiter=ayrac))
`,
  },
  {
    name: 'Yeri değişti',
    lang: 'javascript',
    base: `function topla(sayilar) {
  let sonuc = 0;
  for (const sayi of sayilar) sonuc += sayi;
  return sonuc;
}

function ortalama(sayilar) {
  return topla(sayilar) / sayilar.length;
}
`,
    left: `function ortalama(sayilar) {
  return topla(sayilar) / sayilar.length;
}

function topla(sayilar) {
  let sonuc = 0;
  for (const sayi of sayilar) sonuc += sayi;
  return sonuc;
}
`,
    right: `function topla(sayilar) {
  let sonuc = 0;
  for (const sayi of sayilar) sonuc += Number(sayi);
  return sonuc;
}

function ortalama(sayilar) {
  if (sayilar.length === 0) return 0;
  return topla(sayilar) / sayilar.length;
}
`,
  },
  {
    name: 'Biçimi değişti',
    lang: 'java',
    base: `class Hesap {
    void yatir(BigDecimal tutar) {
        defter.yaz(no, tutar, LocalDate.now(), "yatan");
    }
}
`,
    left: `class Hesap {
    void yatir(BigDecimal tutar) {
        defter.yaz(
            no,
            tutar,
            LocalDate.now(),
            "yatan"
        );
    }
}
`,
    right: `class Hesap {
    void yatir(BigDecimal tutar) {
        defter.yaz(no, tutar, saat.bugun(), "yatan");
    }
}
`,
  },
  {
    name: 'package.json',
    lang: 'json',
    base: `{
  "scripts": {
    "test": "node --test"
  },
  "dependencies": {
    "express": "^5.1.0"
  }
}
`,
    left: `{
  "scripts": {
    "test": "node --test",
    "lint": "eslint ."
  },
  "dependencies": {
    "express": "^5.1.0",
    "zod": "^4.1.5"
  }
}
`,
    right: `{
  "scripts": {
    "test": "node --test",
    "build": "tsc"
  },
  "dependencies": {
    "express": "^5.2.0",
    "pg": "^8.16.0"
  }
}
`,
  },
  {
    name: 'Gerçek çakışma',
    lang: 'go',
    base: `func Baglan(adres string) (*Baglanti, error) {
	bekle := 5 * time.Second
	return ara(adres, bekle, 3)
}
`,
    left: `func Baglan(adres string) (*Baglanti, error) {
	bekle := 10 * time.Second
	return ara(adres, bekle, 5)
}
`,
    right: `func Baglan(ctx context.Context, adres string) (*Baglanti, error) {
	bekle := 30 * time.Second
	return ara(adres, bekle, 3)
}
`,
  },
];

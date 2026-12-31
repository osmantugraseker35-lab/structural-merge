import { lang } from './metin.ts';
import type { LangName } from './motor.ts';

export interface Sample {
  name: string;
  lang: LangName;
  base: string;
  left: string;
  right: string;
}

const TR: Sample[] = [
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

const EN: Sample[] = [
  {
    name: 'Both added',
    lang: 'typescript',
    base: `import { Injectable } from '@nestjs/common';

@Injectable()
export class Cart {
  private lines: Line[] = [];

  add(line: Line) {
    this.lines.push(line);
  }
}
`,
    left: `import { Injectable, Logger } from '@nestjs/common';

@Injectable()
export class Cart {
  private lines: Line[] = [];

  add(line: Line) {
    this.lines.push(line);
  }

  clear() {
    this.lines = [];
  }
}
`,
    right: `import { Injectable, NotFoundException } from '@nestjs/common';

@Injectable()
export class Cart {
  private lines: Line[] = [];

  add(line: Line) {
    this.lines.push(line);
  }

  find(code: string) {
    const line = this.lines.find((l) => l.code === code);
    if (!line) throw new NotFoundException(code);
    return line;
  }
}
`,
  },
  {
    name: 'Same line',
    lang: 'python',
    base: `def read(path, sep=";"):
    with open(path) as file:
        return list(csv.reader(file, delimiter=sep))
`,
    left: `def read(path, sep=";", encoding="utf-8"):
    with open(path, encoding=encoding) as file:
        return list(csv.reader(file, delimiter=sep, strict=True))
`,
    right: `def rows(path, sep=";"):
    with open(path, newline="") as source:
        return list(csv.reader(source, delimiter=sep))
`,
  },
  {
    name: 'Moved',
    lang: 'javascript',
    base: `function sum(numbers) {
  let total = 0;
  for (const n of numbers) total += n;
  return total;
}

function average(numbers) {
  return sum(numbers) / numbers.length;
}
`,
    left: `function average(numbers) {
  return sum(numbers) / numbers.length;
}

function sum(numbers) {
  let total = 0;
  for (const n of numbers) total += n;
  return total;
}
`,
    right: `function sum(numbers) {
  let total = 0;
  for (const n of numbers) total += Number(n);
  return total;
}

function average(numbers) {
  if (numbers.length === 0) return 0;
  return sum(numbers) / numbers.length;
}
`,
  },
  {
    name: 'Reformatted',
    lang: 'java',
    base: `class Account {
    void deposit(BigDecimal amount) {
        ledger.write(id, amount, LocalDate.now(), "deposit");
    }
}
`,
    left: `class Account {
    void deposit(BigDecimal amount) {
        ledger.write(
            id,
            amount,
            LocalDate.now(),
            "deposit"
        );
    }
}
`,
    right: `class Account {
    void deposit(BigDecimal amount) {
        ledger.write(id, amount, clock.today(), "deposit");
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
    name: 'Real conflict',
    lang: 'go',
    base: `func Connect(addr string) (*Conn, error) {
	wait := 5 * time.Second
	return dial(addr, wait, 3)
}
`,
    left: `func Connect(addr string) (*Conn, error) {
	wait := 10 * time.Second
	return dial(addr, wait, 5)
}
`,
    right: `func Connect(ctx context.Context, addr string) (*Conn, error) {
	wait := 30 * time.Second
	return dial(addr, wait, 3)
}
`,
  },
];

export const SAMPLES = lang === 'tr' ? TR : EN;

'use strict';

const { EventEmitter } = require('events');
const path = require('path');
const { ölç, yaz } = require('./gunluk');

const VARSAYILAN = { sinir: 4, bekle: 250, dene: 3 }; // ms

/**
 * Aynı anda en çok `sinir` iş çalıştırır.
 */
class Kuyruk extends EventEmitter {
  constructor(ayar = {}) {
    super();
    this.ayar = { ...VARSAYILAN, ...ayar };
    this.bekleyen = [];
    this.calisan = 0;
  }

  get bos() {
    return this.bekleyen.length === 0 && this.calisan === 0;
  }

  // İşi sıraya koyar.
  ekle(is, oncelik = 0) {
    return new Promise((tamam, hata) => {
      this.bekleyen.push({ is, oncelik, tamam, hata });
      this.bekleyen.sort((a, b) => b.oncelik - a.oncelik);
      this.ilerle();
    });
  }

  async ilerle() {
    if (this.calisan >= this.ayar.sinir) return;
    const sira = this.bekleyen.shift();
    if (!sira) {
      this.emit('bos');
      return;
    }
    this.calisan += 1;
    for (let kez = 1; ; kez++) {
      try {
        sira.tamam(await sira.is(kez));
        break;
      } catch (hata) {
        if (kez >= this.ayar.dene) {
          sira.hata(hata);
          break;
        }
        await uyu(this.ayar.bekle * 2 ** kez);
      }
    }
    this.calisan -= 1;
    this.ilerle();
  }
}

function uyu(ms) {
  return new Promise((tamam) => setTimeout(tamam, ms));
}

function dosyaAdi(yol, uzanti) {
  return path.basename(yol, uzanti)
    .replace(/[^a-z0-9]+/gi, '-')
    .toLowerCase();
}

module.exports = {
  Kuyruk,
  dosyaAdi,
  uyu,
  surum: `v${VARSAYILAN.dene}`
};

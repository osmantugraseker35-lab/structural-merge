import { Injectable, Logger } from '@nestjs/common';
import type { Repository } from 'typeorm';
import { Urun, Kampanya } from './urun.entity';

export type Para = { kurus: number; birim: 'TRY' | 'EUR' };

export interface Satir {
  urun: Urun;
  adet: number;
  not?: string;
}

export enum Durum {
  Acik = 'acik',
  Odendi = 'odendi',
  Iptal = 'iptal',
}

const KDV: Record<string, number> = {
  gida: 0.01,
  kitap: 0,
  diger: 0.2,
};

@Injectable()
export class SepetServisi {
  private readonly log = new Logger(SepetServisi.name);
  private satirlar: Satir[] = [];
  durum: Durum = Durum.Acik;

  constructor(
    private readonly urunler: Repository<Urun>,
    private readonly kampanyalar: Repository<Kampanya>,
  ) {}

  async ekle(id: string, adet = 1): Promise<Satir> {
    const urun = await this.urunler.findOneBy({ id });
    if (!urun) throw new Error(`Ürün yok: ${id}`);
    const eski = this.satirlar.find((satir) => satir.urun.id === id);
    if (eski) {
      eski.adet += adet;
      return eski;
    }
    const satir: Satir = { urun, adet };
    this.satirlar.push(satir);
    return satir;
  }

  /** KDV dahil toplam. */
  toplam(): Para {
    const kurus = this.satirlar.reduce((toplam, { urun, adet }) => {
      const oran = KDV[urun.tur] ?? KDV.diger;
      return toplam + Math.round(urun.fiyat * adet * (1 + oran));
    }, 0);
    return { kurus, birim: 'TRY' };
  }

  bosalt(): void {
    this.log.debug(`${this.satirlar.length} satır silindi`);
    this.satirlar = [];
    this.durum = Durum.Iptal;
  }
}

export function yaz<T extends Para>({ kurus, birim }: T, dil: string = 'tr-TR'): string {
  return new Intl.NumberFormat(dil, { style: 'currency', currency: birim }).format(kurus / 100);
}

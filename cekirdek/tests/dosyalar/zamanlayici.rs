//! Belirli aralıklarla iş çalıştırır.

use std::collections::{BinaryHeap, HashMap};
use std::time::{Duration, Instant};

/// En çok bekleyen iş.
const SINIR: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum Hata {
    Dolu,
    Yok(u32),
    Gec { ne_kadar: Duration },
}

#[derive(Debug)]
pub struct Is {
    pub ad: String,
    pub aralik: Duration,
    sonraki: Instant,
}

pub trait Saat {
    fn simdi(&self) -> Instant;
}

#[derive(Default)]
pub struct Zamanlayici {
    isler: HashMap<u32, Is>,
    sira: BinaryHeap<(std::cmp::Reverse<Instant>, u32)>,
    son: u32,
}

impl Zamanlayici {
    pub fn yeni() -> Self {
        Self::default()
    }

    /// İşi ekler, numarasını döner.
    pub fn ekle(&mut self, ad: &str, aralik: Duration, saat: &impl Saat) -> Result<u32, Hata> {
        if self.isler.len() >= SINIR {
            return Err(Hata::Dolu);
        }
        self.son += 1;
        let sonraki = saat.simdi() + aralik;
        self.isler.insert(self.son, Is { ad: ad.to_owned(), aralik, sonraki });
        self.sira.push((std::cmp::Reverse(sonraki), self.son));
        Ok(self.son)
    }

    pub fn sil(&mut self, no: u32) -> Result<Is, Hata> {
        self.isler.remove(&no).ok_or(Hata::Yok(no))
    }

    // Vakti gelenleri sırayla verir.
    pub fn gelenler(&mut self, simdi: Instant) -> Vec<u32> {
        let mut cikan = Vec::new();
        while let Some(&(std::cmp::Reverse(vakit), no)) = self.sira.peek() {
            if vakit > simdi {
                break;
            }
            self.sira.pop();
            match self.isler.get_mut(&no) {
                None => continue,
                Some(is) => {
                    is.sonraki = vakit + is.aralik;
                    self.sira.push((std::cmp::Reverse(is.sonraki), no));
                    cikan.push(no);
                }
            }
        }
        cikan
    }
}

impl std::fmt::Display for Hata {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Hata::Dolu => write!(f, "en çok {SINIR} iş eklenebilir"),
            Hata::Yok(no) => write!(f, "{no} numaralı iş yok"),
            Hata::Gec { ne_kadar } => write!(f, "{} ms gecikti", ne_kadar.as_millis()),
        }
    }
}

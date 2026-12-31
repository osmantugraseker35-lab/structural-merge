# Structural Merge

[Türkçe](#türkçe-kaynak)

A git merge driver that resolves conflicts by looking at the structure of the code instead of its lines. When two people change different arguments on one line, add different functions in the same place, or one moves a function the other edits, git stops and kaynak merges. It knows JavaScript, TypeScript, TSX, Python, Java, C#, Go, Rust and JSON. [Try it in the browser](https://osmantugraseker35-lab.github.io/structural-merge/).

```sh
cargo install --git https://github.com/osmantugraseker35-lab/structural-merge kaynak
kaynak kur     # use it for merges in this repository
kaynak coz     # or resolve the conflicts of a merge in progress
```

On 1,503 files that git left conflicted in 10 open source repositories not looked at during development, it resolved 737, and 630 of those match what the person committed that day. mergiraf 0.20 resolved 739 with 595 matching.

## Download

If you use the old `kaynak.exe`, it cannot update itself: download `structural-merge.exe` once by hand. Your saved data stays.

[structural-merge.exe](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe) for Windows runs the same page as the browser demo, no installation. It is unsigned, so Windows warns on first launch: "More info", then "Run anyway". It needs WebView2, which Windows 11 includes, and checks GitHub for an update once at each launch.

## Türkçe: kaynak

Git çakışmalarını satırlara değil kodun yapısına bakarak çözen birleştirme aracı. İki kişi aynı satırdaki iki ayrı argümanı değiştirdiğinde, aynı yere iki ayrı işlev eklediğinde ya da biri işlevi taşırken öteki içini düzelttiğinde git durur, kaynak birleştirir. Rust ile yazıldı, `git merge`, `rebase` ve `cherry-pick` sırasında kendiliğinden çalışır.

*[English summary below](#english)*

**[Tarayıcıda dene](https://osmantugraseker35-lab.github.io/structural-merge/)**

![Deneme sayfası](docs/sayfa.png)

JavaScript, TypeScript, TSX, Python, Java, C#, Go, Rust ve JSON tanır. Öbür dosyalarda git'in kendi birleştirmesi geçerlidir.

## İndir

Eski `kaynak.exe` dosyasını kullanıyorsan kendini güncelleyemez: `structural-merge.exe` dosyasını bir kez elle indir. Kayıtların durur.

Windows için [structural-merge.exe](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe): indirip çift tıkla, kurulum istemez. Deneme sayfasının aynısıdır.

Exe imzasız olduğu için Windows ilk açılışta uyarır: "Ek bilgi", sonra "Yine de çalıştır". WebView2 ister, Windows 11'de hazır gelir. Her açılışta bir kez yeni sürüm için GitHub'a bakar.

## Kurulum

Rust 1.98 ya da yenisi ve bir C derleyicisi gerekir.

```
cargo install --git https://github.com/osmantugraseker35-lab/structural-merge kaynak
```

```
kaynak kur             bu depoda birleştirmeleri üstlenir
kaynak kur --genel     bütün depolarda
kaynak kaldir          git'i eski hâline döndürür
```

`kur`, git ayarına bir birleştirme sürücüsü ekler ve uzantıları `.git/info/attributes` dosyasına yazar, depodaki dosyalara dokunmaz. Program sonradan silinirse ya da bir dosyayı okuyamazsa git'in kendi birleştirmesi devreye girer.

Kurmadan, o an süren birleştirmede de kullanılabilir:

```
kaynak coz             git'in bıraktığı çakışmaları çözer
kaynak coz --ekle      çakışması kalmayanları `git add` ile işaretler
```

Elle düzeltmeye başladığın dosyayı `coz` atlar, baştan yazması için `--zorla` gerekir.

## Nasıl birleştiriyor

Önce git'in sonucuna bakar. Çakışma yoksa orada biter, çakışma varsa üç sürümü de [tree-sitter](https://tree-sitter.github.io) ile ağaca çevirir ve ağacı yukarıdan aşağı birleştirir:

- Üç sürümün düğümleri eşlenir. Bildirimler adından tanınır, bu yüzden yeri değişen işlev bulunur. Adı değişen, içeriğinin yarısı aynı kaldıysa bulunur.
- Bir düğümü yalnızca bir taraf değiştirdiyse o alınır. İkisi de değiştirdiyse düğümün içine inilir.
- Aynı yere eklenen bildirimler, `import` adları ve nesne anahtarları yan yana konur, çünkü sıraları anlamı değiştirmez. Aynı yere eklenen iki ayrı deyimin sırası önemlidir, orada çakışma bırakılır.
- Bir taraf çağrılan işlevi, öteki argüman sayısını değiştirdiyse ya da iki taraf da bir sayı listesine (sürüm, renk, koordinat) dokunduysa birleştirmez. `(3, 1, 0)` ile `(3, 0, 2)`den `(3, 1, 2)` çıkmamalı.
- Yorumlar, süsleyiciler ve satır sonu notları ait oldukları bildirimle gezer.
- Metin ağaçtan yeniden üretilmez, parçalar sürümlerden olduğu gibi alınır. Dokunulmamış yerin biçimi değişmez.

Çıkan metin yeniden ayrıştırılır ve beklenen ağaçla karşılaştırılır. Tutmuyorsa, bir bildirim iki tarafta olduğundan fazla geçiyorsa ya da kalan çakışma git'inkinden büyükse git'in sonucu bırakılır.

## Ölçümler

Açık kaynak depolardaki eski birleştirmeler yeniden yapıldı ve git'in çakışmayla bıraktığı dosyalar toplandı. Sonuç, o gün birleştiren kişinin kaydettiği dosyayla karşılaştırıldı. "Aynı" sayılırken boşluklar ve bildirimlerin sırası önemsenmedi. Yanında aynı işi yapan [mergiraf](https://mergiraf.org) 0.20 var.

Araç geliştirilirken hiç bakılmayan 10 depo (diesel, etcd, mocha, mockito, nunit, pytest, rxjs, scrapy, serilog, webpack), 1.503 dosya:

| | çözdü | insanınkiyle aynı | farklı | kalan çakışan satır |
|---|---|---|---|---|
| kaynak | 737 | 630 | 107 | 34.139 |
| mergiraf | 739 | 595 | 144 | 38.525 |

Geliştirirken bakılan 16 depo (express, nest, typeorm, celery, django-rest-framework, jedis, AutoMapper ve başkaları), 2.172 dosya:

| | çözdü | insanınkiyle aynı | farklı | kalan çakışan satır |
|---|---|---|---|---|
| kaynak | 893 | 632 | 261 | 35.814 |
| mergiraf | 884 | 574 | 310 | 53.868 |

"Farklı" her zaman yanlış demek değil: birleştiren kişi çoğu zaman sürüm numarası yükseltmiş ya da birleştirirken kod da değiştirmiş. Örnekler okunurken iki yanlış birleştirme bulundu (`parser.apply` çağrısı webpack'te, sürüm demeti celery'de) ve çağrı ile sayı listesi kuralları bunun üzerine eklendi. Tablolar kurallardan sonrasını gösterir; kurallardan önce ilk tablodaki sayılar 739, 631 ve 108'di. Bütün farklar tek tek okunmadı.

mergiraf JavaScript'te daha çok dosya çözüyor (224'e 195), kaynak C# ve Python'da.

Dosyaların yarısı 15 milisaniyeden kısa sürüyor. En uzunu webpack'in üretilmiş bir dosyasıydı, 1,8 saniye. Ölçüm `cargo run --release -p olcum -- <depo.git>...` ile tekrarlanır.

## Sınırlar

- Anlam çakışmasını göremez. Bir taraf işlevin adını değiştirip öteki yeni bir yerde eski adıyla çağırdıysa ikisi de alınır, kod derlenmez. Birleştirmeden sonra testleri çalıştırmak yine gerekir.
- Bir taraf bütün dosyanın girintisini değiştirdiyse ötekinin eklediği satırlar eski girintisiyle kalır.
- Üç sürümden birinin sözdizimi bozuksa ya da dosya 4 MB'tan büyükse git'in sonucu kalır.
- `package-lock.json` bilerek dışarıda, onu birleştirmek yerine yeniden üretmek gerekir.

## Geliştirme

```
cargo test                       birim testleri, rastgele değişiklikler, geçici depolarda gerçek git merge
cd web && npm ci && npm run wasm
npm test && npm run dev          deneme sayfası
```

`cekirdek/` birleştirmenin kendisi, `komut/` git'e bağlanan program, `tarayici/` ve `web/` deneme sayfası, `olcum/` ölçüm. Rastgele testler dosyalara gelişigüzel değişiklik yapıp her birleştirmede tutması gereken kuralları dener: tek taraf değiştirdiyse sonuç odur, iki taraf aynıysa sonuç aynıdır, taraflar yer değiştirince sonucun içeriği değişmez.

MIT lisanslı.

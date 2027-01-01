# Structural Merge

A git merge driver that resolves conflicts by the structure of the code.

**[Open in the browser](https://osmantugraseker35-lab.github.io/structural-merge/?lang=en)** · **[Download for Windows](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe)**

English · [Türkçe](#türkçe-kaynak)

![Structural Merge](docs/screenshot-en.webp)

It is a git merge driver that resolves conflicts by looking at the structure of the code instead of its lines. When two people change different arguments on one line, add different functions in the same place, or one moves a function the other edits, git stops and this tool merges. It is written in Rust and runs on its own during `git merge`, `rebase` and `cherry-pick`. In Turkish the app is called kaynak; the command is `kaynak`.

It knows JavaScript, TypeScript, TSX, Python, Java, C#, Go, Rust and JSON. For other files git's own merge applies.

## Download

For Windows: [structural-merge.exe](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe). Download and double-click; no installation. It is the same page as the browser demo.

It is unsigned, so Windows warns on first launch: "More info", then "Run anyway". It needs WebView2, which Windows 11 includes, and checks GitHub for a new version once at each launch.

If you use the old `kaynak.exe`, it cannot update itself: download `structural-merge.exe` once by hand. Your saved data stays.

## Installation

Needs Rust 1.98 or newer and a C compiler.

```
cargo install --git https://github.com/osmantugraseker35-lab/structural-merge kaynak-komut
```

```
kaynak install             take over merges in this repository
kaynak install --global    in all repositories
kaynak uninstall           restore git as it was
```

`install` adds a merge driver to the git config and writes the extensions into `.git/info/attributes`; it does not touch the files in the repository. If the program is later deleted, or cannot read a file, git's own merge takes over.

It can also be used on a merge already in progress, without installing the driver:

```
kaynak resolve           resolve the conflicts git left
kaynak resolve --add     mark files with no conflicts left with `git add`
```

`resolve` skips a file you have started fixing by hand; `--force` makes it write it again. The command line writes in English; `--lang tr` switches to Turkish, and `install --lang tr` keeps the merge driver Turkish too.

## How it merges

It looks at git's result first. With no conflict it stops there; with a conflict it parses all three versions with [tree-sitter](https://tree-sitter.github.io) and merges the trees from the top down:

- Nodes of the three versions are matched. Declarations are recognised by name, so a moved function is found. A renamed one is found if half of its content stayed the same.
- If only one side changed a node, that is taken. If both did, it goes inside the node.
- Declarations added in the same place, `import` names and object keys are put side by side, because their order does not change meaning. The order of two separate statements added in the same place matters, so a conflict is left there.
- If one side changed the called function and the other the number of arguments, or both touched a list of numbers (version, colour, coordinate), it does not merge. `(3, 1, 2)` must not come out of `(3, 1, 0)` and `(3, 0, 2)`.
- Comments, decorators and end-of-line notes travel with the declaration they belong to.
- The text is not regenerated from the tree; pieces are taken from the versions as they are. The formatting of untouched places does not change.

The output is parsed again and compared with the expected tree. If it does not match, if a declaration appears more often than on the two sides, or if the remaining conflict is larger than git's, git's result is kept.

## Measurements

Old merges in open source repositories were redone and the files git left conflicted were collected. The result was compared with the file the person merging committed that day. Whitespace and declaration order were ignored when counting "same". Next to it is [mergiraf](https://mergiraf.org) 0.20, which does the same job.

10 repositories never looked at during development (diesel, etcd, mocha, mockito, nunit, pytest, rxjs, scrapy, serilog, webpack), 1,503 files:

| | resolved | same as the person's | different | conflicting lines left |
|---|---|---|---|---|
| kaynak | 737 | 630 | 107 | 34,139 |
| mergiraf | 739 | 595 | 144 | 38,525 |

16 repositories looked at during development (express, nest, typeorm, celery, django-rest-framework, jedis, AutoMapper and others), 2,172 files:

| | resolved | same as the person's | different | conflicting lines left |
|---|---|---|---|---|
| kaynak | 893 | 632 | 261 | 35,814 |
| mergiraf | 884 | 574 | 310 | 53,868 |

"Different" does not always mean wrong: the person merging often bumped a version number or changed code while merging. Reading samples turned up two wrong merges (a `parser.apply` call in webpack, a version tuple in celery), and the call and number list rules were added because of them. The tables show results after the rules; before them the numbers in the first table were 739, 631 and 108. Not every difference was read one by one.

mergiraf resolves more files in JavaScript (224 to 195), this tool in C# and Python.

Half of the files take under 15 milliseconds. The longest was a generated file in webpack, 1.8 seconds. The measurement is repeated with `cargo run --release -p olcum -- <repo.git>...`.

## Limits

- It cannot see semantic conflicts. If one side renames a function and the other calls it by the old name somewhere new, both are taken and the code does not compile. You still need to run the tests after a merge.
- If one side changed the indentation of the whole file, lines added by the other keep their old indentation.
- If one of the three versions has broken syntax or the file is larger than 4 MB, git's result stays.
- `package-lock.json` is deliberately left out; regenerate it instead of merging it.

## Development

```
cargo test                       unit tests, random edits, real git merge in temporary repositories
cd web && npm ci && npm run wasm
npm test && npm run dev          demo page
```

`cekirdek/` is the merge itself, `komut/` the program that connects to git, `tarayici/` and `web/` the demo page, `olcum/` the measurement. The random tests make arbitrary edits to files and check rules that must hold in every merge: if only one side changed, the result is that side; if both sides are equal, the result is equal; swapping the sides does not change the content of the result.

MIT license.

---

# Türkçe: kaynak

Git çakışmalarını kodun yapısına bakarak çözen birleştirme aracı.

**[Tarayıcıda aç](https://osmantugraseker35-lab.github.io/structural-merge/?lang=tr)** · **[Windows için indir](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe)**

[English](#structural-merge) · Türkçe

![Structural Merge, Türkçe arayüz](docs/screenshot-tr.webp)

Git çakışmalarını satırlara değil kodun yapısına bakarak çözen birleştirme aracı. İki kişi aynı satırdaki iki ayrı argümanı değiştirdiğinde, aynı yere iki ayrı işlev eklediğinde ya da biri işlevi taşırken öteki içini düzelttiğinde git durur, kaynak birleştirir. Rust ile yazıldı, `git merge`, `rebase` ve `cherry-pick` sırasında kendiliğinden çalışır.

JavaScript, TypeScript, TSX, Python, Java, C#, Go, Rust ve JSON tanır. Öbür dosyalarda git'in kendi birleştirmesi geçerlidir.

## İndir

Eski `kaynak.exe` dosyasını kullanıyorsan kendini güncelleyemez: `structural-merge.exe` dosyasını bir kez elle indir. Kayıtların durur.

Windows için [structural-merge.exe](https://github.com/osmantugraseker35-lab/structural-merge/releases/latest/download/structural-merge.exe): indirip çift tıkla, kurulum istemez. Deneme sayfasının aynısıdır.

Exe imzasız olduğu için Windows ilk açılışta uyarır: "Ek bilgi", sonra "Yine de çalıştır". WebView2 ister, Windows 11'de hazır gelir. Her açılışta bir kez yeni sürüm için GitHub'a bakar.

## Kurulum

Rust 1.98 ya da yenisi ve bir C derleyicisi gerekir.

```
cargo install --git https://github.com/osmantugraseker35-lab/structural-merge kaynak-komut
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

Elle düzeltmeye başladığın dosyayı `coz` atlar, baştan yazması için `--zorla` gerekir. Komut satırı İngilizce yazar; `--lang tr` ile Türkçeye geçer, `kur --lang tr` birleştirme sürücüsünü de Türkçe kurar.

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

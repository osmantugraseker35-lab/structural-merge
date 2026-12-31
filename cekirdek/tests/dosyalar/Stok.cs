using System;
using System.Collections.Generic;
using System.Linq;

namespace Ornek.Depo
{
    public enum Birim { Adet, Kilo, Litre }

    public record Kalem(string Kod, string Ad, Birim Birim, decimal Miktar);

    /// <summary>Raftaki ürünler.</summary>
    public class Stok : IDisposable
    {
        private readonly Dictionary<string, Kalem> _kalemler = new();
        private readonly Action<string> _yaz;

        public event EventHandler<Kalem> Azaldi;

        public Stok(Action<string> yaz)
        {
            _yaz = yaz ?? throw new ArgumentNullException(nameof(yaz));
        }

        public decimal EnAz { get; set; } = 5;

        public int Sayi => _kalemler.Count;

        public void Ekle(Kalem kalem)
        {
            if (_kalemler.TryGetValue(kalem.Kod, out var eski))
            {
                kalem = eski with { Miktar = eski.Miktar + kalem.Miktar };
            }
            _kalemler[kalem.Kod] = kalem;
            _yaz($"{kalem.Ad}: {kalem.Miktar}");
        }

        // Yeterli değilse hiç düşmez.
        public bool Dus(string kod, decimal miktar)
        {
            if (!_kalemler.TryGetValue(kod, out var kalem) || kalem.Miktar < miktar)
            {
                return false;
            }
            var yeni = kalem with { Miktar = kalem.Miktar - miktar };
            _kalemler[kod] = yeni;
            if (yeni.Miktar < EnAz)
            {
                Azaldi?.Invoke(this, yeni);
            }
            return true;
        }

        public IEnumerable<string> Bitenler()
        {
            return from kalem in _kalemler.Values
                   where kalem.Miktar == 0
                   orderby kalem.Ad
                   select kalem.Ad;
        }

        public void Dispose()
        {
            _kalemler.Clear();
        }
    }
}

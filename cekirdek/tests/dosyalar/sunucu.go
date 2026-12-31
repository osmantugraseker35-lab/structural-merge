package main

import (
	"encoding/json"
	"log"
	"net/http"
	"sync"
	"time"
)

const (
	adres  = ":8080"
	sinir  = 100
	bekler = 5 * time.Second
)

// Not tek bir kayıttır.
type Not struct {
	ID    int       `json:"id"`
	Metin string    `json:"metin"`
	Zaman time.Time `json:"zaman"`
}

type Depo struct {
	kilit  sync.RWMutex
	notlar map[int]Not
	son    int
}

func YeniDepo() *Depo {
	return &Depo{notlar: make(map[int]Not)}
}

func (d *Depo) Ekle(metin string) (Not, bool) {
	d.kilit.Lock()
	defer d.kilit.Unlock()
	if len(d.notlar) >= sinir {
		return Not{}, false
	}
	d.son++
	not := Not{ID: d.son, Metin: metin, Zaman: time.Now()}
	d.notlar[not.ID] = not
	return not, true
}

func (d *Depo) Hepsi() []Not {
	d.kilit.RLock()
	defer d.kilit.RUnlock()
	liste := make([]Not, 0, len(d.notlar))
	for _, not := range d.notlar {
		liste = append(liste, not)
	}
	return liste
}

// ServeHTTP okuma ve eklemeyi karşılar.
func (d *Depo) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	switch r.Method {
	case http.MethodGet:
		json.NewEncoder(w).Encode(d.Hepsi())
	case http.MethodPost:
		var gelen Not
		if err := json.NewDecoder(r.Body).Decode(&gelen); err != nil {
			http.Error(w, "okunamadı", http.StatusBadRequest)
			return
		}
		not, oldu := d.Ekle(gelen.Metin)
		if !oldu {
			w.WriteHeader(http.StatusInsufficientStorage)
			return
		}
		json.NewEncoder(w).Encode(not)
	default:
		w.WriteHeader(http.StatusMethodNotAllowed)
	}
}

func main() {
	sunucu := &http.Server{Addr: adres, Handler: YeniDepo(), ReadTimeout: bekler}
	log.Fatal(sunucu.ListenAndServe())
}

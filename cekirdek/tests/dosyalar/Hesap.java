package com.ornek.banka;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.List;

/** Tek para birimli hesap. */
public class Hesap implements Comparable<Hesap> {
    private static final BigDecimal SINIR = new BigDecimal("5000.00");

    private final String no;
    private BigDecimal bakiye = BigDecimal.ZERO;
    private final List<Hareket> hareketler = new ArrayList<>();

    public enum Tur { YATAN, CEKILEN, FAIZ }

    public record Hareket(LocalDate gun, Tur tur, BigDecimal tutar) {}

    public Hesap(String no) {
        this.no = no;
    }

    public Hesap(String no, BigDecimal bakiye) {
        this(no);
        this.bakiye = bakiye;
    }

    public String getNo() {
        return no;
    }

    public synchronized void yatir(BigDecimal tutar) {
        if (tutar.signum() <= 0) {
            throw new IllegalArgumentException("Tutar artı olmalı: " + tutar);
        }
        bakiye = bakiye.add(tutar);
        hareketler.add(new Hareket(LocalDate.now(), Tur.YATAN, tutar));
    }

    // Günlük sınır her çekimde baştan hesaplanır.
    public synchronized boolean cek(BigDecimal tutar) {
        BigDecimal bugun = BigDecimal.ZERO;
        for (Hareket hareket : hareketler) {
            if (hareket.tur() == Tur.CEKILEN && hareket.gun().equals(LocalDate.now())) {
                bugun = bugun.add(hareket.tutar());
            }
        }
        if (bugun.add(tutar).compareTo(SINIR) > 0 || bakiye.compareTo(tutar) < 0) {
            return false;
        }
        bakiye = bakiye.subtract(tutar);
        hareketler.add(new Hareket(LocalDate.now(), Tur.CEKILEN, tutar));
        return true;
    }

    @Override
    public int compareTo(Hesap other) {
        return no.compareTo(other.no);
    }

    @Override
    public String toString() {
        return String.format("%s: %s", no, bakiye);
    }
}

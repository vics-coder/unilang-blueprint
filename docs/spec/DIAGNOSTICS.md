# DIAGNOSTICS v0.1

Setiap diagnostic: **kode stabil**, severity, **span** utama, pesan, dan saran
bila ada (aturan keras AGENT.md: input pengguna tidak boleh membuat compiler
panic; keluarkan diagnostic berkode dan ber-span). Dokumen ini menetapkan kode
awal; kode baru ditambah di sini sebelum dipakai.

## Format tampilan

```text
error[UL0201]: literal integer 3000000000 di luar rentang tipe akhir `Int32`
  --> main.ul:3:19
   |
 3 |     let x: Int32 = 3000000000
   |                    ^^^^^^^^^^
   |
   = bantuan: beri anotasi tipe `Int64` atau kurangi nilai
```

- `severity[kode]: pesan` pada baris pertama; severity: `error`, `warning`,
  `lint` (lint tidak mengganti kode keluar).
- `--> file:baris:kolom`, kolom dan baris 1-based; caret `^` sepanjang span.
- `= bantuan` / `= catatan` opsional, boleh lebih dari satu.

## Rentang kode

| Rentang | Area |
|---|---|
| `UL0000`–`UL0099` | leksikal dan sintaks |
| `UL0100`–`UL0199` | nama dan scope |
| `UL0200`–`UL0299` | tipe |
| `UL0300`–`UL0399` | ownership dan borrowing |
| `UL0400`–`UL0499` | target dan FFI |
| `UL9000`–`UL9099` | kapabilitas compiler (bukan error program) |

Kode **tidak** diberi arti baru; kode yang tidak lagi relevan dipensiunkan, bukan
dipakai ulang. Nomor boleh bolong untuk pengelompokan.

## Kode awal

### Leksikal dan sintaks (`UL00xx`)
| Kode | Pesan singkat |
|---|---|
| `UL0001` | karakter tidak dikenal |
| `UL0002` | string tidak tertutup |
| `UL0003` | komentar blok tidak tertutup |
| `UL0004` | escape tidak valid dalam string |
| `UL0010` | token tidak terduga |
| `UL0011` | token tertentu diharapkan |
| `UL0012` | kondisi `if`/`while`/`for`/`match` diakhiri newline sebelum `{` (gaya K&R wajib, lihat SYNTAX.md) |
| `UL0013` | struct literal tanpa kurung di kepala kontrol alur (D-07) |
| `UL0014` | tanda kurung/kurung kurawal tidak seimbang |

### Nama dan scope (`UL01xx`)
| Kode | Pesan singkat |
|---|---|
| `UL0100` | nama tidak ditemukan |
| `UL0101` | definisi duplikat dalam scope yang sama |
| `UL0102` | pemakaian sebelum inisialisasi |
| `UL0103` | akses ke item non-publik dari luar modul |

### Tipe (`UL02xx`)
| Kode | Pesan singkat |
|---|---|
| `UL0200` | ketidakcocokan tipe (expected vs found) |
| `UL0201` | literal numerik di luar rentang tipe akhir, termasuk literal negatif (D-04) |
| `UL0202` | tipe tidak didukung target yang dipilih |
| `UL0203` | operand tidak valid untuk operator |
| `UL0204` | kondisi `if`/`while`/`match` bukan `Bool` |
| `UL0205` | return path tidak lengkap atau tipe balikan salah |
| `UL0206` | assignment ke binding immutable (`let`) |
| `UL0207` | callee bukan fungsi atau jumlah/tipe argumen salah |

### Ownership dan borrowing (`UL03xx`, aktif sejak F3)
| Kode | Pesan singkat |
|---|---|
| `UL0300` | use-after-move |
| `UL0301` | `&`/`&mut` di luar parameter fungsi (D-25) |
| `UL0302` | variabel yang dipinjam `&mut` dipakai sebagai argumen lain dalam panggilan yang sama (D-25) |
| `UL0303` | variabel yang dipinjam `&` dipindah atau dipinjam `&mut` (D-25) |
| `UL0304` | dua `&mut` aktif pada nilai yang sama |

### Target dan FFI (`UL04xx`)
| Kode | Pesan singkat |
|---|---|
| `UL0400` | API tidak tersedia di target terpilih (lihat LANGUAGE_SPEC.md) |
| `UL0401` | tipe tidak didukung pada boundary FFI |
| `UL0402` | `extern` ABI tidak didukung target |

### Kapabilitas compiler (`UL90xx`)
| Kode | Pesan singkat |
|---|---|
| `UL9001` | fitur belum didukung pada fase ini |
| `UL9002` | tool eksternal tidak ditemukan (mis. clang untuk jalur F1) |
| `UL9003` | tool eksternal gagal (keluar non-nol) |
| `UL9004` | file input tidak bisa dibaca |

## Hubungan dengan test

Format header test (`// expect:`, `// error: KODE @ baris`) ditetapkan di
[CONFORMANCE_TESTS](CONFORMANCE_TESTS.md); kode pada header wajib terdaftar di
dokumen ini.

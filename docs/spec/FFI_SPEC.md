# FFI_SPEC v0.1 (draft)

C ABI adalah fondasi. Tidak dijanjikan interoperabilitas langsung untuk semua tipe.

| Ekosistem | Integrasi |
|---|---|
| C | C ABI |
| C++ | C ABI + generated binding |
| Rust | C ABI / generated FFI |
| Kotlin, Java | JNI |
| Swift | C ABI / Objective-C |
| C# | P/Invoke |
| Python | CPython extension API |
| JavaScript | Wasm / JS binding |

```rust
extern "C" {
    fn native_calculate(a: Int32, b: Int32) -> Int32
}

fn main() {
    let result = unsafe { native_calculate(10, 20) }
    print(result)
}
```

## Aturan boundary
- Memanggil fungsi `extern` wajib `unsafe`.
- Hanya tipe dengan layout C yang boleh melintas (anotasi layout ditentukan sebelum F3-08).
- Kepemilikan memori ditulis eksplisit per fungsi: siapa mengalokasi, siapa membebaskan.
- String: pointer + panjang, atau null-terminated yang dikonversi eksplisit.
- Panic tidak boleh melintasi boundary (abort).
- Didokumentasikan: calling convention, error translation, thread safety.

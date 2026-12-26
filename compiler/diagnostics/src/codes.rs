//! Kode diagnostic stabil UniLang.
//!
//! Sumber kebenaran: [DIAGNOSTICS.md](../../docs/spec/DIAGNOSTICS.md). Kode
//! baru wajib ditambah di dokumen spesifikasi sebelum dipakai di sini. Kode
//! yang tidak lagi relevan dipensiunkan, bukan dipakai ulang.

/// Rentang `UL00xx`: leksikal dan sintaks.
pub mod syn {
    /// Karakter tidak dikenal.
    pub const UNKNOWN_CHAR: u32 = 1;
    /// String tidak tertutup.
    pub const UNTERMINATED_STRING: u32 = 2;
    /// Komentar blok tidak tertutup.
    pub const UNTERMINATED_BLOCK_COMMENT: u32 = 3;
    /// Escape tidak valid dalam string.
    pub const INVALID_ESCAPE: u32 = 4;
    /// Token tidak terduga.
    pub const UNEXPECTED_TOKEN: u32 = 10;
    /// Token tertentu diharapkan.
    pub const EXPECTED_TOKEN: u32 = 11;
    /// Kondisi kontrol alur diakhiri newline sebelum `{` (gaya K&R wajib).
    pub const NEWLINE_BEFORE_BRACE: u32 = 12;
    /// Struct literal tanpa kurung di kepala kontrol alur (D-07).
    pub const STRUCT_LIT_IN_COND_HEAD: u32 = 13;
    /// Tanda kurung/kurung kurawal tidak seimbang.
    pub const UNBALANCED_DELIM: u32 = 14;
}

/// Rentang `UL01xx`: nama dan scope.
pub mod name {
    /// Nama tidak ditemukan.
    pub const NOT_FOUND: u32 = 100;
    /// Definisi duplikat dalam scope yang sama.
    pub const DUPLICATE: u32 = 101;
    /// Pemakaian sebelum inisialisasi.
    pub const USE_BEFORE_INIT: u32 = 102;
    /// Akses ke item non-publik dari luar modul.
    pub const PRIVATE_ACCESS: u32 = 103;
}

/// Rentang `UL02xx`: tipe.
pub mod ty {
    /// Ketidakcocokan tipe (expected vs found).
    pub const MISMATCH: u32 = 200;
    /// Literal numerik di luar rentang tipe akhir, termasuk literal negatif (D-04).
    pub const LITERAL_OUT_OF_RANGE: u32 = 201;
    /// Tipe tidak didukung target yang dipilih.
    pub const TYPE_NOT_SUPPORTED: u32 = 202;
    /// Operand tidak valid untuk operator.
    pub const INVALID_OPERAND: u32 = 203;
    /// Kondisi `if`/`while`/`match` bukan `Bool`.
    pub const NON_BOOL_CONDITION: u32 = 204;
    /// Return path tidak lengkap atau tipe balikan salah.
    pub const RETURN_PATH: u32 = 205;
    /// Assignment ke binding immutable (`let`).
    pub const ASSIGN_IMMUTABLE: u32 = 206;
    /// Callee bukan fungsi atau jumlah/tipe argumen salah.
    pub const BAD_CALL: u32 = 207;
}

/// Rentang `UL03xx`: ownership dan borrowing (aktif sejak F3; sebagian D-25
/// sudah diberlakukan sejak F1).
pub mod mem {
    /// Use-after-move.
    pub const USE_AFTER_MOVE: u32 = 300;
    /// `&`/`&mut` di luar parameter fungsi (D-25).
    pub const REF_OUTSIDE_PARAM: u32 = 301;
    /// Variabel dipinjam `&mut` dipakai sebagai argumen lain dalam panggilan
    /// yang sama (D-25).
    pub const MUT_BORROW_ARG: u32 = 302;
    /// Variabel dipinjam `&` dipindah atau dipinjam `&mut` (D-25).
    pub const SHARED_BORROW_MOVE: u32 = 303;
    /// Dua `&mut` aktif pada nilai yang sama.
    pub const DOUBLE_MUT: u32 = 304;
}

/// Rentang `UL04xx`: target dan FFI.
pub mod target {
    /// API tidak tersedia di target terpilih.
    pub const API_MISSING: u32 = 400;
    /// Tipe tidak didukung pada boundary FFI.
    pub const FFI_TYPE: u32 = 401;
    /// `extern` ABI tidak didukung target.
    pub const ABI_UNSUPPORTED: u32 = 402;
}

/// Rentang `UL90xx`: kapabilitas compiler (bukan error program).
pub mod cap {
    /// Fitur belum didukung pada fase ini.
    pub const UNSUPPORTED_FEATURE: u32 = 9001;
    /// Tool eksternal tidak ditemukan (mis. clang untuk jalur F1).
    pub const MISSING_TOOL: u32 = 9002;
    /// Tool eksternal gagal (keluar non-nol).
    pub const TOOL_FAILED: u32 = 9003;
    /// File input tidak bisa dibaca.
    pub const UNREADABLE_INPUT: u32 = 9004;
}

/// Format kode numerik menjadi `UL` + 4 digit (mis. 201 → `UL0201`).
pub fn format_code(code: u32) -> String {
    format!("UL{code:04}")
}

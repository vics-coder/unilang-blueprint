# PACKAGE_SYSTEM (Fase 7)

`ulc` = compiler. `uni` = project/package tool.

## CLI
`uni new | run | build [--release] [--target T] | add | remove | test | bench | fmt | lint | doc | targets`

## Struktur project
```text
my_project/
├── uni.toml
├── uni.lock
├── src/{main.ul, lib.ul, modules/}
├── tests/
├── benches/
├── assets/
├── build/
└── docs/
```

## Manifest
```toml
[package]
name = "my_project"
version = "0.1.0"

[language]
edition = "2027"

[build]
target = "native"
optimization = "debug"

emory]
profile = "native"

[dependencies]
graphics = "1.0"
```

## Wajib
SemVer, lockfile, dependency resolution, registry, paket lokal dan Git, feature flags, verifikasi integritas (hash), build reproducible.

**Build script** menjalankan kode arbitrer: harus opt-in, terlihat oleh pengguna, dan dibatasi (lihat [SECURITY](SECURITY.md)).

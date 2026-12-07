# ECHO-LOOP

**ECHO-LOOP** adalah game puzzle-action 2D *top-down* berbasis **time-loop & klon hantu (Echo)** yang ditulis dengan **Rust** dan **Macroquad**.

Setiap beberapa detik waktu akan ter-reset—atau kamu bisa menekan `SPACE` kapan saja untuk mengunci gerakanmu lebih awal. Rekaman gerakanmu dari loop sebelumnya akan hidup kembali sebagai **Echo (`#1`, `#2`, `#3`)** yang membantumu menginjak saklar (*pressure plate*), membuka pintu berantai, dan mematikan laser untuk mencapai portal keluar!

---

## Cara Menjalankan

Pastikan toolchain Rust (`cargo`) sudah masuk `PATH` (jika baru install via `rustup`, buka terminal baru).

```powershell
# Jalankan game
cargo run

# Jalankan seluruh unit test & integration test (headless, tanpa buka window)
cargo test

# Build release yang teroptimasi
cargo build --release
```

> **Catatan Windows GNU:** `Cargo.toml` mengunci `macroquad = "=0.4.14"` (`miniquad 0.4.8`) agar dapat dikompilasi dan di-*link* langsung secara mandiri dengan target `x86_64-pc-windows-gnu` (tanpa perlu install Visual Studio Build Tools atau MSYS2).

---

## Kontrol

| Tombol | Fungsi |
| :--- | :--- |
| `W` `A` `S` `D` / Arrow Keys | Gerakkan karakter (runner) |
| `SPACE` | Kunci rekaman saat ini sebagai **Echo** & *rewind* lebih awal *(Echo akan bertahan di posisi terakhirnya!)* |
| `R` | Reset level & hapus semua Echo |
| `P` / `N` | Pindah ke level sebelumnya / berikutnya |
| `ESC` | Pause / Resume |
| `ENTER` | Mulai game / lanjut ke level berikutnya |

---

## Daftar 6 Level Kampanye

1. **01. First Echo** *(8s, max 2 Echo)* — Injak saklar `[A]`, spawn Echo, lalu lewati pintu `[A]`.
2. **02. Double Lock** *(9s, max 2 Echo)* — Tahan dua saklar (`[A]` & `[B]`) secara bersamaan.
3. **03. Laser Corridor** *(9s, max 2 Echo)* — Kirim Echo untuk mematikan laser berbahaya sebelum menyeberang.
4. **04. Relay Race** *(10s, max 3 Echo)* — Estafet waktu: Echo `#1` membuka pintu `[A]` supaya Echo `#2` bisa masuk ke saklar `[B]`.
5. **05. Crossfire Vault** *(10s, max 3 Echo)* — Kombinasi 2 laser & 1 pintu brankas dengan 3 channel.
6. **06. Grand Paradox** *(10s, max 3 Echo)* — Finale! Setiap channel punya fungsi ganda (membuka pintu sekaligus mematikan laser).

---

## Arsitektur Modular (Standar Idiomatik Rust)

Semua logika simulasi dipisahkan ke dalam library crate (`src/lib.rs`) tanpa bergantung pada `macroquad`, sehingga bisa diuji secara deterministik lewat `cargo test` pada timestep tetap **60 Hz** (`FIXED_DT = 1.0 / 60.0`).

```text
echo-loop/
├── Cargo.toml               # Konfigurasi paket & dependency (macroquad =0.4.14)
├── Cargo.lock               # Kunci versi dependency agar build reproducible
├── src/
│   ├── lib.rs               # Ekspor seluruh modul simulasi (headless / Macroquad-free)
│   ├── math.rs              # Primitif geometri Vec2 & Rect (AABB)
│   ├── input.rs             # InputState deterministik per simulation tick
│   ├── tile.rs              # TileMap grid 2D & deteksi tabrakan dinding
│   ├── player.rs            # Entitas Player + axis-separated AABB wall sliding
│   ├── echo.rs              # FrameSample, Recording buffer, & playback Echo
│   ├── mechanisms.rs        # Channel, PressurePlate, Door, LaserGate, ExitPortal
│   ├── level.rs             # Schema LevelDef & parser peta ASCII
│   ├── levels.rs            # 6 level kampanye (16x11 tile grid)
│   ├── particles.rs         # Sistem partikel 2D deterministik (trail & burst)
│   ├── world.rs             # GameWorld, state machine layar, rewind & hazard
│   ├── render.rs            # Renderer neon 2D Macroquad + wiring channel & polish
│   ├── ui.rs                # Top HUD, timer bar, slot Echo, & layar modal
│   └── main.rs              # Entry point tipis + fixed-timestep accumulator loop
└── tests/
    └── gameplay_test.rs     # Integration test end-to-end (termasuk solusi Level 1 & 3)
```

---

## Panduan Belajar Step-by-Step dari Riwayat Git Commit

Repositori ini dibangun secara bertahap dengan **34 commit atomik** (mengikuti konvensi *Conventional Commits*) supaya kamu bisa mempelajari cara menyusun game Rust dari nol:

```powershell
# Lihat urutan semua commit dari awal sampai selesai
git log --oneline --reverse

# Inspeksi perubahan kode pada 1 commit tertentu
git show <hash_commit>

# Lihat hanya daftar file yang diubah tiap commit
git log --stat --reverse
```

**Urutan fase belajar:**
1. **Setup proyek** (`chore:`): inisialisasi Cargo, `.gitignore`, dependency `macroquad`, dan `Cargo.lock`.
2. **Fondasi & Fisika** (`math`, `input`, `tile`, `player`): `struct`, `impl`, trait operator (`Add`/`Sub`/`Mul`), dan AABB *wall sliding*.
3. **Mekanik Inti Time-Loop** (`echo`, `mechanisms`, `level`): `Vec<FrameSample>`, `Option`/`Result`, `enum`, dan *pattern matching*.
4. **Simulasi & Level** (`world`, `levels`, `particles`): fixed timestep, state machine, dan desain 6 puzzle ASCII.
5. **Visual, UI & Polish** (`render`, `ui`, `app`, `polish`): pemisahan render dari logic, HUD, *screen shake*, *flash*, dan *countdown ring*.
6. **Testing & Dokumentasi** (`test`, `docs`): integration test di `tests/` dan `README.md`.

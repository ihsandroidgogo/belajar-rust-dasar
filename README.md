# Belajar Rust

Buat project baru :

```bash
cargo new nama_project_kamu
```

Lalu tinggal jalankan :

```bash
cargo run
```

maka output nya akan muncul.


Untuk file utama disarankan ada di src/main.rs dan untuk file lain nya bisa di dalam folder src/bin/file_kamu.rs, untuk menjalankan nya bisa seperti ini :

```bash
cargo run --bin bilangan_bulat
```

untuk menjalankan program utama nya berubah sesuai nama project kamu, contoh :

```bash
cargo run --bin hello_cargo
```

Untuk bikin distribution file :

versi dev 
```
cargo build
```

versi release
```
cargo build --release
```
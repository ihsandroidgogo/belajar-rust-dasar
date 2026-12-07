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

----

Didalam Rust, 1 Project hanya bisa menggunakana satu main function.

Oleh karena itu alternatif nya adalah memakai **unit test**.

### Unit Test

Unit test adalah kode yang memang dikhususkan untuk percobaan saja

```
#[test]
fn hello_world_test() {
    println!("Hello, Ayana!");
}
```

Cara jalanin nya
```
cargo test nama_test_function -- --exact
```

atau jika ingin keliatan hasil nya
```
cargo test nama_test_function -- --exact --nocapture
```

**Data Type :**
- Scalar
- Compound


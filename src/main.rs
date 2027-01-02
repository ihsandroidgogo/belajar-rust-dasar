fn main() {
    println!("Hello, world!");
}

#[test] // UNIT TESTING
fn hello_world_test() {
    println!("Hello, Ayana!");
}

#[test]
fn test_variabel(){
    let mut nama = "Mona";
    println!("Hello {nama}!");
    nama = "Dina";
    println!("Hello {nama}!");
}

#[test]
fn explicit(){
    let umur :i32 = 30;
    println!("Umur: {umur}");
}

#[test]
fn konversi_angka(){
    let a : i8 = 10;
    let b : i32 = a as i32;
    println!("Nilai a: {a}, Nilai b: {b}");
}

#[test]
fn hitung_angka(){
    let a = 10;
    let b = 20;
    let c = a + b;
    println!("Hasil penjumlahan: {c}");
}

#[test]
fn bolean(){
    let a = true;
    let b : bool = false;
    println!("Nilai a: {a}, Nilai b: {b}");
}

#[test]
fn augmented_angka(){
    let mut a = 10;
    a += 5;
    println!("Hasil penjumlahan: {a}");
}

#[test]
fn perbandingan(){
    let hasil = 10 > 5;
    println!("Hasil perbandingan: {hasil}");
}

#[test]
fn boolean_operator(){
    let absen: i32 = 70;
    let nilai_akhir: i32 = 80;

    let lulus: bool = absen >= 75;
    let lulus_nilai_akhir: bool = nilai_akhir >= 75;

    let lulus_final: bool = lulus && lulus_nilai_akhir;
    println!("Nilai kelulusan: {lulus_final}");
}

#[test]
fn char_type(){
    let huruf: char = 'A';
    println!("Huruf: {huruf}");
}
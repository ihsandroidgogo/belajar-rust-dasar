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
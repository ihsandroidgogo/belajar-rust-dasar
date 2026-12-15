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
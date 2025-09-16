use lib::submit;
use lib::challenges::c7_weird_assembly_machine::h_n;

const N: u64 = 979607657800000055;
const X: u64 = 10962444957429324784;

fn main() {
    let (n, x) = h_n(N, X, 1_000_000_000_000_000_000u64 - N);
    println!("n = {n}");
    println!("x = {x}");
    submit(n, x).unwrap();
}
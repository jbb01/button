use rug::{Assign, Integer};

const LIMIT: u64 = 1_000_000_000_000u64;
const M: u64 = 1_000_000_000_000u64 - 11;

// x_{n+1} = 1/11 * x mod (10^12 - 11)


pub fn solve(n: u64, x: Integer) -> (u64, Integer) {
    let k = LIMIT - n - 1;
    
    let mut x = x;
    for _ in 0..100 {
        let y = x.to_u128().unwrap();
        x.assign(f(y));
    }

    let a = Integer::from(11).pow_mod(&Integer::from(-1), &Integer::from(M)).unwrap();
    let b = a.pow_mod(&Integer::from(100 * k), &Integer::from(M)).unwrap();

    (LIMIT, x * b % &M)
}

fn f(mut x: u128) -> u128 {
    const A: u128 =   909_090_909_091u128; // (10 * b + 1) / 11
    const B: u128 = 1_000_000_000_000u128; // 10^12
    const C: u128 =   999_999_999_989u128; // b - 11
    const D: u128 =   999_999_999_999u128; // b -  1

    x = x * A % B;
    x = (x * C + D) / B;
    x
}
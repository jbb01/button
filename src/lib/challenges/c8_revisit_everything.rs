use rug::ops::DivRounding;
use rug::Integer;
use std::str::FromStr;
use std::sync::LazyLock;

static PHI: LazyLock<Integer> = LazyLock::new(|| Integer::from_str("4556683258594822402855414380362620295231673046713752880933967889771646856051745784462468117575177892006513392693685616565666555545842363207724851343853529903674824524238732001458342230627654145983386115997227846421784693186847971068054052064").unwrap());
static M: LazyLock<Integer> = LazyLock::new(|| Integer::from_str("4556683258594822402855414380362620295231673046713752880933967889771646856051745784462468117575177892006513392693685616569935833357648393898915677206732580748330214938398411668157941515847730087263301030154072458063812554524260405671629754999").unwrap());
static E: LazyLock<Integer> = LazyLock::new(|| Integer::from(65537));
static TRUTH: LazyLock<Integer> = LazyLock::new(|| Integer::from(42));
const LIMIT: u128 = 100_000_000_000_000_000_000;

pub fn solve(n: u64, x: Integer) -> Result<(u128, Integer), u32> {
    let k = Integer::from(LIMIT - n as u128) * 100;
    let e = E.clone().pow_mod(&k, &PHI).unwrap();
    let w: u32 = x.clone().modulo(&TRUTH).try_into().unwrap();
    if w != 30 {
        return Err(w);
    }

    let mut y = x.clone().div_floor(&*TRUTH);
    y = y.pow_mod(&e, &M).unwrap();

    let x: Integer = y * 42 + w;
    Ok((LIMIT, x))
}
fn main() -> i64 {
    let correct = add(20, 22) == 42;
    return if correct { 42 } else { 0 };
}

fn add(left: i64, right: i64) -> i64 {
    return left + right;
}

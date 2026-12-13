//! FizzBuzz 数字游戏

/// FizzBuzz 练习函数：1..=6 遍历，2 的倍数 Fizz，3 的倍数 Buzz，同时是则 FizzBuzz
pub fn fizzbuzz() {
    let mut index: u8 = 1;
    while index <= 6 {
        if index % 2 == 0 && index % 3 == 0 {
            println!("  FizzBuzz, {}", index);
        } else if index % 2 == 0 {
            println!("  Fizz, {}", index);
        } else if index % 3 == 0 {
            println!("  Buzz, {}", index);
        } else {
            println!("  {}, {}", index, index);
        }
        index += 1;
    }
}

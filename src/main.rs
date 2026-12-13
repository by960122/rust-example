//! rust_example 主程序
//!
//! 演示 Rust 语言的基础语法和特性

use rust_example::enums::next;
use rust_example::logging;
use rust_example::{
    concurrency::{channel_sum, parallel_sum, shared_collect},
    enums::TrafficLight,
    models::{print_area, Book, Cat, Circle, Dog, Speak, Square},
    numbers::{average, average_simple, celsius_to_fahrenheit, fizzbuzz, quarter},
    utils::{
        announce_longer, get_grade_status, length, most_frequent, shout, smallest, transform,
        word_count,
    },
};
use std::rc::Rc;

fn main() {
    println!("🦀 欢迎使用 rust_example 练习项目");
    println!("================================\n");
    println!("【1. 温度转换】");
    let celsius: f64 = 100.0;
    let fahrenheit = celsius_to_fahrenheit(celsius);
    println!("  {:.1}°C = {:.1}°F\n", celsius, fahrenheit);
    println!("【2. 条件判断】");
    let score = 85;
    let status = get_grade_status(score);
    println!("  分数 {} -> {}", score, status);
    println!("【3. 循环】");
    fizzbuzz();
    println!("\n【4. 元组解构练习】");
    let person: (&str, u8, f64) = ("小明", 25, 1.75);
    println!("  姓名：{}, 年龄：{} 岁", person.0, person.1);
    println!("\n【5. 数组处理练习】");
    let x = [85.0, 92.5, 78.0, 90.0];
    println!("  简单实现：avg = {}", average_simple(&x));
    println!("  优化实现：avg = {}", average(&x));
    // 6. 所有权 &借用 mut可修改
    println!("\n【7. 字符串操作】");
    let mut s = String::from("rust");
    let n = length(&s);
    shout(&mut s);
    println!("  {} 原长度 {}, 后来: {}", s, n, s.len());
    println!("\n【8. 对象封装练习-Book】");
    let mut book = Book::new("Rust 程序设计语言", 89.0);
    println!("  {:?}\n", book);
    let discounted = book.discounted_price(0.8);
    println!("  折后价：￥{}", discounted);
    book.rename("The Rust Programming Language");
    println!("  {:?}", book);
    println!("\n【9. 枚举】");
    let mut light = TrafficLight::Red;
    for _ in 0..3 {
        println!("{:?}", light);
        light = next(&light);
    }
    println!("\n【10. 异常处理 Result ?】");
    match quarter(100.0) {
        Ok(v) => println!("quarter(100.0): {}", v),
        Err(e) => println!("quarter(100.0) 失败: {}", e),
    }
    println!("\n【11. 生命周期");
    life_styple_demo();
    println!("\n【12. 泛型与 trait");
    let circle = Circle::new(2.0);
    let square = Square::new(3.0);
    print_area(&circle);
    print_area(&square);
    t_demo();
    println!("\n【13. 闭包与迭代器");
    let words = vec!["apple", "fig", "banana", "kiwi"];
    let uppers: Vec<String> = words
        .iter()
        .filter(|s| s.len() > 3)
        .map(|s| s.to_uppercase())
        .collect();
    let sum = uppers.iter().fold(0, |l, s| l + s.len());
    print!("sum: {}\n", sum);
    let nums = [1, 2, 3];
    let result = transform(&nums, |x| x * 2);
    print!("13 - result: {:?}", result);
    println!("\n【14. 集合Vet,HashMap,String");
    let words = String::from("the quick brown fox the lazy dog the");
    let counts = word_count(&words);
    println!("  词频统计: {:?}", counts);
    if let Some((word, count)) = most_frequent(&counts) {
        println!("  出现最多: {} ({} 次)", word, count);
    }
    println!("\n【15. 包/test");
    println!("\n【16. 指针和trait进阶");
    let animals: Vec<Box<dyn Speak>> = vec![
        Box::new(Dog::new(String::from("旺财"))),
        Box::new(Cat::new(String::from("咪咪"))),
    ];
    for animal in &animals {
        println!("  叫声: {}", animal.speak());
    }
    let d1 = Dog::new(String::from("aa"));
    let d2 = Dog::new(String::from("aa"));
    println!("是否相等: {:?}", d1 == d2);
    let rc = Rc::new(vec![String::from("a")]);
    let _a = rc.clone();
    println!("rc1: {}", Rc::strong_count(&rc));
    let _b = rc.clone();
    println!("rc2: {}", Rc::strong_count(&rc));
    println!("\n【17. 并发");
    println!("并发求和: {}", parallel_sum(50, 100));
    println!("并发管道接收: {}", channel_sum(3));
    println!("共享Vec: {:?}", shared_collect(5));
    println!("\n【18. 日志 log+env_logger");
    logging::init();
    logging::log_levels_demo();
    for input in ["42", "0", "abc"] {
        println!("  parse_positive({:?}) = {:?}", input, logging::parse_positive(input));
    }
    println!("\n================================");
    println!("🎉 练习完成！");
}

fn t_demo() {
    let nums = [10, 3, 7, 5];
    match smallest(&nums) {
        Some(v) => println!("  最小值: {}", v),
        None => println!("  列表为空"),
    }
    let words = ["banana", "apple", "cherry"];
    if let Some(w) = smallest(&words) {
        println!("  字典序最小的单词: {}", w);
    }
}

fn life_styple_demo() {
    let a = String::from("hello");
    let result;
    {
        let b = String::from("hi, longer string");
        result = announce_longer(&a, &b); // 因为声明了返回值是a的生命周期, 所以b过期也不会报错
    } // b 在这里被 drop
    println!("生命周期: {}", result);
}

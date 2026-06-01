// data_type 数据类型
use std::io;

fn main() {
    // 1. 标量类型：整形、浮点、布尔、字符
    // 1.1 整形
    // 有符号整形 i8 i16 i32 i64 i128，默认32位
    let i: i8 = 5;
    println!("{i}");
    // 无符号 u8 u16 u32 u64 u128，默认32位
    let u: u16 = 5;
    println!("{u}");
    // 整形字面量
    // 十进制
    let x: i32 = 5;
    println!("{x}");
    // 十六进制
    let x: i32 = 0x5;
    println!("{x}");
    // 八进制
    let x: i32 = 0o5;
    println!("{x}");
    // 二进制
    let x: i32 = 0b101;
    println!("{x}");
    // 字节
    let x: u8 = b'A';
    println!("{x}");

    // 1.2 浮点
    // 浮点 f16 f32 f64 f128
    let f: f32 = 5.0;
    println!("{f}");

    // 1.3 布尔
    // 布尔 true false
    let b: bool = true;
    println!("{b}");

    // 1.4 字符
    // 字符 UTF-8
    let c: char = 'a';
    println!("{c}");

    // 2. 复合类型
    // 2.1 元组 长度固定
    let t: (i32, f64, u8) = (500, 6.4, 1);
    println!("{:?}", t);
    // 获取元组中的元素
    println!("{:?}", t.0);
    println!("{:?}", t.1);
    println!("{:?}", t.2);
    // 元组解构（模式匹配）
    let (x, y, z) = t;
    println!("{x}");
    println!("{y}");
    println!("{z}");

    // 2.2 数组 长度固定 数据类型固定
    let a: [i32; 5] = [4, 5, 6, 7, 8];
    println!("{:?}", a);
    // 获取数组中的元素
    println!("{:?}", a[0]);
    // 无效的元素访问
    // 输入超出索引时会报错
    unuseful();
}

fn unuseful() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = match index.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Error: Input is not a valid number.");
            return;
        }
    };

    if index as usize >= a.len() {
        println!(
            "Error: Index {} is out of bounds. The array has {} elements (valid indices: 0-{}).",
            index,
            a.len(),
            a.len() - 1
        );
        return;
    }

    let element = a[index as usize];

    println!(
        "The value of the element at index {} is: {}",
        index, element
    );
}

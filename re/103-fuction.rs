// fuction 函数

fn main() {
    println!("Hello, world!");

    // 1. 函数参数
    // 形参 （parameter） 实参（argument）
    // 示例  形参 x，实参 5
    // 在函数签名中，必须声明每个参数的类型。
    another_function(5);

    // 2. 语句和表达式
    // 语句（statement）  表达式（expression）
    // 语句：不返回值的表达式  表达式：计算值并返回一个值。
    // 不能将语句赋给变量，下面注释掉的代码会报错
    // let y = 6 语句并不返回值，所以没有可以绑定到 x 上的值
    // let x = (let y = 6);
    // 表达式会计算出一个值，并且你接下来要用 Rust 编写的大部分代码都由表达式组成
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {}", y);
    // 表达式是{ let x = 3; x + 1 }

    // 3. 函数返回值
    let x = plus_one(5);

    println!("The value of x is: {}", x);
}

fn another_function(x: i32) {
    println!("The value of x is: {}", x);
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

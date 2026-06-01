// fuction 函数

fn main() {
    println!("Hello, world!");

    // 参数 （parameter） 实参（argument）
    // 示例  形参 x，实参 5
    // 在函数签名中，必须声明每个参数的类型。
    another_function(5);
}

fn another_function(x: i32) {
    println!("The value of x is: {}", x);
}

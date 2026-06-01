// 常量、变量、变量遮蔽

const UFOO: u32 = 14578;
fn main() {
    let x = 5;
    println!("{x}");
    let x = 6;
    println!("{x}");
    println!("{UFOO}");
}

use std::f32::consts;
fn main() {
    println!("Hello, world!");
    let char_code='∞';
    println!("char code:{}",char_code);
    let emoji='🥳';
    println!("{}",emoji);
    let radius=5.0;
    let area=consts::PI * radius;

    println!("area:{}",area);

    let n =15;

    match n{
        _x if n%15 ==0=>println!("FizzBuz"),
        _x if n % 3 == 0 =>println!("fizz"),
        _=>println!("error"),
    }


}

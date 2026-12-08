// enums1.rs
//
// No hints this time! ;)



#[derive(Debug)]
enum Message {
    Quit,
    Echo,
    Move,
    ChangeColor,

}
//需要定义结构体变量

fn main() {
    println!("{:?}", Message::Quit);
    println!("{:?}", Message::Echo);
    println!("{:?}", Message::Move);
    println!("{:?}", Message::ChangeColor);
}

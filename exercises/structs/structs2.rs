// structs2.rs
//
// Address all the TODOs to make the tests pass!
//
// Execute `rustlings hint structs2` or use the `hint` watch subcommand for a
// hint.


#[derive(Debug)]
struct Order {
    name: String,
    year: u32,
    made_by_phone: bool,
    made_by_mobile: bool,
    made_by_email: bool,
    item_number: u32,
    count: u32,
}

fn create_order_template() -> Order {
    Order {
        name: String::from("Bob"),
        year: 2019,
        made_by_phone: false,
        made_by_mobile: false,
        made_by_email: true,
        item_number: 123,
        count: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn your_order() {
        let order_template = create_order_template();
        let your_order = Order{
            name: String::from ("Hacker in Rust"),
            count: 1,
            ..order_template
        };
        // TODO: Create your own order using the update syntax and template above!
        // let your_order =
        assert_eq!(your_order.name, "Hacker in Rust");
        assert_eq!(your_order.year, order_template.year);
        assert_eq!(your_order.made_by_phone, order_template.made_by_phone);
        assert_eq!(your_order.made_by_mobile, order_template.made_by_mobile);
        assert_eq!(your_order.made_by_email, order_template.made_by_email);
        assert_eq!(your_order.item_number, order_template.item_number);
        assert_eq!(your_order.count, 1);
    }
}
//这道题的考点是变量传递与 ..order_template的使用，只改变谁，谁不改变，赋值时的所有权处理
/*
① 结构体更新语法
Order { 要改的字段, ..order_template }：只写变化的字段，其余从模板继承。等价 SPL 的 TIM_TimeBaseStructInit(&tim) 再改几个成员
② 所有权 / Copy
为什么 order_template 用完还能继续用——没列出的字段里，u32/bool 是 Copy，复制一份；name 你显式新建了 String，模板里那个没被搬走
*/

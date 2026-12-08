// structs1.rs
//
// Address all the TODOs to make the tests pass!
//
// Execute `rustlings hint structs1` or use the `hint` watch subcommand for a
// hint.



struct ColorClassicStruct {
    red:u8,
    green:u8,
    blue:u8,
    // 结构体变量，进行变量名定义，实现类型
    /*
    C语言中
    typedef struct{
        uint8_t red;
        uint8_t green;
        uint8_t blue;
        }rgb_t //定义结构体

        rgb_t led_green ={ .red = 0 ,.green = 0,.blue 0}; //赋值，初始化
        led_green.blue =128; //改变变量
     */

}
//告诉编译器，定义了一个新的类型，有3个由u8组成的定义
//上述为具名结构体，看'字段名字'


struct ColorTupleStruct(u8,u8,u8/* TODO: Something goes here */);
//元组结构体
//声明：只看对应位置

/*
// 写法一：具名结构体（named field struct）
struct ColorClassicStruct {
    red: u8,
    green: u8,
    blue: u8,
}
// 花括号 { }，每个字段"名字: 类型"，结尾【无】分号

// 写法二：元组结构体（tuple struct）
struct ColorTupleStruct(u8, u8, u8);
// 圆括号 ( )，只有"类型"，字段无名，结尾【有】分号
*/

#[derive(Debug)]
//#[derive(.. 'trait' .)]   解释：derive是一个属性(attribute) 编译器，这些标准代码你替我自动生成，别让我手写。
//和嵌入式c中的头文件不同，嵌入式c中的头文件是用于进行函数变量声明，而rust为省略必要函数，编译器自动根据该部分生成
//debug是要实现的目标，干什么，紧跟后面的是对此要实现的对象
struct UnitLikeStruct;//被上述内容实现的对象


//跑测试专属，不增加build体积

//需要记录，mod定义的是模块，即组织代码，划分命名空间，控制变量巴拉巴拉的东西，
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_c_structs() {
        // TODO: Instantiate a classic c struct!
        let green = ColorClassicStruct{
            red: 0,
            green: 255,
            blue: 0,
        };

        assert_eq!(green.red, 0);
        assert_eq!(green.green, 255);
        assert_eq!(green.blue, 0);
    }

    #[test]
    fn tuple_structs() {
        // TODO: Instantiate a tuple struct!
        let green = ColorTupleStruct(0, 255, 0);

        assert_eq!(green.0, 0);
        assert_eq!(green.1, 255);
        assert_eq!(green.2, 0);
    }

    #[test]
    fn unit_structs() {
        // TODO: Instantiate a unit-like struct!
        let unit_like_struct = UnitLikeStruct;
        let message = format!("{:?}s are fun!", unit_like_struct);

        assert_eq!(message, "UnitLikeStructs are fun!");//断言
    }
}

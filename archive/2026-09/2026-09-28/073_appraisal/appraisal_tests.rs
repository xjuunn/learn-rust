use learn_rust::exercises::current::{exercise_fn, first_line, summarize, Inspect, Potion, Wand};

#[test]
fn test_potion_inspect() {
    // 测试说明：药水的鉴定文本格式
    let p = Potion {
        name: String::from("Health"),
        heal: 30,
    };
    assert_eq!(p.inspect(), "Potion Health heals 30");
}

#[test]
fn test_wand_inspect() {
    // 测试说明：魔杖的鉴定文本格式
    let w = Wand {
        name: String::from("Oak"),
        power: 7,
    };
    assert_eq!(w.inspect(), "Wand Oak power 7");
}

#[test]
fn test_summarize_joins_with_comma() {
    // 测试说明：多项切片按 ", " 连接
    let potions = vec![
        Potion {
            name: String::from("Health"),
            heal: 30,
        },
        Potion {
            name: String::from("Mana"),
            heal: 20,
        },
    ];
    assert_eq!(
        summarize(&potions),
        "Potion Health heals 30, Potion Mana heals 20"
    );
}

#[test]
fn test_summarize_empty_slice() {
    // 测试说明：空切片返回空字符串
    let potions: Vec<Potion> = Vec::new();
    assert_eq!(summarize(&potions), "");
}

#[test]
fn test_first_line_returns_first_item() {
    // 测试说明：非空切片返回第一项的鉴定文本
    let wands = vec![
        Wand {
            name: String::from("Oak"),
            power: 7,
        },
        Wand {
            name: String::from("Ash"),
            power: 3,
        },
    ];
    assert_eq!(first_line(&wands), "Wand Oak power 7");
}

#[test]
fn test_first_line_empty_slice() {
    // 测试说明：空切片返回 "none"
    let wands: Vec<Wand> = Vec::new();
    assert_eq!(first_line(&wands), "none");
}

struct Scroll {
    text: String,
}

impl Inspect for Scroll {
    fn inspect(&self) -> String {
        format!("Scroll {}", self.text)
    }
}

#[test]
fn test_generic_functions_accept_any_inspect_type() {
    // 测试说明：泛型函数不写死类型，测试自定义的 Scroll 也能通过约束
    let scrolls = vec![
        Scroll {
            text: String::from("Fire"),
        },
        Scroll {
            text: String::from("Ice"),
        },
    ];
    assert_eq!(summarize(&scrolls), "Scroll Fire, Scroll Ice");
    assert_eq!(first_line(&scrolls), "Scroll Fire");
}

#[test]
fn test_exercise_fn_demo() {
    // 测试说明：综合演示入口返回（药水清单, 魔杖清单, 药水首行）
    let (potions, wands, head) = exercise_fn();
    assert_eq!(potions, "Potion Health heals 30, Potion Mana heals 20");
    assert_eq!(wands, "Wand Oak power 7");
    assert_eq!(head, "Potion Health heals 30");
}

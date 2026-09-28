// ============================================
// 题目编号: ex073
// 知识点: Trait 约束
// 难度: 基础
// 所属章节: 08_Trait
// ============================================
//
// 前两题你已经会「定义 Trait」和「用默认方法」。本题进入 **Trait 约束**：
// 给泛型参数加上 `T: Trait名` 之后，编译器就保证 T 一定能调用这个 Trait 的方法，
// 于是「一份通用代码」可以服务所有实现了该 Trait 的类型。
//
// 场景：冒险者公会的道具鉴定台 ——
//   药水和魔杖是两种完全不同的道具，但都能「被鉴定」（inspect）。
//   鉴定师希望写一个通用的「批量鉴定」，无论是药水还是魔杖都能用同一段代码处理，
//   而不是为每种道具各写一遍。
//
// 任务（Inspect trait 与两个结构体已给出，函数体由你实现）：
//
//   1. 为 `Potion`（药水）实现 `Inspect`：
//      返回格式 `"Potion {name} heals {heal}"`
//      例：name="Health", heal=30 -> "Potion Health heals 30"
//   2. 为 `Wand`（魔杖）实现 `Inspect`：
//      返回格式 `"Wand {name} power {power}"`
//      例：name="Oak", power=7 -> "Wand Oak power 7"
//   3. 实现泛型函数 summarize：把切片里每一项的 inspect() 结果，
//      用 ", "（逗号加空格）连接成一个字符串；切片为空时返回空字符串。
//      例：[Health, Mana] -> "Potion Health heals 30, Potion Mana heals 20"
//   4. 实现泛型函数 first_line：返回切片第一项的 inspect() 结果；
//      切片为空时返回 "none"。
//      例：[Health, Mana] -> "Potion Health heals 30"；[] -> "none"
//
// 提示：
//   - summarize / first_line 的泛型参数与约束题目已写好，你只需实现函数体；
//     重点体会「正因为有 T: Inspect 约束，函数体内才能直接写 item.inspect()」
//   - 也可以把约束写在 where 子句里：`where T: Inspect`，两种写法等价
//   - 遍历切片用 for 循环或迭代器都行，收集字符串记得 .to_string()
//   - 所有类型、trait、函数保持 pub，集成测试才能访问
pub trait Inspect {
    /// 返回该道具的鉴定文本。
    fn inspect(&self) -> String;
}

/// 药水：恢复量 heal。
pub struct Potion {
    pub name: String,
    pub heal: u32,
}

/// 魔杖：威力 power。
pub struct Wand {
    pub name: String,
    pub power: u32,
}

impl Inspect for Potion {
    fn inspect(&self) -> String {
        // TODO 1：返回 "Potion {name} heals {heal}"
        format!("Potion {} heals {}", self.name, self.heal)
    }
}

impl Inspect for Wand {
    fn inspect(&self) -> String {
        // TODO 2：返回 "Wand {name} power {power}"
        format!("Wand {} power {}", self.name, self.power)
    }
}

/// 批量鉴定：把所有道具的鉴定文本用 ", " 连接。
/// 切片为空时返回空字符串。
pub fn summarize<T: Inspect>(items: &[T]) -> String {
    // TODO 3：遍历 items 取 inspect()，收集后用 ", " 连接
    // let mut text = String::from("");
    // for item in items {
    //     text.push_str(&item.inspect());
    // }
    // text

    // if items.is_empty() {
    //     return "".to_string();
    // }
    let texts: Vec<String> = items.iter().map(|item| item.inspect()).collect();
    let text = texts.join(", ");
    text
}

/// 取第一项的鉴定文本；切片为空时返回 "none"。
pub fn first_line<T: Inspect>(items: &[T]) -> String {
    // TODO 4：空切片返回 "none"，否则返回第一项的 inspect()
    // let mut text = String::from("");
    // if items.len() > 0 {
    //     if let Some(first) = items.get(0) {
    //         text.push_str(&first.inspect());
    //     }
    // } else {
    //     return "none".to_string();
    // }
    // text
    items.first().map(|first| first.inspect()).unwrap_or("none".to_string())
}

/// 入口：鉴定两瓶药水与一根魔杖。
/// 返回 (药水清单, 魔杖清单, 药水首行)，无需修改。
pub fn exercise_fn() -> (String, String, String) {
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
    let wands = vec![Wand {
        name: String::from("Oak"),
        power: 7,
    }];
    (summarize(&potions), summarize(&wands), first_line(&potions))
}

# 7️⃣ Modularização

## 📌 Módulos

```astra
// math_utils.astra
pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}

pub fn multiplicar(a: i32, b: i32) -> i32 {
    a * b
}

pub const PI: f64 = 3.14159;
```

```astra
// main.astra
use math_utils;

fn main() {
    let soma = math_utils::somar(5, 3);
    println("5 + 3 = {}", soma);
    println("PI = {}", math_utils::PI);
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

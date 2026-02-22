# 9️⃣ Gerenciamento de Memória

## 📌 Ownership

```astra
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    
    println("{}", s2);
}
```

## 📌 Borrowing

```astra
fn main() {
    let s = String::from("hello");
    
    let len = calcular_len(&s);
    println("O tamanho de '{}' é {}", s, len);
}

fn calcular_len(s: &str) -> usize {
    s.len()
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

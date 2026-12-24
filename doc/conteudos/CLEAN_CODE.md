# 1️⃣1️⃣ Clean Code

## 📌 Nomes Significativos

```astra
// RUIM
let d = 10;

// BOM
let dias_ate_expiracao = 10;
```

## 📌 DRY

```astra
// RUIM
fn area_circulo(r: f64) -> f64 { 3.14 * r * r }
fn area_quadrado(l: f64) -> f64 { l * l }

// BOM
fn area(forma: &Forma) -> f64 {
    match forma {
        Forma::Circulo(r) => 3.14 * r * r,
        Forma::Quadrado(l) => l * l,
    }
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

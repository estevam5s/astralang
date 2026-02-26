# 🔟 Testes

## 📌 Testes Unitários

```astra
#[test]
fn test_somar() {
    let resultado = somar(2, 3);
    assert_eq!(resultado, 5);
}

#[test]
fn test_divisao() {
    let resultado = dividir(10, 2);
    assert_eq!(resultado, 5);
}

#[test]
#[should_panic]
fn test_divisao_por_zero() {
    dividir(10, 0);
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

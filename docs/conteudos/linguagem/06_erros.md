# 6️⃣ Tratamento de Erros

## 📌 Throw e Recover

```astra
fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        throw "Divisão por zero!";
    }
    a / b
}

fn main() {
    attempt {
        let resultado = dividir(10, 2);
        println("Resultado: {}", resultado);
        
        let erro = dividir(10, 0);
        println("{}", erro);
    } recover (e: str) {
        println("Erro capturado: {}", e);
    }
}
```

## 📌 Result Type

```astra
enum Result<T, E> {
    Ok(T),
    Err(E),
}

fn dividir_seguro(a: i32, b: i32) -> Result<i32, str> {
    if b == 0 {
        Result::Err("Divisão por zero!".to_string())
    } else {
        Result::Ok(a / b)
    }
}

fn main() {
    let resultado = dividir_seguro(10, 2);
    
    match resultado {
        Result::Ok(val) => println("Sucesso: {}", val),
        Result::Err(err) => println("Erro: {}", err),
    }
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

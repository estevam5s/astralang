# 2️⃣ Operadores e Controle de Fluxo

## 📌 Operadores

### Operadores Aritméticos

```astra
fn main() {
    let a = 10;
    let b = 3;
    
    // Soma
    println("{} + {} = {}", a, b, a + b);
    
    // Subtração
    println("{} - {} = {}", a, b, a - b);
    
    // Multiplicação
    println("{} * {} = {}", a, b, a * b);
    
    // Divisão
    println("{} / {} = {}", a, b, a / b);
    
    // Módulo (resto)
    println("{} % {} = {}", a, b, a % b);
}
```

### Operadores de Comparação

```astra
fn main() {
    let x = 10;
    let y = 20;
    
    println("{} == {} = {}", x, y, x == y);
    println("{} != {} = {}", x, y, x != y);
    println("{} < {} = {}", x, y, x < y);
    println("{} > {} = {}", x, y, x > y);
    println("{} <= {} = {}", x, y, x <= y);
    println("{} >= {} = {}", x, y, x >= y);
}
```

### Operadores Lógicos

```astra
fn main() {
    let a = true;
    let b = false;
    
    // AND lógico
    println("true and false = {}", a && b);
    
    // OR lógico
    println("true or false = {}", a || b);
    
    // NOT lógico
    println("not true = {}", !a);
    println("not false = {}", !b);
}
```

### Operadores Bitwise

```astra
fn main() {
    let a = 5;   // 0101 em binário
    let b = 3;   // 0011 em binário
    
    println("{} & {} = {} (AND)", a, b, a & b);  // 0001 = 1
    println("{} | {} = {} (OR)", a, b, a | b);   // 0111 = 7
    println("{} ^ {} = {} (XOR)", a, b, a ^ b);  // 0110 = 6
    println("{} << 1 = {}", a, a << 1);          // 1010 = 10
    println("{} >> 1 = {}", a, a >> 1);          // 0010 = 2
}
```

---

## 📌 Condicionais

### if / else

```astra
fn main() {
    let idade = 18;
    
    if idade >= 18 {
        println("Maior de idade");
    } else {
        println("Menor de idade");
    }
    
    // if/else if/else
    let nota = 85;
    
    if nota >= 90 {
        println("A - Excelente");
    } else if nota >= 80 {
        println("B - Muito Bom");
    } else if nota >= 70 {
        println("C - Bom");
    } else if nota >= 60 {
        println("D - Regular");
    } else {
        println("F - Reprovado");
    }
}
```

### match (Pattern Matching)

```astra
fn main() {
    let dia = 3;
    
    match dia {
        1 => println("Domingo"),
        2 => println("Segunda"),
        3 => println("Terça"),
        4 => println("Quarta"),
        5 => println("Quinta"),
        6 => println("Sexta"),
        7 => println("Sábado"),
        _ => println("Dia inválido")
    }
    
    // Match com valor de retorno
    let mensagem = match dia {
        1 | 7 => "Final de semana",
        2 | 3 | 4 | 5 | 6 => "Dia útil",
        _ => "Inválido"
    };
    println("{}", mensagem);
}
```

---

## 📌 Laços

### while

```astra
fn main() {
    let mut contador = 0;
    
    while contador < 5 {
        println("Contador: {}", contador);
        contador = contador + 1;
    }
    
    println("Finalizado! Contador = {}", contador);
}
```

### loop (Loop Infinito)

```astra
fn main() {
    let mut contador = 0;
    
    loop {
        println("Contador: {}", contador);
        contador = contador + 1;
        
        if contador >= 3 {
            break;  // Sai do loop
        }
    }
    
    println("Loop terminado!");
}
```

### for / in

```astra
fn main() {
    // Loop de 0 a 4
    for i in 0..5 {
        println("i = {}", i);
    }
    
    // Loop com range
    println("Números pares de 0 a 10:");
    for i in 0..=10 step 2 {
        println("{}", i);
    }
    
    // Iterando array
    let numeros = [10, 20, 30, 40, 50];
    for num in numeros {
        println("Valor: {}", num);
    }
}
```

### break e continue

```astra
fn main() {
    // Exemplo com break
    for i in 0..10 {
        if i == 5 {
            println("Encontrado! {}", i);
            break;
        }
    }
    
    // Exemplo com continue
    println("Números ímpares:");
    for i in 0..10 {
        if i % 2 == 0 {
            continue;  // Pula pares
        }
        println("{}", i);
    }
    
    // Loop com label
    'outer: for i in 0..3 {
        'inner: for j in 0..3 {
            if j == 1 {
                break 'outer;  // Sai do loop externo
            }
            println("i={}, j={}", i, j);
        }
    }
}
```

---

## 📌 Operador Ternário

AstraLang usa match para operador ternário:

```astra
fn main() {
    let idade = 20;
    
    let status = if idade >= 18 { "adulto" } else { "menor" };
    println("Status: {}", status);
    
    // Versão mais complexa
    let resultado = if idade >= 65 {
        "aposentado"
    } else if idade >= 18 {
        "trabalhador"
    } else {
        "estudante"
    };
    println("Resultado: {}", resultado);
}
```

---

## 📌 Exemplo Completo

```astra
fn classificar_numero(n: i32) -> str {
    match n {
        0 => "zero",
        n if n < 0 => "negativo",
        n if n > 0 && n % 2 == 0 => "par positivo",
        n if n > 0 && n % 2 != 0 => "ímpar positivo",
        _ => "desconhecido"
    }
}

fn main() {
    let numeros = [-5, 0, 1, 2, 7, 10, 15, 100];
    
    for n in numeros {
        println("{}: {}", n, classificar_numero(n));
    }
    
    // Tabuada
    println("\n=== Tabuada do 5 ===");
    for i in 1..=10 {
        println("5 x {} = {}", i, 5 * i);
    }
}
```

---

## 📌 Resumo

| Categoria | Operadores |
|-----------|------------|
| Aritméticos | `+`, `-`, `*`, `/`, `%` |
| Comparação | `==`, `!=`, `<`, `>`, `<=`, `>=` |
| Lógicos | `&&`, `||`, `!` |
| Bitwise | `&`, `\|`, `^`, `<<`, `>>` |
| Atribuição | `=`, `+=`, `-=`, `*=`, `/=` |

| Estrutura | Uso |
|-----------|-----|
| `if/else` | Condicional básica |
| `match` | Pattern matching |
| `while` | Loop com condição |
| `loop` | Loop infinito |
| `for/in` | Iteração |

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

# 4️⃣ Funções

## 📌 Declaração de Funções

### Função Básica

```astra
fn saudar() {
    println("Olá!");
}

fn main() {
    saudar();
}
```

### Função com Parâmetros

```astra
fn somar(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let resultado = somar(5, 3);
    println("5 + 3 = {}", resultado);
}
```

### Função com Retorno Explícito

```astra
fn calcular_area(altura: f64, largura: f64) -> f64 {
    return altura * largura;
}

fn main() {
    let area = calcular_area(10.0, 5.0);
    println("Área: {}", area);
}
```

---

## 📌 Closures (Funções Anônimas)

```astra
fn main() {
    // Closure sem parâmetros
    let saudar = || println("Olá!");
    saudar();
    
    // Closure com parâmetros
    let somar = |a: i32, b: i32| a + b;
    println("Soma: {}", somar(10, 20));
    
    // Closure com tipo explícito
    let multiplicar = |x: i32, y: i32| -> i32 { x * y };
    println("Produto: {}", multiplicar(4, 5));
    
    // Closure que captura variáveis
    let fator = 10;
    let multiplicar_por_fator = |x| x * fator;
    println("5 * 10 = {}", multiplicar_por_fator(5));
}
```

---

## 📌 Higher-Order Functions

```astra
fn aplicar<F>(valor: i32, funcao: F) -> i32
where
    F: Fn(i32) -> i32
{
    funcao(valor)
}

fn dobro(x: i32) -> i32 {
    x * 2
}

fn main() {
    println("Aplicar dobro(5): {}", aplicar(5, dobro));
    println("Aplicar |x| x+1(10): {}", aplicar(10, |x| x + 1));
    println("Aplicar |x| x*x(3): {}", aplicar(3, |x| x * x));
}
```

---

## 📌 Funções Recursivas

```astra
fn fatorial(n: i32) -> i32 {
    if n <= 1 {
        1
    } else {
        n * fatorial(n - 1)
    }
}

fn fibonacci(n: i32) -> i32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2)
    }
}

fn main() {
    println("5! = {}", fatorial(5));
    println("Fibonacci(10) = {}", fibonacci(10));
}
```

---

## 📌 Funções Puras

```astra
// Função pura: mesmo entrada = mesma saída, sem side effects
fn somar(a: i32, b: i32) -> i32 {
    a + b
}

// Função impura: tem side effect
let mut contador = 0;

fn incrementar() {
    contador = contador + 1;
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

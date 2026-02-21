# AstraLang - Manual Completo da Linguagem de Programação

## Índice

1. [Introdução](#introdução)
2. [Instalação](#instalação)
3. [Primeiro Programa](#primeiro-programa)
4. [Tipos de Dados](#tipos-de-dados)
5. [Variáveis e Constantes](#variáveis-e-constantes)
6. [Operadores](#operadores)
7. [Estruturas de Controle](#estruturas-de-controle)
8. [Funções](#funções)
9. [Structs e Enums](#structs-e-enums)
10. [Traits e Contratos](#traits-e-contratos)
11. [Módulos](#módulos)
12. [Gerenciamento de Memória](#gerenciamento-de-memória)
13. [Concorrência](#concorrência)
14. [Tratamento de Erros](#tratamento-de-erros)
15. [Macros](#macros)
16. [Biblioteca Padrão](#biblioteca-padrão)
17. [Ferramentas](#ferramentas)
18. [Exemplos Avançados](#exemplos-avançados)

---

## Introdução

AstraLang é uma linguagem de programação moderna, multiparadigma, projetada para ser simples, segura e eficiente. Combinando conceitos de linguagens como Rust, Swift e Kotlin, AstraLang oferece:

- **Segurança de memória** sem garbage collector
- **Sistema de tipos** moderno com inferência
- **Concorrência** baseada em actors
- **Metaprogramação** através de macros
- **Compatibilidade** com ecossistema C/LLVM

### Filosofia do Design

- **Legibilidade**: Código deve ser fácil de ler e entender
- **Expressividade**: Sintaxe concisa mas poderosa
- **Segurança**: Prevenção de erros em tempo de compilação
- **Performance**: Geração de código nativo eficiente

---

## Instalação

### Pré-requisitos

- **Rust** (para construir o compilador)
- **LLVM/Clang** (para geração de código nativo)
- **Sistema Operacional**: macOS, Linux, ou Windows (WSL)

### Build do Compilador

```bash
# Clone o repositório
git clone https://github.com/astralang/astralang.git
cd astralang

# Compile o compilador
cd compiler
cargo build --release

# Adicione ao PATH (opcional)
export PATH="$PATH:/caminho/para/astralang/compiler/target/release"

# Ou instale simbolicamente
ln -s /caminho/para/astralang/compiler/target/release/astrac /usr/local/bin/
```

### Verificação da Instalação

```bash
astrac --version
astrac --help
```

---

## Primeiro Programa

### Hello, World!

```astra
// Hello World em AstraLang
fn main() {
    println("Hello, World!");
}
```

### Como Compilar e Executar

```bash
# Compilar
astrac build hello.astra

# Executar
./hello

# Ou em modo direta
astrac run hello.astra
```

### Estrutura de um Programa AstraLang

```astra
// Comentário de linha única
/*
 * Comentário
 * de múltiplas linhas
 */

// Declaração de módulo
module meu_modulo {

// Definição de constantes
const MAX_SIZE: usize = 100;
const PI = 3.14159;

// Definição de funções
fn main() {
    // Código do programa
}

}
```

---

## Tipos de Dados

### Tipos Primitivos

AstraLang fornece os seguintes tipos primitivos:

| Tipo | Descrição | Tamanho |
|------|-----------|---------|
| `i8` | Inteiro signed de 8 bits | 1 byte |
| `i16` | Inteiro signed de 16 bits | 2 bytes |
| `i32` | Inteiro signed de 32 bits | 4 bytes |
| `i64` | Inteiro signed de 64 bits | 8 bytes |
| `i128` | Inteiro signed de 128 bits | 16 bytes |
| `u8` | Inteiro unsigned de 8 bits | 1 byte |
| `u16` | Inteiro unsigned de 16 bits | 2 bytes |
| `u32` | Inteiro unsigned de 32 bits | 4 bytes |
| `u64` | Inteiro unsigned de 64 bits | 8 bytes |
| `u128` | Inteiro unsigned de 128 bits | 16 bytes |
| `f32` | Ponto flutuante 32 bits | 4 bytes |
| `f64` | Ponto flutuante 64 bits | 8 bytes |
| `bool` | Booleano | 1 byte |
| `char` | Caractere Unicode | 4 bytes |
| `str` | String imutável | tamanho variável |
| `String` | String mutável | tamanho variável |

### Exemplos de Tipos Primitivos

```astra
fn main() {
    // Inteiros
    let i8_val: i8 = 8;
    let i16_val: i16 = 16;
    let i32_val: i32 = 32;
    let i64_val: i64 = 64;
    let i128_val: i128 = 128;
    
    // Inteiros sem sinal
    let u8_val: u8 = 8;
    let u16_val: u16 = 16;
    let u32_val: u32 = 32;
    let u64_val: u64 = 64;
    
    // Ponto flutuante
    let f32_val: f32 = 3.14;
    let f64_val: f64 = 3.14159265358979;
    
    // Boolean
    let ativo: bool = true;
    let inativo: bool = false;
    
    // Caractere
    let c: char = 'A';
    
    // String
    let texto: str = "Olá";
    let string_mutavel = String::from(" mutável");
}
```

### Inferência de Tipos

AstraLang pode inferir o tipo de variáveis automaticamente:

```astra
fn main() {
    // O compilador infere o tipo automaticamente
    let x = 10;          // infere i64
    let nome = "AstraLang";  // infere str
    let ativo = true;    // infere bool
    let pi = 3.14;      // infere f64
}
```

### Tipos Compostos

#### Arrays

```astra
fn main() {
    // Array com tipo explícito
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];
    
    // Array com tipo inferido
    let notas = [8.5, 7.0, 9.5, 10.0];
    
    // Acessar elementos (índice começa em 0)
    let primeiro = numeros[0];
    let ultimo = numeros[4];
}
```

#### Tuplas

```astra
fn main() {
    // Tupla com tipos explícitos
    let ponto: (f64, f64) = (10.5, 20.5);
    
    // Tupla com tipos inferidos
    let pessoa = ("João", 30, 1.75);
    
    // Desestruturação
    let (nome, idade, altura) = pessoa;
    
    // Acesso por índice
    let x = ponto.0;
    let y = ponto.1;
}
```

#### Slices

```astra
fn main() {
    let array = [1, 2, 3, 4, 5];
    
    // Slice de parte do array
    let slice: &[i32] = &array[1..4];  // [2, 3, 4]
    
    // Slice do início
    let prefix: &[i32] = &array[..3];  // [1, 2, 3]
    
    // Slice do fim
    let suffix: &[i32] = &array[2..];  // [3, 4, 5]
}
```

#### Option

O tipo `Option` representa um valor opcional que pode ser `Some(valor)` ou `None`:

```astra
fn main() {
    // Option com valor
    let algum_numero: Option<i32> = Some(42);
    
    // Option sem valor
    let sem_numero: Option<i32> = None;
    
    // Usando match
    match algum_numero {
        Some(n) => println!("Valor: {}", n),
        None => println!("Sem valor"),
    }
    
    // Usando if let
    if let Some(n) = algum_numero {
        println!("Encontrado: {}", n);
    }
}
```

#### Result

O tipo `Result` é usado para tratamento de erros:

```astra
fn main() {
    // Result com sucesso
    let sucesso: Result<i32, str> = Ok(42);
    
    // Result com erro
    let erro: Result<i32, str> = Err("Algo deu errado");
    
    // Usando match
    match sucesso {
        Ok(n) => println!("Sucesso: {}", n),
        Err(e) => println!("Erro: {}", e),
    }
}
```

---

## Variáveis e Constantes

### Variáveis Imutáveis (Padrão)

Por padrão, variáveis em AstraLang são imutáveis:

```astra
fn main() {
    let x = 10;
    let nome = "AstraLang";
    
    // Isto causará erro de compilação:
    // x = 20;  // Error: cannot assign to immutable variable
}
```

### Variáveis Mutáveis

Use a palavra-chave `mut` para criar variáveis mutáveis:

```astra
fn main() {
    let mut contador = 0;
    
    // Pode modificar
    contador = 1;
    contador = contador + 1;
    
    println!("Contador: {}", contador);
}
```

### Constantes

Constantes são valores imutáveis conhecidos em tempo de compilação:

```astra
fn main() {
    // Com tipo explícito
    const MAX_SIZE: usize = 100;
    const TAXA: f64 = 0.05;
    
    // Com inferência de tipo
    const PI = 3.14159;
    const MENSAGEM = "Olá";
}
```

### Variáveis de Classe

Variáveis de classe (static) são compartilhadas entre todas as instâncias:

```astra
struct Contador {
    class total: i32 = 0;
    
    fn new() -> Self {
        total = total + 1;
        Self {}
    }
}
```

---

## Operadores

### Operadores Aritméticos

```astra
fn main() {
    let a = 10;
    let b = 3;
    
    let soma = a + b;      // 13
    let sub = a - b;       // 7
    let mult = a * b;      // 30
    let div = a / b;       // 3
    let resto = a % b;     // 1
    
    // Operadores de atribuição composta
    let mut x = 10;
    x += 5;    // x = 15
    x -= 3;    // x = 12
    x *= 2;    // x = 24
    x /= 4;    // x = 6
    x %= 5;    // x = 1
}
```

### Operadores de Comparação

```astra
fn main() {
    let a = 5;
    let b = 10;
    
    let igual = a == b;           // false
    let diferente = a != b;       // true
    let maior = a > b;           // false
    let menor = a < b;           // true
    let maior_igual = a >= b;    // false
    let menor_igual = a <= b;     // true
}
```

### Operadores Lógicos

```astra
fn main() {
    let a = true;
    let b = false;
    
    let e = a && b;              // false (AND)
    let ou = a || b;             // true (OR)
    let nao = !a;                // false (NOT)
}
```

### Operadores Bit a Bit

```astra
fn main() {
    let a = 0b1100;  // 12
    let b = 0b1010;  // 10
    
    let and = a & b;   // 0b1000 = 8
    let or = a | b;    // 0b1110 = 14
    let xor = a ^ b;   // 0b0110 = 6
    let shl = a << 2;  // 0b110000 = 48
    let shr = a >> 2;  // 0b0011 = 3
}
```

### Operadores de Referência

```astra
fn main() {
    let x = 10;
    
    // Referência imutável
    let ref_x = &x;
    
    // Referência mutável
    let mut y = 20;
    let ref_y = &mut y;
    
    // Desreferência
    let valor = *ref_x;
}
```

### Operador Ternário

```astra
fn main() {
    let idade = 18;
    let status = idade >= 18 ? "adulto" : "menor";
}
```

### Operador de Range

```astra
fn main() {
    // Range exclusive
    for i in 0..5 {
        println!("{}", i);  // 0, 1, 2, 3, 4
    }
    
    // Range inclusive
    for i in 0..=5 {
        println!("{}", i);  // 0, 1, 2, 3, 4, 5
    }
}
```

---

## Estruturas de Controle

### Condicional if-else

```astra
fn main() {
    let x = 10;
    
    // if simples
    if x > 5 {
        println!("x é maior que 5");
    }
    
    // if-else
    if x > 20 {
        println!("x é maior que 20");
    } else {
        println!("x é menor ou igual a 20");
    }
    
    // if-else if-else
    if x > 20 {
        println!("maior que 20");
    } else if x > 10 {
        println!("maior que 10");
    } else {
        println!("10 ou menos");
    }
}
```

### Match (Pattern Matching)

```astra
fn main() {
    let numero = 3;
    
    match numero {
        1 => println!("Um"),
        2 => println!("Dois"),
        3 => println!("Três"),
        4 | 5 => println!("Quatro ou Cinco"),
        n if n > 10 => println!("Maior que 10: {}", n),
        _ => println!("Outro valor"),
    }
    
    // Match com retorno de valor
    let resultado = match numero {
        1 => "um",
        2 => "dois",
        _ => "outro",
    };
}
```

### Loop Infinito

```astra
fn main() {
    let mut contador = 0;
    
    loop {
        contador = contador + 1;
        
        if contador >= 5 {
            break;  // Sai do loop
        }
        
        if contador == 2 {
            continue;  // Pula para próxima iteração
        }
        
        println!("Contador: {}", contador);
    }
}
```

### While

```astra
fn main() {
    let mut n = 0;
    
    while n < 5 {
        println!("n = {}", n);
        n = n + 1;
    }
}
```

### For

```astra
fn main() {
    // Iterar sobre range
    for i in 0..5 {
        println!("i = {}", i);
    }
    
    // Iterar sobre array
    let numeros = [10, 20, 30, 40, 50];
    for num in numeros {
        println!("Número: {}", num);
    }
    
    // Iterar com índice
    for (i, num) in numeros.enumerate() {
        println!("[{}] = {}", i, num);
    }
}
```

### Controle de Fluxo Early Return

```astra
fn encontrar_item(items: [i32; 5], alvo: i32) -> Option<i32> {
    for (i, item) in items.enumerate() {
        if item == alvo {
            return Some(i);  // Retorna imediatamente
        }
    }
    None  // Não encontrou
}
```

---

## Funções

### Declaração de Funções

```astra
// Função sem parâmetros e sem retorno
fn say_hello() {
    println!("Olá!");
}

// Função com parâmetros
fn greet(name: str) -> str {
    return "Olá, " + name;
}

// Função com tipo de retorno
fn add(a: i32, b: i32) -> i32 {
    a + b  // Retorno implícito (sem ponto e vírgula)
}

// Função sem retorno explícito retorna Void
fn main() {
    say_hello();
    let msg = greet("Mundo");
    let resultado = add(5, 3);
}
```

### Parâmetros

#### Parâmetros por Valor

```astra
fn dobrar(n: i32) -> i32 {
    n * 2
}

fn main() {
    let x = 5;
    let y = dobrar(x);  // x permanece inalterado
}
```

#### Parâmetros por Referência

```astra
fn dobrar_ref(n: &mut i32) {
    *n = *n * 2;
}

fn main() {
    let mut x = 5;
    dobrar_ref(&mut x);  // x agora é 10
}
```

#### Parâmetros com Valor Padrão

```astra
fn saudar(nome: str, prefixo: str = "Olá") {
    println!("{}, {}!", prefixo, nome);
}

fn main() {
    saudar("João");              // Olá, João!
    saudar("Maria", "Bem-vinda");  // Bem-vinda, Maria!
}
```

### Parâmetros Variádicos

```astra
fn somar(nums: ...i32) -> i32 {
    let mut total = 0;
    for n in nums {
        total = total + n;
    }
    total
}

fn main() {
    let resultado = somar(1, 2, 3, 4, 5);  // 15
}
```

### Funções Anônimas (Closures)

```astra
fn main() {
    // Closure simples
    let dobrar = |x: i32| -> i32 { x * 2 };
    
    // Closure com inferência de tipo
    let triplicar = |x| { x * 3 };
    
    // Closure que captura variáveis
    let fator = 10;
    let multiplicar_por_fator = |x| { x * fator };
    
    println!("{}", dobrar(5));           // 10
    println!("{}", triplicar(5));         // 15
    println!("{}", multiplicar_por_fator(5));  // 50
}
```

### Funções de Ordem Superior

```astra
fn aplicar(func: |i32| -> i32, valor: i32) -> i32 {
    func(valor)
}

fn main() {
    let resultado = aplicar(|x| x + 1, 5);
    println!("{}", resultado);  // 6
}
```

### Recursão

```astra
fn fibonacci(n: i32) -> i32 {
    if n <= 1 {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

fn main() {
    for i in 0..10 {
        println!("fib({}) = {}", i, fibonacci(i));
    }
}
```

### Funções Native

```astra
// Funções externas (C)
native fn printf(format: *const i8, ...) -> i32;
native fn malloc(size: usize) -> *mut u8;
native fn free(ptr: *mut u8);
```

---

## Structs e Enums

### Structs

#### Struct Simples

```astra
struct Ponto {
    x: f64,
    y: f64,
}

fn main() {
    // Criar instância
    let p1 = Ponto { x: 10.0, y: 20.0 };
    
    // Acessar campos
    println!("x = {}", p1.x);
    println!("y = {}", p1.y);
    
    // Modificar campos (se mutável)
    let mut p2 = Ponto { x: 0.0, y: 0.0 };
    p2.x = 5.0;
    p2.y = 10.0;
}
```

#### Struct com Métodos

```astra
struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Método de instância
    fn area(&self) -> f64 {
        self.largura * self.altura
    }
    
    // Método estático (construtor)
    fn new(largura: f64, altura: f64) -> Self {
        Self { largura, altura }
    }
    
    // Método mutável
    fn redimensionar(&mut self, nova_largura: f64, nova_altura: f64) {
        self.largura = nova_largura;
        self.altura = nova_altura;
    }
}

fn main() {
    let r = Retangulo::new(10.0, 5.0);
    println!("Área: {}", r.area());
}
```

#### Struct com Builder Pattern

```astra
struct Usuario {
    nome: str,
    email: str,
    idade: i32,
    ativo: bool,
}

impl Usuario {
    fn new() -> Self {
        Self {
            nome: "".to_string(),
            email: "".to_string(),
            idade: 0,
            ativo: false,
        }
    }
    
    fn with_nome(mut self, nome: str) -> Self {
        self.nome = nome;
        self
    }
    
    fn with_email(mut self, email: str) -> Self {
        self.email = email;
        self
    }
    
    fn with_idade(mut self, idade: i32) -> Self {
        self.idade = idade;
        self
    }
    
    fn build(self) -> Self {
        self
    }
}

fn main() {
    let usuario = Usuario::new()
        .with_nome("João")
        .with_email("joao@email.com")
        .with_idade(30)
        .build();
}
```

### Enums

#### Enum Simples

```astra
enum Dia {
    Domingo,
    Segunda,
    Terca,
    Quarta,
    Quinta,
    Sexta,
    Sabado,
}

fn main() {
    let hoje = Dia::Quarta;
    
    match hoje {
        Dia::Domingo => println!("Domingo"),
        Dia::Segunda => println!("Segunda"),
        Dia::Terca => println!("Terça"),
        Dia::Quarta => println!("Quarta"),
        Dia::Quinta => println!("Quinta"),
        Dia::Sexta => println!("Sexta"),
        Dia::Sabado => println!("Sábado"),
    }
}
```

#### Enum com Dados

```astra
enum Resultado {
    Sucesso { mensagem: str },
    Erro { codigo: i32, mensagemfn main() {
: str },
}

    let ok = Resultado::Sucesso { mensagem: "Operação concluída".to_string() };
    let erro = Resultado::Erro { codigo: 404, mensagem: "Não encontrado".to_string() };
    
    match ok {
        Resultado::Sucesso { mensagem } => println!("OK: {}", mensagem),
        Resultado::Erro { codigo, mensagem } => println!("Erro {}: {}", codigo, mensagem),
    }
}
```

#### Enum com Métodos

```astra
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => 3.14159 * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }
}

fn main() {
    let circulo = Shape::Circle { radius: 5.0 };
    let retangulo = Shape::Rectangle { width: 10.0, height: 5.0 };
    
    println!("Área do círculo: {}", circulo.area());
    println!("Área do retângulo: {}", retangulo.area());
}
```

---

## Traits e Contratos

### Traits

Traits definem comportamentos compartilhados:

```astra
trait Printable {
    fn print(&self);
    fn format(&self) -> str;
}

struct Pessoa {
    nome: str,
    idade: i32,
}

impl Printable for Pessoa {
    fn print(&self) {
        println!("{}", self.format());
    }
    
    fn format(&self) -> str {
        "Pessoa: " + self.nome + ", " + self.idade.to_string()
    }
}

fn main() {
    let p = Pessoa { nome: "João".to_string(), idade: 30 };
    p.print();
}
```

### Traits com Implementação Padrão

```astra
trait Describivel {
    fn descricao(&self) -> str {
        "Objeto sem descrição".to_string()
    }
    
    fn detalhar(&self) {
        println!("{}", self.descricao());
    }
}

struct Produto {
    nome: str,
    preco: f64,
}

impl Describivel for Produto {
    fn descricao(&self) -> str {
        self.nome + " - R$" + self.preco.to_string()
    }
}
```

### Bounds Genéricos

```astra
fn print_all<T: Printable>(itens: [T]) {
    for item in itens {
        item.print();
    }
}

fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

### Contratos (Interfaces)

Contratos são semelhantes a traits mas com semantics diferente:

```astra
contract Comparable {
    fn compare(&self, other: &Self) -> i32;
}

struct Numero {
    valor: i32,
}

contract Comparable for Numero {
    fn compare(&self, other: &Numero) -> i32 {
        if self.valor > other.valor {
            1
        } else if self.valor < other.valor {
            -1
        } else {
            0
        }
    }
}
```

---

## Módulos

### Declaração de Módulo

```astra
// Arquivo: math/utils.astra
module math {
    
    pub fn sqrt(n: f64) -> f64 {
        // Implementação
    }
    
    pub fn pow(base: f64, exp: f64) -> f64 {
        // Implementação
    }
    
    // Função privada (não exportada)
    fn helper() {
        // ...
    }
}
```

### Uso de Módulos

```astra
use math::{sqrt, pow};

fn main() {
    let resultado = sqrt(16.0);
    let potencia = pow(2.0, 8.0);
}
```

### Módulos Aninhados

```astra
module rede {
    module tcp {
        pub fn connect() { /* ... */ }
    }
    
    module udp {
        pub fn send() { /* ... */ }
    }
}

use rede::tcp::connect;

fn main() {
    connect();
}
```

### visibility (Visibilidade)

```astra
module meu_modulo {
    // Público - exportado
    pub fn funcao_pub() { }
    
    // Privado - não exportado
    fn funcao_priv() { }
    
    // Público mas com acesso restrito
    pub(crate) fn funcao_interna() { }
}
```

---

## Gerenciamento de Memória

### Ownership (Propriedade)

AstraLang usa um sistema de ownership para gerenciamento de memória:

```astra
fn main() {
    // Ownership é transferido
    let s1 = String::from("Olá");
    let s2 = s1;  // s1 é "movido" para s2
    
    // println!("{}", s1);  // Erro! s1 não é mais válido
    println!("{}", s2);  // Válido
}
```

### Borrowing (Empréstimo)

```astra
fn main() {
    let s = String::from("Olá");
    
    // Referência imutável (&)
    let r1 = &s;
    let r2 = &s;
    println!("{}", r1);  // pode usar referências imutáveis
    
    // Referência mutável (&mut)
    let mut s2 = String::from("Olá");
    let r3 = &mut s2;
    r3.push_str(" Mundo");  // pode modificar
    println!("{}", r3);
}
```

### Lifetimes

Lifetimes garantem que referências sejam válidas:

```astra
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let s1 = "Olá";
    let s2 = "Mundo";
    let resultado = longest(s1, s2);
}
```

### Box (Alocação Heap)

```astra
fn main() {
    // Box no heap
    let b = Box::new(42);
    println!("{}", b);  // 42
    
    // Box é movido
    let b2 = b;
    // println!("{}", b);  // Erro!
    println!("{}", b2);  // Válido
}
```

### Rc (Reference Counting)

```astra
use std::rc::Rc;

fn main() {
    let dados = Rc::new(vec![1, 2, 3]);
    
    let clone1 = Rc::clone(&dados);
    let clone2 = Rc::clone(&dados);
    
    println!("Refs: {}", Rc::strong_count(&dados));  // 3
}
```

### Arc (Atomic Reference Counting)

```astra
use std::sync::Arc;

fn main() {
    let dados = Arc::new(vec![1, 2, 3]);
    
    // Compartilhado entre threads
    let dados2 = Arc::clone(&dados);
}
```

---

## Concorrência

### Threads

```astra
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("Thread secundária");
    });
    
    println!("Thread principal");
    
    handle.join();
}
```

### Channels

```astra
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        tx.send("mensagem".to_string()).unwrap();
    });
    
    let msg = rx.recv().unwrap();
    println!("{}", msg);
}
```

### Mutex

```astra
use std::sync::Mutex;

fn main() {
    let contador = Mutex::new(0);
    
    let mut guard = contador.lock().unwrap();
    *guard = *guard + 1;
}
```

### Tasks (Async/Await)

```astra
async fn fetch_data() -> str {
    // Simula operação assíncrona
    "Dados recebidos".to_string()
}

async fn main_async() {
    let resultado = fetch_data().await;
    println!("{}", resultado);
}
```

---

## Tratamento de Erros

### Panic

```astra
fn main() {
    // Causa pânico
    panic!("Algo deu errado!");
    
    // Assert
    let x = 10;
    assert!(x > 0, "x deve ser positivo");
}
```

### Option e Result

```astra
fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    match dividir(10.0, 2.0) {
        Some(r) => println!("Resultado: {}", r),
        None => println!("Divisão por zero!"),
    }
}
```

### Try/Catch

```astra
fn dividir(a: i32, b: i32) -> Result<i32, str> {
    if b == 0 {
        Err("Divisão por zero".to_string())
    } else {
        Ok(a / b)
    }
}

fn main() {
    let resultado = try {
        dividir(10, 0)?
    };
    
    match resultado {
        Ok(n) => println!("{}", n),
        Err(e) => println!("Erro: {}", e),
    }
}
```

### Attempt (Tratamento de Erros Estilo Swift)

```astra
fn main() {
    let resultado = attempt {
        let x = dividir(10, 0)?;
        x * 2
    } catch(e) {
        println!("Erro capturado: {}", e);
        0
    };
}
```

---

## Macros

### Macro de打印

```astra
fn main() {
    // Print simples
    println!("Olá");
    
    // Com formatação
    let x = 10;
    let nome = "João";
    println!("{} tem {} anos", nome, x);
    
    // Formatação avançada
    println!("{:?}", (1, 2, 3));       // Debug
    println!("{:05}", 42);              // Zero-padding
    println!("{:.2}", 3.14159);         // Decimal
    println!("{:b}", 42);               // Binário
    println!("{:x}", 42);              // Hexadecimal
}
```

### Macro de Debug

```astra
fn main() {
    let x = 10;
    let nome = "Teste";
    
    // Debug print
    dbg!(x);
    dbg!(&nome);
}
```

### Macro de Loop

```astra
fn main() {
    // Loop com coleção
    let numeros = [1, 2, 3, 4, 5];
    
    // for! macro
    for! num in numeros {
        println!("{}", num);
    }
}
```

### Macros Personalizadas

```astra
macro_rules! diga_ola {
    () => {
        println!("Olá!");
    };
    ($nome:expr) => {
        println!("Olá, {}!", $nome);
    };
}

fn main() {
    diga_ola!();
    diga_ola!("Mundo");
}
```

### Attribute Macros

```astra
#[test]
fn test_somar() {
    assert!(2 + 2 == 4);
}

#[inline]
fn funcao_rapida() {
    // ...
}

#[deprecated]
fn funcao_velha() {
    // ...
}
```

---

## Biblioteca Padrão

### std - Biblioteca Padrão

```astra
use std::collections::{HashMap, HashSet};
use std::fs::{File, read_to_string};
use std::io::Read;
use std::path::Path;
```

### Módulos Principais

| Módulo | Descrição |
|--------|-----------|
| `std` | Tipos e funcionalidades básicas |
| `std.io` | Entrada/Saída |
| `std.fs` | Sistema de arquivos |
| `std.net` | Rede e sockets |
| `std.thread` | Threads |
| `std.sync` | Sincronização |
| `std.time` | Manipulação de tempo |
| `std.math` | Funções matemáticas |
| `std.rand` | Números aleatórios |
| `std.json` | JSON parsing |

---

## Ferramentas

### Compilador (astrac)

```bash
# Compilar arquivo
astrac build programa.astra

# Compilar com otimização
astrac build -O3 programa.astra

# Gerar biblioteca
astrac build --lib programa.astra

# Executar diretamente
astrac run programa.astra

# Formatar código
astrac fmt

# Verificar formatação
astrac fmt --check

# Gerar documentação
astrac doc

# Executar testes
astrac test

# Verificação de tipos
astrac check programa.astra
```

### APM (Astra Package Manager)

```bash
# Inicializar projeto
apm init

# Instalar pacote
apm install nome_pacote

# Publicar pacote
apm publish

# Buscar pacotes
apm search termo_busca

# Listar instalados
apm list
```

---

## Exemplos Avançados

### Exemplo 1: Fibonacci Recursivo

```astra
fn fibonacci(n: i32) -> i32 {
    if n <= 1 {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

fn main() {
    for i in 0..15 {
        println!("fib({}) = {}", i, fibonacci(i));
    }
}
```

### Exemplo 2: Struct com Métodos

```astra
struct Banco {
    saldo: f64,
}

impl Banco {
    fn new() -> Self {
        Self { saldo: 0.0 }
    }
    
    fn depositar(&mut self, valor: f64) {
        if valor > 0.0 {
            self.saldo = self.saldo + valor;
            println!("Depositado: R$ {}", valor);
        }
    }
    
    fn sacar(&mut self, valor: f64) -> bool {
        if valor > 0.0 && self.saldo >= valor {
            self.saldo = self.saldo - valor;
            println!("Sacado: R$ {}", valor);
            return true;
        }
        println!("Saque não autorizado");
        return false;
    }
    
    fn verificar_saldo(&self) {
        println!("Saldo atual: R$ {}", self.saldo);
    }
}

fn main() {
    let mut banco = Banco::new();
    
    banco.depositar(1000.0);
    banco.verificar_saldo();
    
    banco.sacar(250.0);
    banco.verificar_saldo();
}
```

### Exemplo 3: Enum com Match

```astra
enum Operacao {
    Soma { a: i32, b: i32 },
    Subtracao { a: i32, b: i32 },
    Multiplicacao { a: i32, b: i32 },
    Divisao { a: i32, b: i32 },
}

impl Operacao {
    fn executar(&self) -> Option<i32> {
        match self {
            Operacao::Soma { a, b } => Some(a + b),
            Operacao::Subtracao { a, b } => Some(a - b),
            Operacao::Multiplicacao { a, b } => Some(a * b),
            Operacao::Divisao { a, b } => {
                if *b != 0 {
                    Some(a / b)
                } else {
                    None
                }
            }
        }
    }
}

fn main() {
    let operacoes = [
        Operacao::Soma { a: 10, b: 5 },
        Operacao::Subtracao { a: 10, b: 5 },
        Operacao::Multiplicacao { a: 10, b: 5 },
        Operacao::Divisao { a: 10, b: 5 },
    ];
    
    for op in operacoes {
        if let Some(resultado) = op.executar() {
            println!("Resultado: {}", resultado);
        }
    }
}
```

### Exemplo 4: Trait com Implementação Padrão

```astra
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    
    fn descricao(&self) -> str {
        "Forma geométrica".to_string()
    }
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * 3.14159 * self.radius
    }
    
    fn descricao(&self) -> str {
        "Círculo".to_string()
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

fn main() {
    let circulo = Circle { radius: 5.0 };
    let retangulo = Rectangle { width: 10.0, height: 5.0 };
    
    println!("{}: área={:.2}, perímetro={:.2}", 
             circulo.descricao(), circulo.area(), circulo.perimeter());
    println!("{}: área={:.2}, perímetro={:.2}", 
             retangulo.descricao(), retangulo.area(), retangulo.perimeter());
}
```

### Exemplo 5: Concorrência

```astra
use std::thread;
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    
    // Cria múltiplas threads
    for i in 0..5 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            let msg = format!("Thread {} executou", i);
            tx_clone.send(msg).unwrap();
        });
    }
    
    // Espera e recebe mensagens
    for _ in 0..5 {
        match rx.recv() {
            Ok(msg) => println!("Recebido: {}", msg),
            Err(_) => break,
        }
    }
}
```

---

## Glossário

| Termo | Descrição |
|-------|-----------|
| **AST** | Abstract Syntax Tree - Árvore de sintaxe abstrata |
| **Borrow** | Empréstimo de referência |
| **Closure** | Função anônima que captura variáveis |
| **Coroutine** | Função que pode pausar e resumir execução |
| **Garbage Collector** | Coletor de lixo automático |
| **IR** | Intermediate Representation - Representação intermediária |
| **Lifetime** | Tempo de vida de uma referência |
| **LLVM** | Low Level Virtual Machine - Infraestrutura de compiladores |
| **Macro** | Código que gera código |
| **Move** | Transferência de ownership |
| **Ownership** | Sistema de propriedade |
| **Parser** | Analisador sintático |
| **Token** | Unidade léxica básica |

---

## Licença

MIT License - feel free to use!

---

*Documento gerado para AstraLang v0.1.0*

# 1️⃣ Fundamentos da Linguagem AstraLang

## 📌 Visão Geral

Este documento aborda os conceitos fundamentais da linguagem AstraLang, incluindo sintaxe básica, variáveis, tipos primitivos e sistema de tipos.

---

## 📌 Sintaxe Básica

### Comentários

AstraLang suporta dois tipos de comentários:

```astra
// Comentário de linha única

/*
 * Comentário
 * de múltiplas
 * linhas
 */
```

### Estrutura de Arquivos

Arquivos AstraLang têm extensão `.astra`:

```astra
// main.astra
fn main() {
    println("Olá, AstraLang!");
}
```

### Palavras Reservadas

AstraLang possui as seguintes palavras reservadas:

```
let, mut, const, fn, entity, struct, enum, contract, trait,
module, use, pub, private, internal,
if, else, match, loop, while, for, in,
break, continue, return,
async, await, spawn,
try, throw, catch, attempt, recover, panic,
self, super, crate, where,
impl, type, alias, as, is,
ref, move, static, virtual, override,
true, false, null,
extern, unsafe, cdecl
```

### Convenções de Nomenclatura

```astra
// Variáveis: camelCase
let nomeUsuario = "João";
let idadeUsuario = 25;

// Constantes: SCREAMING_SNAKE_CASE
const MAX_SIZE = 1000;
const PI = 3.14159;

// Funções: camelCase
fn calcularArea() { }
fn obterNome() { }

// Entities/Classes: PascalCase
entity Pessoa { }
entity ContaBancaria { }

// Módulos: snake_case
module meu_modulo;
module utils;
```

---

## 📌 Variáveis

### Declaração com `let`

Variáveis são imutáveis por padrão:

```astra
fn main() {
    let x = 42;           // Tipo inferido como i32
    let nome: str = "AstraLang";
    let pi: f64 = 3.14159;
    
    println("x = {}", x);
    println("nome = {}", nome);
}
```

### Declaração com `mut`

Para variáveis mutáveis:

```astra
fn main() {
    let mut contador = 0;
    contador = contador + 1;
    contador = contador * 2;
    
    println("Contador: {}", contador);
}
```

### Escopo de Variáveis

```astra
fn main() {
    let x = 10;  // Escopo externo
    
    if true {
        let y = 20;  // Escopo interno
        println("x = {}, y = {}", x, y);
    }
    
    // println("{}", y);  // ERRO: y não existe aqui
    println("x = {}", x);
}
```

### Constantes

```astra
const MAX_CONEXOES = 100;
const TIMEOUT_MS = 5000;
const NOME_APP = "AstraLang";

fn main() {
    println("App: {}", NOME_APP);
    println("Max: {}", MAX_CONEXOES);
}
```

---

## 📌 Tipos Primitivos

### Tipos Numéricos

#### Inteiros com Sinal (Signed)

```astra
fn main() {
    let i8_val: i8 = 127;
    let i16_val: i16 = 32767;
    let i32_val: i32 = 2147483647;
    let i64_val: i64 = 9223372036854775807;
    let i128_val: i128 = 170141183460469231731687303715884105727;
    
    println("i8: {}", i8_val);
    println("i32: {}", i32_val);
   : {}", i64 println("i64_val);
}
```

#### Inteiros sem Sinal (Unsigned)

```astra
fn main() {
    let u8_val: u8 = 255;
    let u16_val: u16 = 65535;
    let u32_val: u32 = 4294967295;
    let u64_val: u64 = 18446744073709551615;
    let u128_val: u128 = 340282366920938463463374607431768211455;
    
    println("u8: {}", u8_val);
    println("u32: {}", u32_val);
}
```

#### Ponto Flutuante

```astra
fn main() {
    let f32_val: f32 = 3.14159;
    let f64_val: f64 = 3.14159265358979;
    
    // Notação científica
    let scientific = 1.5e10;
    
    println("f32: {}", f32_val);
    println("f64: {}", f64_val);
    println("scientific: {}", scientific);
}
```

### Tipo Booleano

```astra
fn main() {
    let verdairo = true;
    let falso = false;
    
    if verdairo {
        println("Verdadeiro!");
    }
    
    let resultado = 10 > 5;
    println("10 > 5 = {}", resultado);
}
```

### Tipo Caractere

```astra
fn main() {
    let letra: char = 'A';
    let simbolo: char = '@';
    let emoji: char = '😀';
    
    println("Letra: {}", letra);
    println("Símbolo: {}", simbolo);
}
```

### Tipo String

```astra
fn main() {
    // String literal (imutável)
    let texto = "Olá, AstraLang!";
    
    // String com interpolação
    let nome = "Maria";
    let idade = 30;
    let mensagem = "Nome: {}, Idade: {}".format(nome, idade);
    
    println("{}", texto);
    println("{}", mensagem);
}
```

### Tipo Nulo

```astra
fn main() {
    let valor_nulo: str = null;
    
    if valor_nulo == null {
        println("Valor é nulo");
    }
}
```

---

## 📌 Sistema de Tipos

### Tipagem Estática

AstraLang é estaticamente tipada:

```astra
fn main() {
    // Tipo declarado explicitamente
    let idade: i32 = 25;
    
    // Tipo inferido pelo compilador
    let nome = "João";  // Inferido como str
    
    // ERRO: tipos incompatíveis
    // let x: i32 = "texto";  // ERRO!
}
```

### Tipagem Forte

```astra
fn main() {
    // Não há coerção automática
    let x: i32 = 10;
    let y: str = "20";
    
    // ERRO: não pode somar i32 + str
    // let z = x + y;  // ERRO!
    
    // Deve converter explicitamente
    let y_int = y.parse_int();
    let z = x + y_int;
}
```

### Inferência de Tipos

```astra
fn main() {
    // Inferência em variáveis
    let a = 42;         // i32
    let b = 3.14;       // f64
    let c = true;       // bool
    let d = "texto";    // str
    
    // Inferência em funções
    fn identificar<T>(x: T) -> T {
        x
    }
    
    let resultado = identificar(42);  // i32
}
```

### Conversão de Tipos

```astra
fn main() {
    // Parse de string
    let texto = "42";
    let numero = texto.parse_int().unwrap();
    
    // Cast explícito
    let x: i32 = 10;
    let y: f64 = x as f64;
    let z: i8 = x as i8;
    
    println("i32: {}, f64: {}, i8: {}", x, y, z);
}
```

---

## 📌 Exemplo Completo

```astra
// Exemplo completo demonstrando fundamentos

const AUTOR = "AstraLang Team";
const VERSAO = "1.0.0";

entity Pessoa {
    nome: str,
    idade: i32,
    ativo: bool,
    
    fn new(nome: str, idade: i32) -> Self {
        Self {
            nome: nome,
            idade: idade,
            ativo: true
        }
    }
    
    fn apresentar(&self) -> str {
        "Olá, eu sou " + self.nome + " e tenho " + self.idade.to_string() + " anos"
    }
}

fn main() {
    // Variáveis
    let mut contador = 0;
    let nome = AUTOR;
    let versao = VERSAO;
    
    // Constantes
    const MAX_TENTATIVAS = 3;
    
    // Criar objeto
    let pessoa = Pessoa::new("João", 30);
    
    // Imprimir informações
    println("=== Sistema {} ===", versao);
    println("Autor: {}", nome);
    println("{}", pessoa.apresentar());
    println("Tentativas: {}", MAX_TENTATIVAS);
    
    // Loop
    while contador < MAX_TENTATIVAS {
        contador = contador + 1;
        println("Tentativa {}", contador);
    }
    
    println("Fim da execução!");
}
```

---

## 📌 Resumo

| Conceito | Sintaxe | Exemplo |
|----------|---------|---------|
| Variável imutável | `let` | `let x = 10;` |
| Variável mutável | `let mut` | `let mut x = 10;` |
| Constante | `const` | `const MAX = 100;` |
| Tipo explícito | `: tipo` | `let x: i32 = 10;` |
| Comentário | `//` | `// comentário` |
| Entity | `entity` | `entity Pessoa { }` |

---

*Documento faz parte da documentação oficial da linguagem AstraLang*

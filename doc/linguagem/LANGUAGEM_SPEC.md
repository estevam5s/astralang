# Especificação da Linguagem ASTRALANG

## 1. Visão Geral

**AstraLang** é uma linguagem de programação compilada, de alta performance, projetada para ser uma alternativa moderna a C, Rust e Go.

- **Extensão oficial:** `.astra`
- **Compilador oficial:** `astrac`
- **Gerenciador de pacotes:** `apm`

### Características Principais

- Compilada (ahead-of-time)
- Tipagem estática forte
- Inferência de tipos opcional
- Sistema de generics
- Suporte a OOP e programação funcional
- Modelo de memória seguro com ownership
- GC opcional
- Concorrência nativa
- Sistema de módulos avançado

---

## 2. Palavras Reservadas

### Controle de Fluxo
```
if, else, match, loop, while, for, in, break, continue, return
```

### Declarações
```
let, mut, const, fn, entity, contract, struct, enum
```

### Módulos
```
module, use, pub, internal, private
```

### Concorrência
```
async, await, spawn, thread, channel, mutex, atomic
```

### Tratamento de Erros
```
attempt, recover, throw, panic, result, ?
```

### Operadores e Otros
```
self, super, crate, where, impl, trait, type, alias
as, is, in, ref, move, static, virtual, override
```

---

## 3. Sintaxe Básica

### 3.1 Comentários

```astra
// Comentário de linha única

/*
 * Comentário
 * de múltiplas
 * linhas
 */

/// Documentação (atributo)
```

### 3.2 Variáveis

```astra
// Imutável (padrão)
let x: i32 = 10;
let nome = "AstraLang";  // Inferência de tipo

// Mutável
let mut contador = 0;
contador = 1;

// Constante
const MAX_SIZE: usize = 100;
const PI = 3.14159;
```

### 3.3 Tipos Primitivos

```astra
// Inteiros
let i: i8 = 8;
let ui: u16 = 16;
let big: i64 = 64;

// Ponto flutuante
let f32_val: f32 = 3.14;
let f64_val = 3.14159265358979;

// Boolean
let ativo: bool = true;

// Caractere
let c: char = 'A';

// String
let texto: str = "Olá";
let string_mutavel = String::from(" mutável");
```

### 3.4 Operadores

```astra
// Aritméticos
let soma = 5 + 3;
let sub = 10 - 4;
let mult = 6 * 7;
let div = 20 / 4;
let resto = 17 % 5;

// Comparação
let igual = 5 == 5;
let diferente = 3 != 4;
let maior = 10 > 5;
let menor = 3 < 8;
let maior_igual = 7 >= 7;
let menor_igual = 4 <= 5;

// Lógicos
let e = true && false;
let ou = true || false;
let nao = !true;

// Bitwise
let and = 0b1010 & 0b1100;
let or = 0b1010 | 0b1100;
let xor = 0b1010 ^ 0b1100;
let shl = 1 << 3;
let shr = 8 >> 1;

// Atribuição composta
let mut v = 10;
v += 5;
v -= 3;
v *= 2;
v /= 4;

// Ternário
let resultado = if x > 0 { "positivo" } else { "não positivo" };
```

---

## 4. Estruturas de Dados

### 4.1 Struct

```astra
struct Ponto {
    x: f64,
    y: f64,
}

struct Retangulo {
    origem: Ponto,
    largura: f64,
    altura: f64,
}

let p = Ponto { x: 10.0, y: 20.0 };
```

### 4.2 Enum

```astra
enum Resultado {
    Ok(valor: i32),
    Erro(codigo: i32, mensagem: str),
}

enum Estado {
    Inativo,
    Ativo,
    Pendente,
}
```

### 4.3 Array e Slice

```astra
let array = [1, 2, 3, 4, 5];
let slice: &[i32] = &array[1..4];
```

---

## 5. Funções

### 5.1 Declaração Básica

```astra
fn saudar(nome: str) -> str {
    return "Olá, " + nome;
}

fn somar(a: i32, b: i32) -> i32 {
    a + b  // retorno implícito
}
```

### 5.2 Parâmetros

```astra
// Parâmetros mutáveis
fn incrementar(mut valor: i32) -> i32 {
    valor += 1;
    valor
}

// Parâmetros por referência
fn dobrar(ref valor: i32) -> i32 {
    valor * 2
}

// Parâmetros com valor padrão
fn configurar(texto: str, repetir: i32 = 3) {
    for i in 0..repetir {
        println(texto);
    }
}
```

### 5.3 Closures

```astra
let dobro = |x: i32| -> i32 { x * 2 };
let soma = |a, b| a + b;

let numeros = [1, 2, 3, 4];
let duplicados = numeros.map(|x| x * 2);
```

---

## 6. Programação Orientada a Objetos

### 6.1 Entity (Classe)

```astra
entity Pessoa {
    nome: str,
    idade: i32,
    
    fn new(nome: str, idade: i32) -> Self {
        Self { nome, idade }
    }
    
    fn cumprimentar(&self) -> str {
        "Olá, sou " + self.nome
    }
    
    fn set_idade(&mut self, nova_idade: i32) {
        self.idade = nova_idade;
    }
}
```

### 6.2 Contract (Interface)

```astra
contract Printable {
    fn imprimir(&self) -> str;
    fn obter_tipo() -> str;
}

contract Comparavel<T> {
    fn comparar(&self, outro: &T) -> i32;
}
```

### 6.3 Herança e Polimorfismo

```astra
entity Animal {
    nome: str,
    
    fn new(nome: str) -> Self {
        Self { nome }
    }
    
    virtual fn som() -> str {
        "..."
    }
}

entity Cao inherits Animal {
    raca: str,
    
    fn new(nome: str, raca: str) -> Self {
        Self { nome: nome, raca: raca }
    }
    
    override fn som() -> str {
        "Au au!"
    }
}
```

---

## 7. Controle de Fluxo

### 7.1 Condicionais

```astra
if x > 10 {
    println("Maior que 10");
} else if x > 5 {
    println("Maior que 5");
} else {
    println("Menor ou igual a 5");
}
```

### 7.2 Match (Pattern Matching)

```astra
match opcao {
    1 => println("Um"),
    2 => println("Dois"),
    3..=5 => println("Três a cinco"),
    _ => println("Outro valor"),
}

match resultado {
    Ok(valor) => println("Sucesso: {}", valor),
    Err(erro) => println("Erro: {}", erro),
}
```

### 7.3 Loops

```astra
// Loop infinito
loop {
    if condicao { break; }
}

// While
while contador < 10 {
    contador += 1;
}

// For range
for i in 0..100 {
    println(i);
}

// For iterador
for item in lista.iter() {
    println(item);
}
```

---

## 8. Tratamento de Erros

### 8.1 Result

```astra
fn dividir(a: f64, b: f64) -> Result<f64, str> {
    if b == 0.0 {
        return Err("Divisão por zero");
    }
    Ok(a / b)
}

// Uso
match dividir(10.0, 2.0) {
    Ok(r) => println("Resultado: {}", r),
    Err(e) => println("Erro: {}", e),
}
```

### 8.2 Attempt / Recover

```astra
attempt {
    let arquivo = abrir_arquivo("dados.txt")?;
    let conteudo = ler(arquivo)?;
    processar(conteudo);
} recover (erro) {
    println("Erro capturado: {}", erro);
}
```

### 8.3 Panic

```astra
panic!("Erro fatal: elemento não encontrado");
```

---

## 9. Módulos e Visibilidade

### 9.1 Módulo

```astra
module matematica {
    pub fn raiz_quadrada(x: f64) -> f64 {
        // implementação
    }
    
    fn funcao_interna() {
        // só acessível dentro do módulo
    }
}
```

### 9.2 Visibilidade

```astra
pub         // Público - acessível em qualquer lugar
pub(crate) // Interno ao crate
internal    // Interno ao módulo pai
private     // Privado ao módulo atual
```

### 9.3 Imports

```astra
use std::io::{File, stdin};
use std::collections::HashMap as Mapa;
use matematica::{raiz_quadrada, PI};
```

---

## 10. Concorrência

### 10.1 Threads

```astra
spawn fn() {
    println("Thread secundária");
}

let handle = spawn fn() -> i32 {
    // trabalho
    42
};

let resultado = handle.join();
```

### 10.2 Async/Await

```astra
async fn buscar_dados(url: str) -> Result<Dados, Erro> {
    // código assíncrono
}

let dados = await buscar_dados("https://api.exemplo.com");
```

### 10.3 Channels

```astra
let (tx, rx) = channel();

spawn fn() {
    tx.send("mensagem");
};

let msg = rx.recv();
```

### 10.4 Mutex

```astra
let mutex = Mutex::new(0);

spawn fn() {
    let mut valor = mutex.lock();
    *valor += 1;
};
```

---

## 11. Generics

```astra
fn maior<T: Comparable>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

entity Cache<K, V> {
    dados: HashMap<K, V>,
    
    fn get(&self, chave: K) -> Option<&V> {
        self.dados.get(&chave)
    }
}
```

---

## 12. lifetimes

```astra
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

entity Texto<'a> {
    conteudo: &'a str,
}
```

---

## 13. Sistema de Tipos

### 13.1 Type Alias

```astra
type Matrix = Vec<Vec<f64>>;
type Callback = fn(i32) -> i32;
```

### 13.2 Trait Objects

```astra
let impressor: &dyn Printable = &objeto;
```

---

## 14. Atributos

```astra
#[test]
fn teste_unitario() {
    assert_eq!(somar(2, 2), 4);
}

#[inline]
fn funcao_inline() { }

#[deprecated]
fn funcao_antiga() { }
```

---

## 15. Gramática EBNF (Resumo)

```ebnf
programa = { declaracao } ;

declaracao = 
    | modulo
    | funcao
    | entidade
    | contrato
    | estrutura
    | enumeracao
    | comando ;

modulo = 'module' identificador '{' { declaracao } '}' ;

funcao = 'fn' identificador '(' [parametros] ')' ['->' tipo] bloco ;

entidade = 'entity' identificador ['inherits' tipo] '{' { membro } '}' ;

contrato = 'contract' identificador '{' { assinatura_metodo } '}' ;

estrutura = 'struct' identificador '{' { campo } '}' ;

enumeracao = 'enum' identificador '{' { variante } '}' ;

comando = 
    | 'let' ['mut'] identificador [':' tipo] ['=' expressao] ';'
    | expressao ';'
    | 'if' expressao bloco { 'else' ('if' expressao | bloco) }
    | 'match' expressao '{' { caso } '}'
    | 'for' identificador 'in' expressao bloco
    | 'while' expressao bloco
    | 'loop' bloco
    | 'return' [expressao] ';'
    ;
```

---

## 16. Convenções de Código

### Nomenclatura
- **Funções:** `camelCase` (ex: `calcularTotal`)
- **Variáveis:** `snake_case` (ex: `contador_total`)
- **Tipos/Entidades:** `PascalCase` (ex: `PessoaFisica`)
- **Constantes:** `SCREAMING_SNAKE_CASE` (ex: `MAX_TAMANHO`)
- **Módulos:** `snake_case` (ex: `meu_modulo`)

### Formatação
- Indentação: 4 espaços
- Linhas máximo: 100 caracteres
- Espaços após vírgula
- Sem ponto e vírgula em estruturas de controle

---

## 17. Benchmarks Comparativos (Meta)

AstraLang deve ser comparada com:

| Operação | C | Rust | Go | AstraLang (Meta) |
|----------|---|---|---|---|
| Loop simples | O(1) | O(1) | O(1) | O(1) |
| Alocação heap | O(1) | O(1) | O(1) | O(1) |
| Thread spawn | ~10μs | ~1μs | ~2μs | ~2μs |
| GC overhead | N/A | Opcional | ~5-10% | Opcional ~3% |

---

## 18. Roadmap de Implementação

1. **Lexer/Parser** - Análise léxica e sintática
2. **AST** - Árvore sintática abstrata
3. **Type Checker** - Verificação de tipos
4. **Borrow Checker** - Verificação de ownership
5. **IR** - Representação intermediária
6. **CodeGen** - Geração de código LLVM
7. **Runtime** - Sistema de execução
8. **Stdlib** - Biblioteca padrão
9. **Package Manager** - Gerenciador de pacotes

---

*Especificação versão 0.1.0*

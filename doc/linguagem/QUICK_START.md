# Documentação ASTRALANG

## Visão Geral

AstraLang é uma linguagem de programação compilada, de alta performance, diseñada para competir com C, Rust e Go.

## Instalação

### Pré-requisitos

- Rust (para compilar o compilador)
- LLVM (para geração de código nativo)
- Sistema operacional: Linux, macOS, ou Windows

### Compilando o Compilador

```bash
# Clone o repositório
git clone https://github.com/astralang/astrac.git
cd astrac

# Compile
cargo build --release

# Instale
cargo install --path .
```

## Primeiro Programa

```astra
fn main() {
    println("Olá, AstraLang!");
}
```

Salve como `ola.astra` e execute:

```bash
astrac run ola.astra
```

## Sintaxe

### Variáveis

```astra
// Imutável
let x = 10;

// Mutável
let mut y = 20;
y = 30;

// Tipagem explícita
let nome: str = "AstraLang";
```

### Funções

```astra
fn somar(a: i32, b: i32) -> i32 {
    a + b
}

// Função com inferência
fn mult(a, b) = a * b
```

### Entidades (Classes)

```astra
entity Pessoa {
    nome: str,
    idade: i32,
    
    fn new(nome: str, idade: i32) -> Self {
        Self { nome, idade }
    }
    
    fn cumprimentar(&self) -> str {
        "Olá, " + self.nome
    }
}
```

## Conceitos Fundamentais

### Ownership

AstraLang usa um sistema de ownership para garantir segurança de memória sem garbage collector:

```astra
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 é "movido" para s2
    
    // println(s1); // ERRO: s1 não é mais válido
    println(s2);   // OK
}
```

### Borrowing

```astra
fn calcular_tamanho(s: &str) -> i32 {
    s.len() as i32
}

fn main() {
    let s = String::from("hello");
    let len = calcular_tamanho(&s);
    // s ainda é válido aqui
}
```

### Lifetimes

```astra
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

## Concorrência

### Threads

```astra
fn main() {
    let handle = spawn fn() {
        println("Thread secundária");
    };
    
    handle.join();
}
```

### Async/Await

```astra
async fn buscar_dados() -> str {
    // código assíncrono
}

fn main() {
    let dados = await buscar_dados();
}
```

## Módulos

```astra
module matematica {
    pub fn raiz(x: f64) -> f64 {
        x.sqrt()
    }
}

use matematica::raiz;

fn main() {
    println(raiz(16));
}
```

## Pacotes

Crie um arquivo `astralang.toml`:

```toml
[package]
name = "meu_pacote"
version = "1.0.0"

[dependencies]
serde = "^1.0"
```

Instale com:

```bash
apm install serde
```

## Ferramentas

| Comando | Descrição |
|---------|-----------|
| `astrac new` | Cria novo projeto |
| `astrac build` | Compila o projeto |
| `astrac run` | Executa o projeto |
| `astrac test` | Executa testes |
| `astrac fmt` | Formata código |
| `astrac doc` | Gera documentação |

## Performance

AstraLang usa LLVM para geração de código, oferecendo:

- Otimizações agressivas (-O3)
- LLVM-based JIT (opcional)
- Zero-cost abstractions

## Roadmap

- [x] Lexer e Parser
- [x] Sistema de Tipos
- [ ] Borrow Checker completo
- [ ] Geração LLVM
- [ ] Runtime
- [ ] Biblioteca Padrão completa
- [ ] Package Manager
- [ ] IDE support (LSP)

## Contribuição

Contribuições são bem-vindas! Por favor, veja CONTRIBUTING.md para detalhes.

## Licença

MIT License - veja LICENSE para detalhes.

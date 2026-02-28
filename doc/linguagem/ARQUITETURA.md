# Arquitetura do Compilador AstraLang

## Visão Geral

```
astralang/
├── compiler/           # Compilador (Rust)
│   ├── src/
│   │   ├── main.rs     # Entry point CLI
│   │   ├── lib.rs     # Biblioteca principal
│   │   ├── lexer.rs   # Análise léxica
│   │   ├── parser.rs  # Análise sintática
│   │   ├── ast.rs     # Definições AST
│   │   ├── semantic_analysis.rs  # Análise semântica
│   │   ├── type_system.rs        # Sistema de tipos
│   │   ├── borrow_checker.rs     # Verificação de ownership
│   │   ├── ir.rs       # Geração de IR
│   │   ├── codegen.rs  # Geração de código LLVM
│   │   ├── optimizer.rs # Otimizações
│   │   ├── formatter.rs # Formatador de código
│   │   └── docgen.rs   # Gerador de documentação
│   └── Cargo.toml
│
├── stdlib/            # Biblioteca padrão
│   ├── core.astra     # Tipos básicos
│   ├── string.astra   # Strings
│   ├── vec.astra      # Vetores
│   ├── option.astra   # Option<T>
│   ├── collections.astra # Coleções
│   ├── test.astra     # Framework de testes
│   └── macro.astra   # Macros
│
├── runtime/           # Runtime em Rust
│   ├── src/lib.rs
│   └── runtime.astra  # Runtime em AstraLang
│
├── package-manager/   # Gerenciador de pacotes (APM)
│   └── src/main.rs
│
├── examples/          # Exemplos
│   ├── fundamentals/
│   ├── data_structures/
│   ├── oop/
│   ├── functional/
│   ├── concurrency/
│   └── design_patterns/
│
├── tests/             # Testes
│   └── *.astra
│
└── doc/               # Documentação
    ├── manual.md
    ├── instalacao.md
    └── ReferenciaRapida.md
```

## Pipeline de Compilação

```
Código Fonte (.astra)
        │
        ▼
   ┌─────────┐
   │  Lexer  │  Tokenização
   └─────────┘
        │
        ▼
   ┌─────────┐
   │ Parser  │  Geração AST
   └─────────┘
        │
        ▼
   ┌──────────────────┐
   │ Semantic Analyzer│  Resolução de nomes
   └──────────────────┘
        │
        ▼
   ┌────────────────┐
   │  Type System   │  Verificação de tipos
   └────────────────┘
        │
        ▼
   ┌─────────────────┐
   │ Borrow Checker  │  Ownership & lifetimes
   └─────────────────┘
        │
        ▼
   ┌──────────────┐
   │  Optimizer  │  Otimizações
   └──────────────┘
        │
        ▼
   ┌─────────┐
   │IR Gen   │  IR intermediário
   └─────────┘
        │
        ▼
   ┌─────────────┐
   │CodeGen LLVM │  Geração LLVM IR
   └─────────────┘
        │
        ▼
   ┌─────────────┐
   │   Clang    │  Código de máquina
   └─────────────┘
        │
        ▼
   Executável
```

## Módulos do Compilador

### 1. Lexer (`lexer.rs`)

Responsável por converter o código fonte em tokens.

```rust
// Tokens reconhecidos
enum Token {
    // Palavras reservadas
    KwFn, KwLet, KwMut, KwConst,
    KwIf, KwElse, KwMatch,
    KwLoop, KwWhile, KwFor,
    KwBreak, KwContinue, KwReturn,
    KwStruct, KwEnum, KwTrait,
    // Símbolos
    Plus, Minus, Star, Slash,
    LParen, RParen, LBrace, RBrace,
    // Literais
    Int(i64), Float(f64), Bool(bool), Str(String),
    // Identificador
    Ident(String),
}
```

### 2. Parser (`parser.rs`)

Constrói a Árvore de Sintaxe Abstrata (AST).

```rust
// Nós principais da AST
enum ASTNode {
    Program(Vec<ASTNode>),
    Function(FunctionDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Let { name, value, var_type, is_mut },
    Return(Option<Box<ASTNode>>),
    Expr(Expr),
    // ...
}
```

### 3. Semantic Analyzer (`semantic_analysis.rs`)

Faz resolução de nomes e validações semânticas.

- Escopo de variáveis
- Resolução de tipos
- Verificação de visibilidade

### 4. Type System (`type_system.rs`)

Sistema de tipos com inferência e unificação.

```rust
struct TypeEnvironment {
    types: HashMap<String, Type>,
    constraints: Vec<TypeConstraint>,
}

enum Type {
    Int64, Int32, // ...
    Float64, Float32,
    Bool, Char, Str,
    Reference(Box<Type>),
    Pointer(Box<Type>),
    Array(Box<Type>, Option<usize>),
    Function(Box<Type>, Vec<Type>),
    // ...
}
```

### 5. Borrow Checker (`borrow_checker.rs`)

Verifica regras de ownership e borrowing.

```rust
enum OwnershipState {
    Owned,
    BorrowedImmutable,
    BorrowedMutable,
    Moved,
}

struct BorrowChecker {
    variable_owners: HashMap<String, OwnershipState>,
    borrow_count: HashMap<String, usize>,
}
```

### 6. IR Generator (`ir.rs`)

Gera Representação Intermediária.

```rust
enum IROp {
    Add(IRValue, IRValue),
    Sub(IRValue, IRValue),
    // ...
    Load(IRValue),
    Store(IRValue, IRValue),
    Call(String, Vec<IRValue>),
    // ...
}
```

### 7. CodeGen (`codegen.rs`)

Gera código LLVM IR.

```rust
fn llvm_type(&self, ty: &Type) -> String {
    match ty {
        Type::Int64 => "i64".to_string(),
        Type::Float64 => "double".to_string(),
        // ...
    }
}
```

### 8. Optimizer (`optimizer.rs`)

Aplica otimizações no código.

- Constant folding
- Dead code elimination
- Inlining
- Loop unrolling

## Formato do Arquivo .astra

Arquivos AstraLang têm extensão `.astra`.

### Exemplo de Estrutura

```astra
// Comentários
module nome_modulo {

// Imports
use std::io;

// Constantes
const MAX = 100;

// Funções
fn main() {
    // código
}

// Structs
struct MyStruct {
    field: Type,
}

// Traits
trait MyTrait {
    fn method(&self);
}

}
```

## Sistema de Módulos

```
module foo {
    pub fn public_fn() { }
    fn private_fn() { }
}

use foo::public_fn;
```

## Sistema de Tipos

### Inference de Tipo

```astra
let x = 10;        // infere i64
let nome = "teste"; // infere str
```

### Tipos Genéricos

```astra
struct Box<T> {
    value: T,
}

let b = Box { value: 42 };
```

### Traits como Bounds

```astra
fn print_all<T: Printable>(items: [T]) {
    for item in items {
        item.print();
    }
}
```

## Memory Model

### Stack
- Variáveis locais
- Chamadas de função

### Heap
- `Box<T>` - alocação heap
- `Vec<T>` - vetor dinâmico
- `String` - string heap

### Ownership
- Cada valor tem um owner
- Transferência de ownership com `move`
- Borrowing com `&` e `&mut`

## Runtime

### Inicialização

```c
// _astrac_start()
// - Inicializa memória
// - Chama main()
// - Limpa recursos
```

### Funções Built-in

```astra
println()   // Print com newline
print()     // Print sem newline
dbg!()      // Debug print
format!()   // Formatar string
panic!()    // Causar pânico
```

## ABI

### Chamada de Função

- Parâmetros em registradores (quando possível)
- Stack para parâmetros grandes
- C calling convention (compatível com C)

### Representação de Dados

```
bool:    i8
char:    i8 (UTF-8)
i32:     32-bit integer
i64:     64-bit integer
f64:     64-bit float
pointer: 64-bit (native)
```

## Extensibilidade

### Macros

```astra
macro_rules! minha_macro {
    ($x:expr) => {
        // código
    };
}
```

### Native Functions

```astra
native fn c_function(arg: Type) -> ReturnType;
```

### Plugins (Futuro)

```toml
[plugins]
my_plugin = "path/to/plugin"
```

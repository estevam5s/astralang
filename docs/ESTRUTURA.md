# Estrutura do Projeto ASTRALANG

## Visão Geral

O projeto ASTRALANG está organizado da seguinte forma:

```
astralang/
├── compiler/           # Compilador (Rust)
│   ├── src/
│   │   ├── main.rs    # CLI entry point
│   │   ├── lib.rs     # Biblioteca principal
│   │   ├── lexer.rs   # Analisador léxico
│   │   ├── parser.rs  # Analisador sintático
│   │   ├── ast.rs     # Definições da AST
│   │   ├── semantic_analysis.rs
│   │   ├── type_system.rs
│   │   ├── borrow_checker.rs
│   │   ├── optimizer.rs
│   │   ├── ir.rs
│   │   └── codegen.rs
│   └── Cargo.toml
├── runtime/            # Runtime (futuro)
├── std/                # Biblioteca padrão (futuro)
├── package-manager/    # Gerenciador de pacotes (futuro)
├── examples/           # Exemplos
│   ├── fundamentals/
│   ├── control_flow/
│   ├── data_structures/
│   ├── oop/
│   ├── functional/
│   └── concurrency/
├── tests/              # Testes
├── benchmarks/         # Benchmarks
├── docs/               # Documentação
└── README.md
```

## Módulos do Compilador

### 1. Lexer (`lexer.rs`)
- Tokenização do código fonte
- Reconhecimento de palavras reservadas
- Tratamento de comentários
- Geração de tokens

### 2. Parser (`parser.rs`)
- Análise sintática
- Geração de AST
- Suporte a toda a sintaxe da linguagem

### 3. AST (`ast.rs`)
- Definições de nós da árvore sintática
- Tipos de dados
- Representação intermediária

### 4. Análise Semântica (`semantic_analysis.rs`)
- Resolução de nomes
- Verificação de escopos
- Análise contextual

### 5. Sistema de Tipos (`type_system.rs`)
- Inferência de tipos
- Verificação de tipos
- Unificação

### 6. Borrow Checker (`borrow_checker.rs`)
- Verificação de ownership
- Lifetime analysis
- Regras de borrowing

### 7. Otimizador (`optimizer.rs`)
- Constant folding
- Dead code elimination
- Inlining

### 8. IR (`ir.rs`)
- Representação intermediária
- Preparação para code generation

### 9. CodeGen (`codegen.rs`)
- Geração de LLVM IR
- Geração de executáveis
- Suporte a bibliotecas

## Próximos Passos

1. ✅ Estrutura de diretórios
2. ✅ Especificação da linguagem
3. ✅ Compilador básico (lexer + parser + stubs)
4. ⏳ Exemplos básicos
5. ⏳ Runtime
6. ⏳ Biblioteca padrão
7. ⏳ Package Manager
8. ⏳ Testes completos

## Palavras Reservadas

```
let, mut, const, fn, entity, contract, struct, enum
module, use, pub, private, internal
if, else, match, loop, while, for, in, break, continue, return
async, await, spawn, thread, channel, mutex, atomic
attempt, recover, throw, panic
self, super, crate, where, impl, trait, type, as, is, ref, move
```

## Sintaxe Principal

### Variáveis
```astra
let x: i32 = 10;
let mut y = 20;
const MAX = 100;
```

### Funções
```astra
fn soma(a: i32, b: i32) -> i32 {
    a + b
}
```

### Entidades
```astra
entity Pessoa {
    nome: str,
    
    fn new(nome: str) -> Self {
        Self { nome }
    }
}
```

### Módulos
```astra
module matematica {
    pub fn raiz(x: f64) -> f64 { ... }
}
```

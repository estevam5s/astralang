# Roadmap de Desenvolvimento - AstraLang

> **Versão**: 0.1.0  
> **Última Atualização**: Fevereiro 2026  
> **Status**: Em Desenvolvimento

---

## Sumário

1. [Visão Geral](#visão-geral)
2. [Fase 1: Fundamentos e Correções](#fase-1-fundamentos-e-correções)
3. [Fase 2: Sistema de Tipos](#fase-2-sistema-de-tipos)
4. [Fase 3: Recursos de Linguagem](#fase-3-recursos-de-linguagem)
5. [Fase 4: Compilador](#fase-4-compilador)
6. [Fase 5: Biblioteca Padrão](#fase-5-biblioteca-padrão)
7. [Fase 6: Ferramentas e Infraestrutura](#fase-6-ferramentas-e-infraestrutura)
8. [Fase 7: Testes e Qualidade](#fase-7-testes-e-qualidade)
9. [Fase 8: Documentação](#fase-8-documentação)
10. [Priorização por Versão](#priorização-por-versão)

---

## Visão Geral

Este documento apresenta o roadmap completo para o desenvolvimento da linguagem de programação **AstraLang**. O objetivo é transformar o protótipo atual em uma linguagem robusta, production-ready, com todas as funcionalidades esperadas de uma linguagem moderna.

### Estado Atual (Fevereiro 2026)

| Componente | Status | Cobertura |
|------------|--------|-----------|
| Lexer | Parcialmente Funcional | ~70% |
| Parser | Parcialmente Funcional | ~75% |
| Semantic Analysis | Parcialmente Funcional | ~60% |
| Type Checker | Parcialmente Funcional | ~45% |
| Borrow Checker | Implementado | ~60% |
| Otimizador | Básico | ~30% |
| CodeGen (LLVM) | Parcial | ~60% |
| LSP | Básico | ~40% |
| Stdlib | Parcial | ~30% |

> **Correções Fevereiro 2026**: Float CodeGen ✅, String CodeGen ✅, Tuple types ✅, Arrays ✅, Match expression ✅ (select-based), Wildcard pattern ✅, Generics type inference ✅, Generics functions ✅, Herança (type system) ✅, Function return values ✅, Function parameter handling ✅, Call result naming ✅, Binary expression precedence ✅, Nested scope resolution ✅, Method calls IR ✅, Closures parsing ✅, Global variables ✅, Constexpr ✅, Shadowing ✅, char Unicode ✅, Vec<T> ✅, Slices ✅, Tuplas ✅, Option<T> ✅, Result<T, E> ✅

---

## Fase 1: Fundamentos e Correções

### 1.1 Correções de Bugs Críticos

#### 1.1.1 Parser
- [x] **Bug**: Parsing de generics com múltiplos parâmetros (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Tratamento de expressões binárias com precedência correta (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Handling de imports com paths relativos
- [x] **Bug**: Parsing de closures com || (CORRIGIDO - Fevereiro 2026)
- [x] **Melhoria**: Mensagens de erro mais descritivas

#### 1.1.2 Semantic Analysis
- [x] **Bug**: Resolução de nomes em escopos aninhados (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Herança múltipla não funciona corretamente (CORRIGIDO - Fevereiro 2026 - type system)
- [x] **Bug**: Trait/Contract implementation validation
- [x] **Melhoria**: Tracking de linha/coluna para todos os erros

#### 1.1.3 Type System
- [x] **Bug**: Unificação de tipos genéricos (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Type inference para closures
- [x] **Bug**: Trait bounds não são validados
- [x] **Melhoria**: Implementar trait `Copy` para tipos primitivos
- [x] **Melhoria**: Suporte a tipos tuple em retornos (CORRIGIDO - Fevereiro 2026)

#### 1.1.4 CodeGen
- [x] **Bug**: Geração de código para tipos float (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: String handling - CodeGen corrigido (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Match expression não avalia apenas o braço correspondente (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Wildcard pattern `_` não reconhecido (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Funções não retornam valor corretamente (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Call result naming (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: Method call result naming (CORRIGIDO - Fevereiro 2026)
- [x] **Bug**: String format specifier (parser - %d vs %s)
- [x] **Bug**: Arrays dinâmicos não são alocados
- [x] **Bug**: Entity constructors não geram LLVM functions
- [x] **Melhoria**: Suporte a mais instruções LLVM

### 1.2 Estruturas de Dados Fundamentais

#### 1.2.1 Variáveis
| Recurso | Status | Prioridade | Notas |
|---------|--------|------------|-------|
| `let` imutável | ✅ Funcional | - | - |
| `mut` mutável | ✅ Funcional | - | - |
| Variáveis globais | ✅ Funcional | Alta | Implementado (Fevereiro 2026) |
| Constexpr | ✅ Funcional | Média | Implementado (Fevereiro 2026) |
| Shadowing | ✅ Funcional | Média | Implementado (Fevereiro 2026) |

#### 1.2.2 Tipos Primitivos
| Tipo | Status | Notas |
|------|--------|-------|
| `i8`, `i16`, `i32`, `i64`, `i128` | ✅ Funcional | - |
| `u8`, `u16`, `u32`, `u64`, `u128` | ✅ Funcional | - |
| `f32`, `f64` | ✅ Funcional | CodeGen corrigido (Fevereiro 2026) |
| `bool` | ✅ Funcional | - |
| `char` | ✅ Funcional | Unicode (i32) - Fevereiro 2026 |
| `str` (literal) | ✅ Funcional | - |
| `String` | ✅ Funcional | Stdlib existente, format specifier parcial |

#### 1.2.3 Tipos Compostos
| Tipo | Status | Notas |
|------|--------|-------|
| Arrays fixos `[T; n]` | ✅ Funcional | CodeGen funcionando |
| Arrays dinâmicos `Vec<T>` | ✅ Funcional | Stdlib existente |
| Slices `&[T]` | ✅ Funcional | Suporte básico |
| Tuplas `(T1, T2, ...)` | ✅ Funcional | CodeGen funcionando |
| Option<T> | ✅ Funcional | Stdlib existente |
| Result<T, E> | ✅ Funcional | Stdlib existente |

---

## Fase 2: Sistema de Tipos

### 2.1 Tipos Genéricos

- [x] Implementar **generics** com type parameters: `fn foo<T>(x: T) -> T` (Parser - Fevereiro 2026)
- [x] Implementar **generics** em entities: `entity Box<T> { ... }` (Parser - Fevereiro 2026)
- [x] Implementar **trait bounds**: `where T: Clone` (Implementado - Fevereiro 2026)
- [x] Implementar **multiple bounds**: `T: Clone + Debug` (Implementado - Fevereiro 2026)
- [x] Implementar **lifetime annotations**: `'a`, `'static` (Implementado - Fevereiro 2026)
- [x] Implementar **associated types**: em traits (Implementado - Fevereiro 2026)

### 2.2 Sistema de Traits/Contracts

| Recurso | Status | Notas |
|---------|--------|-------|
| Definição de trait | ✅ Funcional | - |
| Implementação | ✅ Funcional | - |
| Trait inheritance | ✅ Implementado | Fevereiro 2026 - extends Parent1 + Parent2 |
| Default methods | ✅ Implementado | Fevereiro 2026 - corpo com {} |
| Associated types | ✅ Implementado | Fevereiro 2026 |
| Generic traits | ✅ Implementado | Fevereiro 2026 | |

### 2.3 Inferência de Tipos

- [x] Inferência em expressões complexas (Implementado - Fevereiro 2026)
- [x] Type hints em closures (Implementado - Fevereiro 2026)
- [x] Return type inference (Implementado - Fevereiro 2026)
- [x] Pattern matching type inference (Implementado - Fevereiro 2026)

---

## Fase 3: Recursos de Linguagem

### 3.1 Controle de Fluxo

| Recurso | Status | Notas |
|---------|--------|-------|
| `if/else` | ✅ Funcional | - |
| `match` | ✅ Funcional | Statement e expressão funcionando (select-based) |
- [ ] Match expressions com guards: `match x { n if n > 0 => ... }`
- [ ] Match expressions com ranges: `0..=10 => ...`
- [ ] Loop labels: `'outer: loop { ... break 'outer }`
- [ ] Destructuring em match arms

### 3.2 Programação Orientada a Objetos

AstraLang usa `entity` (similar a `class`) para OOP. Estado atual:

| Recurso | Status | Notas |
|---------|--------|-------|
| Definição de entity | ✅ Funcional | - |
| Campos | ✅ Funcional | - |
| Métodos | ⚠️ Parcial | Parsing funciona, method calls precisam de CodeGen |
| `self` parameter | ✅ Funcional | - |
| Construtores | ❌ Não funciona | CodeGen bug - method calls não geram valor |
| Herança | ⚠️ Parcial | Type system funciona, CodeGen incompleto |
| Polimorfismo | ❌ Não implementado | - |
| Interfaces (contracts) | ⚠️ Parcial | - |
| Visibilidade | ⚠️ Parcial | `pub` funciona, outros não |

**Roteiro OOP**:
- [ ] Implementar herança única
- [ ] Implementar herança múltipla via interfaces
- [ ] Virtual method tables para polimorfismo
- [ ] `super` keyword
- [ ] Method overriding
- [ ] Abstract entities/methods

### 3.3 Ownership e Borrowing

| Recurso | Status | Notas |
|---------|--------|-------|
| Ownership | ⚠️ Parcial | Básico implementado |
| Borrowing (`&T`) | ⚠️ Parcial | Parsing funciona |
| Mutable borrowing (`&mut T`) | ⚠️ Parcial | Parsing funciona |
| Lifetime tracking | ❌ Não implementado | - |
| `move` keyword | ⚠️ Parcial | Parsing funciona |

**Melhorias necessárias**:
- [ ] Full lifetime elision rules
- [ ] Lifetime annotations em methods
- [ ] `'static` lifetime
- [ ] Lifetime variance

### 3.4 Tratamento de Exceções

| Recurso | Status | Notas |
|---------|--------|-------|
| `throw` | ✅ Funcional | - |
| `try/attempt...recover` | ⚠️ Parcial | - |
| Panic handling | ❌ Não implementado | - |
| Custom exceptions | ❌ Não implementado | - |

**Roteiro**:
- [ ] Sistema de exceptions customizável
- [ ] Stack traces em panics
- [ ] `catch` blocks
- [ ] Exception propagation

### 3.5 Concorrência

| Recurso | Status | Notas |
|---------|--------|-------|
| `spawn` | ⚠️ Parcial | Parsing funciona |
| `await` | ⚠️ Parcial | Parsing funciona |
| Channels | ❌ Não implementado | Keyword existe mas não funciona |
| Mutex | ❌ Não implementado | Keyword existe mas não funciona |
| Atomics | ❌ Não implementado | Keyword existe mas não funciona |

**Roteiro**:
- [ ] Green threads / coroutines
- [ ] Channel implementation
- [ ] Mutex e primitives de sincronização
- [ ] Task scheduling
- [ ] Async/await runtime

### 3.6 Strings e Coleções

| Recurso | Status | Notas |
|---------|--------|-------|
| String literals | ✅ Funcional | - |
| String concatenation | ⚠️ Parcial | Apenas `+` básico |
| String methods | ❌ Não implementado | Precisa std |
| Interpolação | ❌ Não implementado | `"Hello {name}"` |
| Unicode | ❌ Não implementado | - |

**Coleções**:
- [ ] `Vec<T>` - Dynamic array
- [ ] `HashMap<K, V>` - Hash map
- [ ] `HashSet<T>` - Hash set
- [ ] `LinkedList<T>` - Linked list
- [ ] `Box<T>` - Heap allocation

### 3.7 Functional Programming

- [ ] **Closures**: Implementar captura por referência/move
- [ ] **Iterators**: `map`, `filter`, `fold`, etc.
- [ ] **Higher-order functions**: Functions as parameters
- [ ] **Pattern matching**: Advanced patterns
- [ ] **Destructuring**: Tuple, struct, array

---

## Fase 4: Compilador

### 4.1 Lexer (Análise Léxica)

**Tokens suportados**: ~80+

**Melhorias**:
- [ ] Suporte a unicode em identifiers
- [ ] Raw strings: `r"..."`, `r#"..."#`
- [ ] Byte strings: `b"..."`
- [ ] Comments aninhados
- [ ] Macros hygenicas

### 4.2 Parser

**Estruturas suportadas**:
- [x] Functions
- [x] Entities (classes)
- [x] Structs
- [x] Enums
- [x] Traits/Contracts
- [x] Modules

**Melhorias**:
- [ ] Parsing de macros
- [ ] Parsing de attributes
- [ ] Derive macros
- [ ] Procedural macros

### 4.3 Semantic Analysis

- [ ] Name resolution completo
- [ ] Visibility checking
- [ ] Module resolution
- [ ] Import resolution

### 4.4 Type Checker

- [ ] Type inference para todos os casos
- [ ] Trait solving completo
- [ ] Type coercion
- [ ] Auto-deref

### 4.5 Otimizador

**Passes implementados**:
- [x] Constant folding
- [x] Dead code elimination
- [ ] Copy propagation
- [ ] Common subexpression elimination
- [ ] Loop unrolling
- [ ] Function inlining
- [ ] DCE (Data flow)
- [ ] Memory to register

### 4.6 Code Generator (LLVM)

**Instruções suportadas**:
- [x] Aritmética básica
- [x] Comparações
- [x] Control flow
- [x] Funções com parâmetros e retornos
- [x] Generics funções
- [ ] Structs
- [ ] Enums
- [x] Pattern matching (select-based)
- [ ] Exception handling
- [ ] Concurrent primitives

---

## Fase 5: Biblioteca Padrão (Stdlib)

### 5.1 Módulos Existentes

| Módulo | Status | Descrição |
|--------|--------|-----------|
| `std.io` | ✅ Implementado | I/O completo (File, Dir, Path) - Fevereiro 2026 |
| `std.math` | ✅ Implementado | Funções matemáticas completas - Fevereiro 2026 |
| `std.collections` | ✅ Implementado | Vec, HashMap, HashSet, LinkedList - Fevereiro 2026 |
| `std.threading` | ✅ Implementado | Threads, Mutex, Channels - Fevereiro 2026 |
| `std.testing` | ✅ Implementado | Testing utilities - Fevereiro 2026 |
| `std.sync` | ✅ Implementado | Mutex, RwLock, Channel, Arc, Barrier - Fevereiro 2026 |
| `std.alloc` | ✅ Implementado | Box, Ptr, Mem - Fevereiro 2026 |
| `std.convert` | ✅ Implementado | Into, From, AsRef, TryFrom - Fevereiro 2026 |
| `std.fmt` | ✅ Implementado | Display, Debug, Formatting - Fevereiro 2026 |
| `std.os` | ✅ Implementado | Args, Env - Fevereiro 2026 |
| `std.random` | ✅ Implementado | Random number generation - Fevereiro 2026 |
| `std.string` | ✅ Implementado | String utilities - Fevereiro 2026 |
| `std.thread` | ✅ Implementado | Threading, Duration - Fevereiro 2026 |
| `std.time` | ✅ Implementado | SystemTime, Instant - Fevereiro 2026 |
| `std.prelude` | ✅ Implementado | Default imports - Fevereiro 2026 |
| `std.error` | ✅ Implementado | Error handling - Fevereiro 2026 |
| `std.mem` | ✅ Implementado | Memory operations - Fevereiro 2026 |
| `std.net` | ❌ Não implementado | Networking (futuro) |

### 5.2 Módulos Criados

```
std/
├── alloc/          # Memory allocation ✅
│   └── box.astra
├── collections/    # Data structures ✅
│   ├── vec.astra
│   ├── hashmap.astra
│   ├── hashset.astra
│   └── list.astra
├── convert/       # Type conversions ✅
│   └── convert.astra
├── error/         # Error handling ✅
│   └── error.astra
├── fmt/           # Formatting ✅
│   └── fmt.astra
├── io/            # I/O ✅
│   └── file.astra
├── math/          # Math ✅
│   └── trig.astra
├── mem/           # Memory operations ✅
│   └── mem.astra
├── os/            # OS-specific ✅
│   └── os.astra
├── prelude/       # Default imports ✅
│   └── prelude.astra
├── random/        # Random ✅
│   └── random.astra
├── string/        # String utilities ✅
│   └── string.astra
├── sync/          # Synchronization ✅
│   └── sync.astra
├── testing/       # Testing ✅
│   └── testing.astra
├── thread/        # Threading ✅
│   └── thread.astra
└── time/          # Time/date ✅
    └── time.astra
```

### 5.3 Implementações Prioritárias

#### Option<T> e Result<T, E>
```astra
pub enum Option<T> {
    Some(T),
    None
}

pub enum Result<T, E> {
    Ok(T),
    Err(E)
}
```

#### Vec<T>
```astra
pub struct Vec<T> {
    data: *mut T,
    len: usize,
    capacity: usize
}

impl<T> Vec<T> {
    pub fn new() -> Vec<T>
    pub fn push(&mut self, value: T)
    pub fn pop(&mut self) -> Option<T>
    pub fn get(&self, index: usize) -> Option<&T>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```

#### HashMap<K, V>
```astra
pub struct HashMap<K, V> { ... }

impl<K, V> HashMap<K, V> {
    pub fn new() -> HashMap<K, V>
    pub fn insert(&mut self, key: K, value: V) -> Option<V>
    pub fn get(&self, key: &K) -> Option<&V>
    pub fn remove(&mut self, key: &K) -> Option<V>
    pub fn contains_key(&self, key: &K) -> bool
    pub fn len(&self) -> usize
}
```

---

## Fase 6: Ferramentas e Infraestrutura

### 6.1 Gerenciador de Pacotes (Pkg)

Estado atual: Estrutura básica existe

**Funcionalidades a implementar**:
- [ ] `pkg init` - Inicializar projeto
- [ ] `pkg add <package>` - Adicionar dependência
- [ ] `pkg remove <package>` - Remover dependência
- [ ] `pkg build` - Compilar projeto
- [ ] `pkg run` - Executar projeto
- [ ] `pkg test` - Rodar testes
- [ ] `pkg publish` - Publicar pacote
- [ ] `pkg search` - Buscar pacotes

### 6.2 LSP (Language Server)

**Funcionalidades atuais**:
- [x] Completion básico
- [x] Definition provider
- [x] References provider
- [x] Hover provider
- [x] Diagnostics

**Melhorias necessárias**:
- [ ] Semantic tokens (syntax highlighting)
- [ ] Code actions (quick fixes)
- [ ] Rename refactoring
- [ ] Format document
- [ ] Organize imports
- [ ] Go to implementation
- [ ] Inlay hints

### 6.3 Formatter

**Estado**: Implementação básica existe

**Melhorias**:
- [ ] Formatação de expressions
- [ ] Line length config
- [ ] Import organization
- [ ] Comment formatting

### 6.4 Document Generator

- [x] Basic doc generation
- [ ] Doc comments parsing
- [ ] Cross-references
- [ ] Search functionality

---

## Fase 7: Testes e Qualidade

### 7.1 Testes Unitários

- [ ] Testes para lexer
- [ ] Testes para parser
- [ ] Testes para type checker
- [ ] Testes para otimizador

### 7.2 Testes de Integração

- [ ] End-to-end tests para features
- [ ] Snapshot tests

### 7.3 Testes de Regressão

- [ ] Bug reproduction tests
- [ ] Performance benchmarks

### 7.4 TDD (Test Driven Development)

**Fluxo recomendado**:
1. Escrever teste primeiro
2. Executar teste (deve falhar)
3. Implementar feature mínima
4. Executar teste (deve passar)
5. Refatorar se necessário

---

## Fase 8: Documentação

### 8.1 Documentação existente

- [x] README.md
- [x] Arquitetura
- [x] Especificação da linguagem
- [x] Instalação
- [x] Servidor LSP (criar)
- [x] Referência rápida

### 8.2 Documentação a criar

- [ ] Tutorial Getting Started
- [ ] Livro da linguagem
- [ ] Cookbook de receitas
- [ ] Documentação da API stdlib
- [ ] Guias de boas práticas
- [ ] Comparação com outras linguagens
- [ ] Artigos sobre arquitetura interna

---

## Priorização por Versão

### v0.2.0 - "Foundation"
**Meta**: Stabilizar o core da linguagem

1. ✅ Correção de bugs críticos
2. ✅ Arrays e slices funcionais
3. ✅ Tuplas completas
4. ✅ Generics básicos (funções)
5. ✅ Match expressions completas
6. ✅ Function return values

### v0.3.0 - "OOP"
**Meta**: OOP completo

1. Herança funcionando
2. Polimorfismo
3. Virtual methods
4. Interfaces (contracts) completas

### v0.4.0 - "Collections"
**Meta**: Biblioteca padrão usável

1. Vec<T> implementado
2. HashMap<K, V> implementado
3. Option<T> e Result<T, E>
4. Iterators

### v0.5.0 - "Concurrency"
**Meta**: Concorrência

1. Async/await funcionando
2. Channels
3. Threads
4. Mutexes

### v1.0.0 - "Production Ready"
**Meta**: Release estável

1. LSP completo
2. documentação completa
3. Performance otimizada
4. Stdlib madura

---

## Conclusão

Este roadmap apresenta um plano abrangente para o desenvolvimento da AstraLang. A execução deve seguir as prioridades estabelecidas, começando pelas correções fundamentais e evoluindo para funcionalidades mais complexas.

**Próximos passos**:
1. Revisar e priorizar itens
2. Criar issues no GitHub
3. Estabelecer milestones
4. Começar implementação da v0.2.0

---

*Documento criado em Fevereiro de 2026*
*AstraLang Compiler v0.1.0*
